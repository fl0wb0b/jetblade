//! Mehrspieler ohne Server-Dienste. Ein Spieler öffnet die Lobby, die anderen treten per IP bei.
//!
//! Der Host-Thread rechnet das gültige Rennen. Alle Spiele, auch das des Hosts, sind Gäste dieses
//! Threads: Sie rechnen voraus und werden laufend auf seinen Stand korrigiert. Jede Eingabe wirkt
//! bei allen erst nach derselben Zahl von Rechenschritten, deshalb hat der Host keinen Vorteil.
use crate::craft::CRAFTS;
use crate::sim::{Entry, Event, Input, Mode, Race, append_players};
use crate::track::{Rng, TRACKS, Track};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::Arc;

pub mod guest;
pub mod host;
pub mod link;
#[cfg(test)]
mod tests;

pub const PORT: u16 = 47800;
pub const SEATS: usize = 8;
pub const LAPS: i32 = 3;
pub const NAME: usize = 16;
/// Passt ohne Zerlegung durch übliche Leitungen, auch mit VPN.
const MTU: usize = 1200;
/// Eingaben wirken frühestens nach 17 und spätestens nach 75 Millisekunden.
const DELAY: std::ops::RangeInclusive<u32> = 2..=9;
pub const VERSION: &str = concat!(env!("CARGO_PKG_VERSION"), env!("JETBLADE_GIT_SUFFIX"));

const HEAD: [u8; 2] = *b"JB";
const TALK: u8 = 0;
const STICK: u8 = 1;
const STATE: u8 = 2;

// ---------------------------------------------------------------- Lobby

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct Settings {
    /// Keine Strecke heißt Zufallsbahn.
    pub track: Option<usize>,
    pub level: usize,
    pub ai: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self { track: Some(0), level: 1, ai: true }
    }
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug, Default)]
pub struct Profile {
    pub name: String,
    pub craft: usize,
    pub tune: f32,
    pub ready: bool,
}

pub fn clean_name(s: &str) -> String {
    let s: String = s.chars().filter(|c| !c.is_control()).take(NAME).collect();
    let s = s.trim();
    if s.is_empty() { "Pilot".into() } else { s.into() }
}

impl Profile {
    fn clean(self) -> Self {
        Self {
            name: clean_name(&self.name),
            craft: self.craft.min(CRAFTS.len() - 1),
            tune: if self.tune.is_finite() { self.tune.clamp(0.0, 1.0) } else { 0.5 },
            ready: self.ready,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug, Default)]
pub enum Phase {
    #[default]
    Lobby,
    Loading,
    Racing,
    Over,
}

/// Was alle brauchen, um dasselbe Rennen aufzubauen.
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct Setup {
    pub id: u32,
    pub seed: u32,
    pub delay: u32,
    pub settings: Settings,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct Player {
    /// laufende Nummer in dieser Lobby
    pub no: u32,
    #[serde(flatten)]
    pub me: Profile,
    pub ping: u32,
    pub here: bool,
}

/// Gast an Host. Enthält immer den ganzen Wunsch, ein verlorenes Paket ist deshalb egal.
#[derive(Serialize, Deserialize, Default)]
struct Up {
    version: String,
    id: u64,
    token: u64,
    stamp: f64,
    /// Benötigter Vorlauf für Eingaben in Sekunden
    need: f64,
    ping: u32,
    me: Profile,
    settings: Option<Settings>,
    start: bool,
    loaded: u32,
    back: u32,
    bye: bool,
    /// Nur vom Host: Spieler mit dieser Nummer entfernen
    kick: Option<u32>,
}

/// Host an Gast, ebenfalls immer vollständig.
#[derive(Serialize, Deserialize, Default, Clone)]
#[serde(default)]
pub struct Down {
    token: u64,
    /// Kennung des Gasts zurück. Fremde kennen sie nicht und können keine Pakete des Hosts fälschen.
    id: u64,
    stamp: f64,
    held: f64,
    pub refuse: Option<String>,
    pub closed: bool,
    pub seat: usize,
    pub host: usize,
    pub phase: Phase,
    pub players: Vec<Player>,
    pub settings: Settings,
    pub setup: Option<Setup>,
}

fn talk<T: Serialize>(v: &T) -> Vec<u8> {
    let mut b = vec![HEAD[0], HEAD[1], TALK];
    serde_json::to_writer(&mut b, v).expect("Nachricht");
    b
}

impl Setup {
    pub fn track(&self) -> Track {
        match self.settings.track {
            Some(i) => crate::track::track(i),
            None => Track::random(self.seed % 9973),
        }
    }

    /// Gleiche Eingaben, gleiches Startfeld: Alle bauen es selbst, ohne es zu übertragen.
    pub fn race(&self, track: Arc<Track>, players: &[Player]) -> Race {
        let mut rng = Rng(self.seed | 1);
        for _ in 0..5 {
            rng.next();
        }
        let mut shuffle = |v: &mut Vec<usize>| {
            for i in (1..v.len()).rev() {
                v.swap(i, (rng.next() * (i + 1) as f32) as usize);
            }
        };
        let mut ai: Vec<usize> = (0..CRAFTS.len()).filter(|c| self.settings.ai && !players.iter().any(|p| p.me.craft == *c)).collect();
        shuffle(&mut ai);
        // Auch die Startplätze der Spieler auslosen, sonst stünde der Host immer vorn
        let mut seats: Vec<usize> = (0..players.len()).collect();
        shuffle(&mut seats);
        let n = ai.len().max(1) as f32;
        let mut grid: Vec<Entry> = ai
            .into_iter()
            .enumerate()
            .map(|(i, craft)| Entry { craft, human: None, tune: rng.range(0.2, 0.9), skill: (1.0 - i as f32 / n * 0.9).clamp(0.0, 1.0) })
            .collect();
        let humans = seats.into_iter().map(|h| Entry { craft: players[h].me.craft, human: Some(h), tune: players[h].me.tune, skill: 0.6 }).collect();
        append_players(&mut grid, humans);
        Race::new(track, Mode::Single, LAPS, self.settings.level.min(2), &grid, self.seed)
    }
}

// ---------------------------------------------------------------- Eingaben

/// Lenken, Gas, Luftbremse, Nase, Tasten
type Pack = [u8; 5];
const BRAKE: u8 = 1;
const BOOST: u8 = 2;
const SPIN: u8 = 4;
const LEFT: u8 = 8;
const RIGHT: u8 = 16;

fn pack(i: &Input) -> Pack {
    let s = |v: f32| (v.clamp(-1.0, 1.0) * 127.0).round() as i8 as u8;
    let keys = (i.brake as u8 * BRAKE) | (i.boost as u8 * BOOST) | (i.spin as u8 * SPIN) | ((i.ram < 0.0) as u8 * LEFT) | ((i.ram > 0.0) as u8 * RIGHT);
    [s(i.steer), (i.gas.clamp(0.0, 1.0) * 255.0).round() as u8, s(i.lean), s(i.pitch), keys]
}

fn unpack(p: Pack) -> Input {
    let s = |v: u8| (v as i8).max(-127) as f32 / 127.0;
    let on = |k: u8| p[4] & k != 0;
    Input {
        steer: s(p[0]),
        gas: p[1] as f32 / 255.0,
        lean: s(p[2]),
        pitch: s(p[3]),
        brake: on(BRAKE),
        boost: on(BOOST),
        spin: on(SPIN),
        ram: on(RIGHT) as i8 as f32 - on(LEFT) as i8 as f32,
    }
}

/// Eingaben eines Platzes nach Rechenschritt. Fehlt einer, gilt die letzte Stellung ohne Einmaltasten.
#[derive(Default)]
struct Lane(BTreeMap<u32, Pack>);

impl Lane {
    fn get(&self, n: u32) -> Pack {
        match self.0.range(..=n).next_back() {
            Some((k, p)) if *k == n => *p,
            Some((_, p)) => [p[0], p[1], p[2], p[3], p[4] & BRAKE],
            None => Pack::default(),
        }
    }
    fn forget(&mut self, before: u32) {
        self.0 = self.0.split_off(&before);
    }
}

// ---------------------------------------------------------------- Ereignisse

/// Entscheidende Ereignisse kommen nur vom Host, der Rest entsteht beim Vorausrechnen.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Major {
    kind: u8,
    a: u8,
    b: u8,
    v: f32,
}

impl Major {
    fn of(e: &Event) -> Option<Self> {
        let (kind, a, b, v) = match *e {
            Event::Explode(i, _) => (0, i, 0, 0.0),
            Event::Fall(i) => (1, i, 0, 0.0),
            Event::Lap(i, t, best) => (2, i, best as usize, t),
            Event::Ko(by, i) => (3, by, i, 0.0),
            Event::Finish(i) => (4, i, 0, 0.0),
            _ => return None,
        };
        Some(Self { kind, a: a as u8, b: b as u8, v })
    }
    fn event(self, r: &Race) -> Option<Event> {
        let (a, b) = (self.a as usize, self.b as usize);
        let s = r.ships.get(a)?;
        Some(match self.kind {
            0 => Event::Explode(a, crate::sim::surface(&r.track, s.s, s.x, s.h + 0.8).0 + s.fall_off),
            1 => Event::Fall(a),
            2 => Event::Lap(a, if self.v.is_finite() { self.v } else { 0.0 }, b != 0),
            3 if b < r.ships.len() => Event::Ko(a, b),
            4 => Event::Finish(a),
            _ => return None,
        })
    }
}

// ---------------------------------------------------------------- Binärformat

struct Read<'a>(&'a [u8]);

impl Read<'_> {
    fn bytes<const N: usize>(&mut self) -> Option<[u8; N]> {
        let (a, b) = self.0.split_first_chunk::<N>()?;
        self.0 = b;
        Some(*a)
    }
    fn u8(&mut self) -> Option<u8> {
        self.bytes::<1>().map(|b| b[0])
    }
    fn u32(&mut self) -> Option<u32> {
        self.bytes().map(u32::from_le_bytes)
    }
    fn u64(&mut self) -> Option<u64> {
        self.bytes().map(u64::from_le_bytes)
    }
}

/// Trennt Kopf und Inhalt, alles Fremde fällt hier heraus.
fn open(b: &[u8]) -> Option<(u8, &[u8])> {
    let (h, rest) = b.split_first_chunk::<3>()?;
    (h[..2] == HEAD).then_some((h[2], rest))
}
