//! Rennsimulation: Fahrphysik im Streckensystem, Rempler, Energie, Gegner.
use crate::craft::CRAFTS;
use crate::track::{PadKind, Rng, Track};
use glam::Vec3;
use std::f32::consts::{PI, TAU};
use std::sync::Arc;

mod ai;
pub mod hunt;
pub mod state;
use ai::Mistake;

pub const DT: f32 = 1.0 / 120.0;
/// Bei gewöhnlichen Bildaussetzern aufholen, bei langen Hängern begrenzen.
pub const MAX_FRAME_TIME: f32 = 0.25;

/// Echte Bilddauer für die Physik; die Bildanimation darf separat begrenzt werden.
pub fn simulation_delta(dt: f32) -> f32 {
    if dt.is_finite() { dt.clamp(0.0, MAX_FRAME_TIME) } else { 0.0 }
}
const MAGNET: f32 = 62.0;
/// Boost kostet Energie und geht nur, wenn genug da ist.
pub const BOOST_COST: f32 = 14.0;
/// Schaden der gehaltenen Luftbremse. Rammen macht 18, der Drehangriff 14.
const BLADE_BLOW: f32 = 9.0;

/// Drehrate bei vollem Einschlag: langsam wendig, schnell träge. Enge Kurven brauchen Luftbremse oder weniger Gas.
fn turn_rate(v: f32) -> f32 {
    2.10 - 0.46 * (v / 250.0).clamp(0.0, 1.45)
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Input {
    pub steer: f32,
    pub gas: f32,
    pub brake: bool,
    pub boost: bool,
    /// Neigen: verstärkt die Kurve in diese Richtung.
    pub lean: f32,
    /// Seitlicher Rammstoß: -1, 0, 1 (nur im Moment des Auslösens)
    pub ram: f32,
    pub spin: bool,
    /// In der Luft: 1 = Nase hoch, -1 = Nase runter
    pub pitch: f32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum State {
    Racing,
    /// Von der Strecke gestürzt.
    Falling,
    /// Explodiert oder verschwunden.
    Out,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Cup,
    Single,
    Time,
    Knockout,
    Duel,
}

#[derive(Clone, Debug)]
pub enum Event {
    Countdown(i32),
    Boost(usize),
    Pad(usize, PadKind),
    Rail(usize, f32, Vec3),
    Bump(usize, usize, f32, Vec3),
    Explode(usize, Vec3),
    Fall(usize),
    Lap(usize, f32, bool),
    Ko(usize, usize),
    /// Abräumer: Zeitgutschrift in Sekunden und Länge der Serie
    Bonus(usize, f32, u32),
    /// Abräumer: an anderer Stelle wieder ans Feld gesetzt
    Regroup(usize),
    Ram(usize),
    Finish(usize),
    /// Aufgesetzt; wahr = sauber abgefangen
    Land(usize, bool),
    /// Schub aus einem gehaltenen Drift
    Kick(usize),
    Jump(usize),
}

#[derive(Clone)]
pub struct Ship {
    pub craft: usize,
    /// Spieler an diesem Bildschirm, für Kamera, Anzeige und Ton
    pub human: Option<usize>,
    /// Platz in der Eingabeliste. Im Netzwerkrennen haben auch entfernte Spieler einen.
    pub seat: Option<usize>,
    pub s: f32,
    pub lap: i32,
    pub x: f32,
    pub h: f32,
    pub vh: f32,
    pub yaw: f32,
    pub vs: f32,
    pub vx: f32,
    pub steer: f32,
    pub energy: f32,
    pub boost_t: f32,
    pub pad_t: f32,
    pub ram_t: f32,
    pub ram_dir: f32,
    pub spin_t: f32,
    pub cool: f32,
    pub charge: bool,
    pub draft: bool,
    pub state: State,
    pub gone_t: f32,
    pub fall_off: Vec3,
    pub fall_v: Vec3,
    pub lap_start: f32, // negativ, bis die Startlinie erstmals überfahren wurde
    pub laps: Vec<f32>,
    pub finish: Option<f32>,
    pub place: usize,
    pub kos: u32,
    pub last_hit: Option<(usize, f32)>,
    pub rail_cd: f32,
    pub gas: f32,
    /// gehaltene Luftbremse: -1 links, 1 rechts
    pub lean: f32,
    /// Balance Beschleunigung (0) … Höchsttempo (1)
    pub tune: f32,
    pub roll: f32,
    /// Nase hoch (+) oder runter (-) im Flug
    pub pitch: f32,
    /// Flug nach Schanze oder Lücke: leichtere Schwerkraft
    pub loft: bool,
    /// gesammelter Drift, ab 0.4 gibt es beim Loslassen Schub
    pub drift: f32,
    pub kick_t: f32,
    /// kurze Sperre, damit ein Angriff nur einmal trifft
    strike: f32,
    /// Federung des Luftkissens
    pub sus: f32,
    sus_v: f32,
    /// seitliches Rutschen, für Ton und Funken
    pub slip: f32,
    /// verlorene Energie: Boost, Bande, Rempler, Angriffe
    pub lost: [f32; 4],
    skill: f32,
    lane: f32,
    seek: f32,
    rng: Rng,
    /// Sichtbarer Rest einer Netzwerkkorrektur (längs, quer, Höhe, Gier), klingt weich aus
    pub ease: [f32; 4],
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Attack {
    /// Drehangriff
    Spin,
    /// Luftbremse doppelt getippt
    Ram,
    /// Luftbremse gehalten: die ausgefahrene Kante schneidet
    Blade,
}

impl Ship {
    pub fn speed(&self) -> f32 {
        (self.vs * self.vs + self.vx * self.vx).sqrt()
    }
    pub fn kmh(&self) -> f32 {
        self.speed() * 3.6
    }
    pub fn progress(&self, len: f32) -> f32 {
        self.lap as f32 * len + self.s
    }
    pub fn active(&self) -> bool {
        self.state == State::Racing
    }
    /// Womit der Gleiter gerade Schaden macht, und auf welcher Seite: -1 links, 1 rechts, 0 rundum.
    pub fn attack(&self) -> Option<(Attack, f32)> {
        if !self.active() {
            None
        } else if self.spin_t > 0.0 {
            Some((Attack::Spin, 0.0))
        } else if self.ram_t > 0.0 {
            Some((Attack::Ram, self.ram_dir.signum()))
        } else if self.lean != 0.0 && self.vs > 60.0 {
            Some((Attack::Blade, self.lean.signum()))
        } else {
            None
        }
    }
}

pub struct Race {
    pub track: Arc<Track>,
    pub mode: Mode,
    pub laps: i32,
    pub level: usize,
    pub ships: Vec<Ship>,
    /// Zeit seit Startsignal, davor negativ.
    pub time: f32,
    pub events: Vec<Event>,
    pub order: Vec<usize>,
    count: i32,
    /// Nur im Abräumer von Bedeutung.
    pub hunt: hunt::Hunt,
    /// Restzeit seit dem letzten Rechenschritt, für ruckelfreie Bilder.
    pub lag: f32,
    /// Plätze ohne Verbindung, dort lenkt die KI
    pub away: u8,
}

pub struct Pose {
    pub pos: Vec3,
    pub fwd: Vec3,
    pub up: Vec3,
    pub right: Vec3,
    /// Verschiebung, die den Rumpf über Bahn und neben der Bande hält (in `pos` enthalten).
    pub shove: Vec3,
}

/// Punkt auf der Oberfläche: (Position, Normale, Rechtsvektor)
pub fn surface(tr: &Track, s: f32, x: f32, h: f32) -> (Vec3, Vec3, Vec3, Vec3) {
    let a = tr.at(s);
    let (off, n, r) = cross(a.k, x);
    let p = a.pos + a.r * off.0 + a.u * off.1;
    let nn = a.r * n.0 + a.u * n.1;
    let rr = a.r * r.0 + a.u * r.1;
    (p + nn * h, a.t, nn, rr)
}

/// Querschnitt: Versatz, Normale und Rechtsrichtung in (r, u).
pub fn cross(k: f32, x: f32) -> ((f32, f32), (f32, f32), (f32, f32)) {
    if k.abs() < 1e-4 {
        return ((x, 0.0), (0.0, 1.0), (1.0, 0.0));
    }
    let a = k * x;
    ((a.sin() / k, (1.0 - a.cos()) / k), (-a.sin(), a.cos()), (a.cos(), a.sin()))
}

pub struct Entry {
    pub craft: usize,
    pub human: Option<usize>,
    pub tune: f32,
    pub skill: f32,
}

impl Race {
    pub fn new(track: Arc<Track>, mode: Mode, laps: i32, level: usize, grid: &[Entry], seed: u32) -> Race {
        let mut rng = Rng(seed | 1);
        for _ in 0..5 {
            rng.next();
        }
        let ships = grid
            .iter()
            .enumerate()
            .map(|(i, e)| {
                let row = i as f32;
                let s = track.len - 14.0 - row * 9.0;
                let x = if grid.len() == 1 { 0.0 } else { [-0.42f32, 0.42][i % 2] * track.at(s).half };
                Ship {
                    craft: e.craft, human: e.human, seat: e.human, ease: [0.0; 4], s, lap: 0, x, h: 0.0, vh: 0.0, yaw: 0.0, vs: 0.0, vx: 0.0,
                    steer: 0.0, energy: 100.0, boost_t: 0.0, pad_t: 0.0, ram_t: 0.0, ram_dir: 0.0, spin_t: 0.0, lean: 0.0, cool: 0.0,
                    charge: false, draft: false, state: State::Racing, gone_t: 0.0, fall_off: Vec3::ZERO, fall_v: Vec3::ZERO,
                    lap_start: -1.0, laps: vec![], finish: None, place: i + 1, kos: 0, last_hit: None, rail_cd: 0.0, gas: 0.0,
                    tune: e.tune, roll: 0.0, pitch: 0.0, loft: false, drift: 0.0, kick_t: 0.0, strike: 0.0, sus: 0.0, sus_v: 0.0, slip: 0.0, lost: [0.0; 4], skill: e.skill, lane: rng.range(-0.75, 0.75), seek: rng.next(),
                    rng: Rng(seed.wrapping_add(i as u32 * 7919) | 1),
                }
            })
            .collect::<Vec<_>>();
        let order = (0..ships.len()).collect();
        let mut race = Race { track, mode, laps, level, ships, time: -4.0, events: vec![], order, count: 4, hunt: Default::default(), lag: 0.0, away: 0 };
        if mode == Mode::Knockout {
            race.hunt_start();
        }
        race
    }

    /// Fliegender Start, für Titelbild und Tests.
    pub fn rolling(&mut self, t: f32) {
        self.time = 0.0;
        self.count = 0;
        let n = (t / DT) as usize;
        for _ in 0..n {
            self.step(&[Input::default(); 2], true);
        }
        self.events.clear();
    }

    pub fn pose(&self, i: usize) -> Pose {
        let sh = &self.ships[i];
        let sway = (self.time * 5.0 + i as f32).sin() * 0.05;
        let e = if sh.active() && self.time > 0.0 { self.lag } else { 0.0 };
        let (s0, x0) = (sh.s + sh.vs * e + sh.ease[0], sh.x + sh.vx * e + sh.ease[1]);
        let (p, t, n, r) = surface(&self.track, s0, x0, sh.h + 0.55 + sway + sh.sus + sh.ease[2]);
        let (sy, cy) = (sh.yaw + sh.ease[3]).sin_cos();
        let mut flat = (t * cy + r * sy).normalize();
        let mut tilt = 1.0;
        if sh.spin_t > 0.0 {
            // Drehangriff: um die Hochachse, dabei richtet sich der Gleiter weich auf
            let q = 1.0 - sh.spin_t / 0.75;
            let a = q * TAU * 2.0;
            flat = (flat * a.cos() + flat.cross(n) * a.sin()).normalize();
            tilt = 1.0 - crate::track::smooth(0.0, 0.25, q.min(1.0 - q));
        }
        // Nase: im Flug gesteuert, am Boden durch die Federung bewegt
        let nose = sh.pitch * 0.34 - sh.sus_v.clamp(-6.0, 6.0) * 0.012;
        let fwd = (flat * nose.cos() + n * nose.sin()).normalize();
        let mut right = flat.cross(n).normalize();
        let mut up = right.cross(fwd).normalize();
        let mut roll = sh.roll * tilt;
        if sh.state == State::Falling {
            roll += sh.gone_t * 3.5;
        }
        let (s, c) = roll.sin_cos();
        let r2 = right * c - up * s;
        up = up * c + right * s;
        right = r2;
        let mut q = Pose { pos: p + sh.fall_off, fwd, up, right, shove: Vec3::ZERO };
        // Nur auf und über der Bahn, nicht beim Sturz in eine Lücke
        let hold = if sh.state == State::Falling { 0.0 } else { (1.0 + sh.h / 1.2).clamp(0.0, 1.0) };
        if hold > 0.0 {
            q.shove = self.clear(sh.craft, s0, x0, &q, 0.14 + sway, tilt) * hold;
            q.pos += q.shove;
        }
        q
    }

    /// Wie weit der Rumpf in dieser Lage angehoben und von der Bande weggerückt werden muss.
    /// Der Gleiter kippt um seine Mitte, ohne das taucht die untere Flügelspitze in die Bahn.
    fn clear(&self, craft: usize, s: f32, x: f32, q: &Pose, gap: f32, rail: f32) -> Vec3 {
        let a = self.track.at(s);
        let (_, n, r) = cross(a.k, x);
        let (n, r) = (a.r * n.0 + a.u * n.1, a.r * r.0 + a.u * r.1);
        let mut lift = 0.0f32;
        let mut side = [0.0f32; 2];
        for (z, pts) in &crate::craft::outlines()[craft] {
            let b = self.track.at(s + (q.pos + q.fwd * *z - a.pos).dot(a.t));
            for v in pts {
                let d = q.pos + q.right * v.x + q.up * v.y + q.fwd * v.z - b.pos;
                let (dx, dy) = (d.dot(b.r), d.dot(b.u));
                let (h, wall) = if b.k.abs() < 1e-4 {
                    (dy, b.u)
                } else {
                    let (cy, far) = (dy - 1.0 / b.k, dx.hypot(dy - 1.0 / b.k));
                    ((1.0 / b.k.abs() - far) * b.k.signum(), (b.r * dx + b.u * cy) * (-b.k.signum() / far.max(0.1)))
                };
                // Auf gewölbten Stücken steht die Bahn unter dem Flügel schräg zur Hubrichtung
                lift = lift.max((gap - h) / wall.dot(n).max(0.4));
                // Bandenhöhe 1,3 m; darüber und in gewölbten Stücken weich ausblenden
                let near = ((2.1 - h) / 0.8).clamp(0.0, 1.0) * (1.0 - b.k.abs() * b.half * 4.0).max(0.0);
                let e = &mut side[(dx > 0.0) as usize];
                *e = e.max((dx.abs() - (b.half - 0.45)) * near);
            }
        }
        // Wer über eine offene Kante hinausrutscht, wird nicht festgehalten
        let edge = 1.0 - (x.abs() - (a.half - 2.1)).clamp(0.0, 1.0);
        n * lift + r * (side[0] - side[1]) * edge * rail
    }

    pub fn update_order(&mut self) {
        let len = self.track.len;
        let ships = &self.ships;
        let hunt = self.mode == Mode::Knockout;
        self.order.sort_by(|&a, &b| {
            let key = |i: usize| -> (i32, f32) {
                let s = &ships[i];
                match (s.finish, s.state) {
                    (Some(t), _) => (0, t),
                    // Im Abräumer zählt, wer am meisten rausgekickt hat
                    (None, State::Racing) if hunt => (1, -(s.kos as f32 * 1000.0 + s.energy)),
                    (None, State::Racing) => (1, -s.progress(len)),
                    _ => (2, s.gone_t),
                }
            };
            let (ka, kb) = (key(a), key(b));
            ka.0.cmp(&kb.0).then(ka.1.total_cmp(&kb.1))
        });
        for (p, &i) in self.order.iter().enumerate() {
            self.ships[i].place = p + 1;
        }
    }

    pub fn step(&mut self, inputs: &[Input], auto: bool) {
        let from = self.events.len();
        self.time += DT;
        if self.count > 0 || self.time < 0.02 {
            let c = (-self.time).ceil() as i32;
            if c < self.count {
                self.count = c.max(0);
                if c <= 3 {
                    self.events.push(Event::Countdown(c.max(0)));
                }
            }
        }
        let go = self.time >= 0.0;
        let n = self.ships.len();
        let lead = self.ships.iter().filter(|s| s.seat.is_some()).map(|s| s.progress(self.track.len)).fold(f32::MIN, f32::max);
        for i in 0..n {
            let inp = if !self.ships[i].active() {
                Input::default()
            } else {
                match self.ships[i].seat {
                    Some(h) if !auto && self.ships[i].finish.is_none() && self.away >> h & 1 == 0 => inputs[h],
                    _ => self.think(i),
                }
            };
            self.drive(i, inp, go, lead);
        }
        self.collide();
        if go && self.mode == Mode::Knockout {
            self.hunt_step(from);
        }
        self.update_order();
    }

    pub fn think(&mut self, i: usize) -> Input {
        let tr = self.track.clone();
        let me = &self.ships[i];
        let v = me.vs.max(60.0);
        let here = tr.at(me.s);
        let closed = here.k.abs() * here.half > PI * 0.97;
        let lim = here.half - 3.2;
        // Kurvenlage voraus
        let mut bend = 0.0;
        for d in [0.25f32, 0.5, 0.8, 1.15] {
            let a = tr.at(me.s + v * d);
            bend += a.kv.dot(a.r) * 0.25;
        }
        let narrow = tr.at(me.s + v * 0.5).half.min(here.half) - 3.4;
        let mut want = (bend * 1500.0).clamp(-0.6, 0.6) * narrow + me.lane * narrow * 0.55;
        // Felder ansteuern oder meiden
        for p in &tr.pads {
            let d = (p.s + p.len * 0.5 - me.s).rem_euclid(tr.len);
            if d < v * 1.1 {
                match p.kind {
                    PadKind::Boost if me.seek < 0.35 + 0.5 * me.skill => want = p.x + me.lane * 2.0,
                    PadKind::Charge if me.energy < 72.0 => want = p.x + me.lane * 3.0,
                    PadKind::Rough | PadKind::Slick if (want - p.x).abs() < p.half + 2.0 => {
                        want = p.x + (p.half + 3.0) * if p.x > 0.0 { -1.0 } else { 1.0 };
                    }
                    _ => {}
                }
            }
        }
        // Überholen
        let mut block = 0.0f32;
        let mut ram = 0.0;
        for (j, o) in self.ships.iter().enumerate() {
            if j == i || !o.active() {
                continue;
            }
            let d = tr.delta(me.s, o.s);
            let dx = o.x - me.x;
            if d > 0.0 && d < 55.0 && dx.abs() < 4.6 && o.vs < me.vs + 6.0 {
                block += if dx >= 0.0 { -1.0 } else { 1.0 } * (1.0 - d / 60.0);
            }
            if d.abs() < 5.0 && dx.abs() < 7.5 && dx.abs() > 2.0 && me.ram_t <= 0.0 && me.cool <= 0.0 && (me.seek > 0.45 || o.seat.is_some() && me.seek > 0.25) {
                ram = dx.signum();
            }
        }
        // Drehangriff, wenn es links und rechts eng wird
        let crowd = self.ships.iter().enumerate().filter(|(j, o)| *j != i && o.active() && tr.delta(me.s, o.s).abs() < 6.5 && (o.x - me.x).abs() < 5.5).count();
        let wild = me.seek + 0.12 * self.level as f32;
        let spin = crowd >= if wild > 0.8 { 1 } else { 2 } && me.cool <= 0.0 && me.energy > 35.0;
        // ein Meter Abstand zur Bande, sonst wird jeder Rempler ein Schrammer
        want = self.free_line(i, want, (narrow - 1.0).max(1.0));
        // Weg um die Insel wählen und dabei bleiben
        for d in [0.0f32, 0.3, 0.6, 0.9, 1.2] {
            let a = tr.at(me.s + v * d);
            if a.isle > 0.3 {
                let to_pad = tr.pads.iter().find(|p| {
                    let q = (p.s - me.s).rem_euclid(tr.len);
                    q < v * 2.2 && matches!(p.kind, PadKind::Charge) && me.energy < 65.0
                });
                let side = if here.isle > 0.3 { me.x.signum() } else if let Some(p) = to_pad { p.x.signum() } else { me.lane.signum() };
                let inner = a.isle.max(5.0) + 3.4;
                want = side * (want * side).clamp(inner, (a.half - 3.4).max(inner));
                break;
            }
        }
        if closed {
            want = me.lane * here.half * 0.5 + block * 7.0;
        }
        // Menschlich fahren: gute und schlechte Phasen, ab und zu ein Fehler
        let slip = self.slip_up(i);
        if let Some(Mistake::Drift(side)) = slip {
            want = (want + side * 6.0).clamp(-narrow.max(1.0), narrow.max(1.0));
        }
        let (mut steer, sharp) = self.hold_line(i, want);
        match slip {
            Some(Mistake::Wide) => steer *= 0.62,
            Some(Mistake::Weave(side)) => steer += side * 0.55 * (self.time * 9.0).sin(),
            _ => {}
        }
        // vorausschauend vom Gas, wenn die nächste Kurve zu eng fürs Tempo ist
        let soon = [0.35f32, 0.6, 0.85].iter().map(|d| { let a = tr.at(me.s + v * d); if a.k.abs() * a.half > 1.5 { 0.0 } else { (a.kv.dot(a.r) * v / turn_rate(v)).abs() } }).fold(0.0, f32::max);
        let edge = me.x.abs() > lim && !closed;
        // kurz vor einem Ladefeld darf es mehr sein
        let refill = tr.pads.iter().any(|p| p.kind == PadKind::Charge && (p.s - me.s).rem_euclid(tr.len) < 1500.0);
        let keep = if refill { 26.0 } else { 50.0 - 14.0 * me.skill };
        let air = me.h > 0.4;
        let level = self.level as f32;
        // Auf der freien Gerade gezielt. Schwächere zünden auch mal zur falschen Zeit.
        let pays = self.boost_pays(i);
        let last = me.lap >= self.laps && me.s > tr.len * 0.55;
        let me = &mut self.ships[i];
        let dice = me.rng.next();
        Input {
            steer: steer.clamp(-1.0, 1.0),
            gas: if slip == Some(Mistake::Lift) { 0.5 } else if sharp.max(soon) > 1.10 && slip != Some(Mistake::Wide) && !air { 0.35 } else { 1.0 },
            brake: sharp > 1.55 && !air,
            boost: me.lap > 1 && me.energy > if last { 20.0 } else { keep } && sharp < 0.35 && !edge
                && dice < if pays { 0.012 + 0.03 * me.skill } else { 0.0035 * (1.0 - me.skill) * (2.0 - level).max(0.0) },
            lean: if steer.abs() > 0.92 && sharp > 0.5 { steer.signum() } else { 0.0 },
            ram: if dice < 0.008 + 0.004 * level { ram } else { 0.0 },
            spin: spin && dice > 0.9988 - 0.0008 * level,
            pitch: if air && me.vh < 0.0 && me.h < 3.0 { 0.8 } else { 0.0 },
        }
    }

    fn drive(&mut self, i: usize, inp: Input, go: bool, lead: f32) {
        let form = self.form(i);
        let tr = self.track.clone();
        let time = self.time;
        let level = self.level;
        let mut draft = false;
        {
            let me = &self.ships[i];
            for (j, o) in self.ships.iter().enumerate() {
                if me.active() && j != i && o.active() {
                    let d = tr.delta(me.s, o.s);
                    draft |= d > 5.0 && d < 55.0 && (o.x - me.x).abs() < 3.0 && me.vs > 150.0;
                }
            }
        }
        let laps = self.laps;
        // Hat ein Mensch diesen Gegner gerade weggestoßen?
        let shoved = self.mode == Mode::Knockout && self.ships[i].human.is_none()
            && self.ships[i].last_hit.is_some_and(|(by, t)| time - t < 1.2 && self.ships[by].human.is_some());
        let mode = self.mode;
        let ev = &mut self.events;
        let sh = &mut self.ships[i];
        let c = &CRAFTS[sh.craft];
        match sh.state {
            State::Out => {
                sh.gone_t += DT;
                return;
            }
            State::Falling => {
                sh.gone_t += DT;
                sh.fall_v.y -= 60.0 * DT;
                sh.fall_off += sh.fall_v * DT;
                if sh.gone_t > 1.5 {
                    sh.state = State::Out;
                    sh.energy = 0.0;
                    ev.push(Event::Explode(i, surface(&tr, sh.s, sh.x, sh.h).0 + sh.fall_off));
                    // Im Abräumer zählt auch, wen man von der Bahn stößt. Der Sturz selbst dauert 1,5 s
                    if self.mode == Mode::Knockout && let Some((by, t)) = sh.last_hit && time - t < 4.0 && by != i {
                        ev.push(Event::Ko(by, i));
                        let k = &mut self.ships[by];
                        k.kos += 1;
                        k.energy = (k.energy + 25.0).min(100.0);
                    }
                }
                return;
            }
            State::Racing => {}
        }
        sh.gas = if go { inp.gas } else { inp.gas * (0.5 + 0.5 * (time * 9.0).sin().abs()) };
        for t in [&mut sh.boost_t, &mut sh.pad_t, &mut sh.ram_t, &mut sh.spin_t, &mut sh.cool, &mut sh.rail_cd, &mut sh.kick_t, &mut sh.strike] {
            *t = (*t - DT).max(0.0);
        }
        sh.draft = draft;
        if !go {
            sh.steer += (inp.steer - sh.steer) * 8.0 * DT;
            return;
        }

        let a = tr.at(sh.s);
        let (off, nn, rr) = cross(a.k, sh.x);
        let rw = a.r * rr.0 + a.u * rr.1;
        let nw = a.r * nn.0 + a.u * nn.1;
        let kg = a.kv.dot(rw);
        let kn = a.kv.dot(nw);
        let stretch = (1.0 - a.kv.dot(a.r * off.0 + a.u * off.1)).max(0.4);
        let air = sh.h > 0.4;
        let pad = if air { None } else { tr.pad_at(sh.s, sh.x) };

        // --- Aktionen
        if inp.boost && sh.boost_t <= 0.0 && sh.lap > 1 && sh.energy > BOOST_COST + 1.0 && sh.finish.is_none() {
            sh.boost_t = 1.15 + 0.35 * c.boost;
            sh.energy -= BOOST_COST;
            sh.lost[0] += BOOST_COST;
            ev.push(Event::Boost(i));
        }
        if inp.ram != 0.0 && sh.cool <= 0.0 && !air {
            sh.ram_t = 0.32;
            sh.ram_dir = inp.ram;
            sh.cool = 0.75;
            sh.vx += inp.ram * 26.0;
            ev.push(Event::Ram(i));
        }
        if inp.spin && sh.cool <= 0.0 {
            sh.spin_t = 0.75;
            sh.cool = 1.6;
            ev.push(Event::Ram(i));
        }

        // --- Lenken
        // schwere Gleiter lenken spürbar träger ein
        let resp = if sh.seat.is_some() { 10.5 - 4.0 * ((c.weight as f32 - 900.0) / 1200.0).clamp(0.0, 1.0) } else { 14.0 };
        sh.steer += (inp.steer - sh.steer) * resp * DT;
        let mut rate = sh.steer * turn_rate(sh.vs) * (0.94 + 0.12 * c.grip);
        let leaning = inp.lean != 0.0;
        sh.lean = inp.lean;
        if leaning {
            // Luftbremse: zieht die Nase kräftig herum
            rate += inp.lean * if inp.lean * sh.steer > 0.05 { 0.95 } else { 0.45 };
        }
        if air {
            rate *= 0.55;
        }
        let ds = sh.vs * DT / stretch;
        let turn = kg * ds;
        sh.yaw += rate * DT - turn;
        sh.yaw -= sh.yaw * 0.9 * DT * (1.0 - sh.steer.abs()).max(0.0);
        sh.yaw = sh.yaw.clamp(-0.9, 0.9);
        // Geschwindigkeit bleibt im Raum erhalten, das Streckensystem dreht sich
        let (vs, vx) = (sh.vs, sh.vx);
        sh.vs = vs + vx * turn;
        sh.vx = vx - vs * turn;

        // --- Antrieb
        let boosting = sh.boost_t > 0.0;
        let padded = sh.pad_t > 0.0;
        let [mut top, mut acc] = c.drive(sh.tune);
        let kick = 58.0 + 32.0 * c.boost;
        if boosting {
            top += kick;
            acc = 1.7;
        }
        if padded {
            top += if boosting { 28.0 } else { 80.0 };
            acc = 2.2;
        }
        if draft {
            top += 14.0;
        }
        if sh.kick_t > 0.0 {
            top += 34.0;
            acc = acc.max(1.5);
        }
        if sh.seat.is_none() || sh.finish.is_some() {
            let base = [0.882, 0.926, 0.967][level.min(2)];
            top *= base + 0.045 * sh.skill + [0.016, 0.013, 0.009][level.min(2)] * form;
            if lead > f32::MIN && mode != Mode::Time {
                let gap = lead - sh.progress(tr.len);
                // Im Abräumer bleibt das Feld dicht beim Spieler, sonst sucht er die Letzten vergeblich
                top *= 1.0 + if mode == Mode::Knockout { (gap / 800.0).clamp(-0.18, 0.08) } else { (gap / 9000.0).clamp(-0.05, 0.045) };
            }
            if sh.finish.is_some() {
                top *= 0.8;
            }
        }
        if pad == Some(PadKind::Rough) && !boosting {
            top *= 0.6;
            if sh.vs > top {
                sh.vs -= (sh.vs - top) * 1.6 * DT;
            }
        }
        let (sy, cy) = sh.yaw.sin_cos();
        let fwd = sh.vs * cy + sh.vx * sy;
        let mut slip = -sh.vs * sy + sh.vx * cy;
        let mut nf = fwd;
        let target = top * inp.gas;
        if nf < target {
            nf += (target - nf) * acc * DT;
        } else {
            nf -= (nf - target) * if inp.gas > 0.5 { 0.75 } else { 0.42 } * DT;
        }
        if inp.brake && !air {
            nf -= (95.0 + nf * 0.5) * DT;
        }
        if leaning && !air {
            nf -= nf * 0.045 * DT;
        }
        if air {
            // Nase runter holt Tempo, Nase hoch kostet welches
            nf -= sh.pitch * if sh.pitch > 0.0 { 9.0 } else { 16.0 } * DT;
        }
        nf = nf.max(0.0) - 14.0 * a.t.y * DT;
        // Haftung: Querbewegung wird in Vortrieb umgelenkt
        let mut grip = 3.4 + 3.4 * c.grip;
        if leaning {
            grip *= 0.55;
        }
        if pad == Some(PadKind::Slick) {
            grip *= 0.22;
        }
        if air {
            grip *= 0.12;
        }
        if sh.ram_t > 0.0 {
            grip *= 0.3;
        }
        let old = slip * slip;
        slip *= (-grip * DT).exp();
        sh.slip = slip;
        // Drift sammeln, beim Loslassen in Schub verwandeln
        if leaning && !air && slip.abs() > 14.0 && sh.vs > 120.0 {
            sh.drift = (sh.drift + (slip.abs() / 38.0).min(1.2) * DT).min(1.3);
        } else if !leaning || air {
            if sh.drift > 0.4 && !air {
                sh.kick_t = 0.35 + 0.55 * sh.drift;
                ev.push(Event::Kick(i));
            }
            sh.drift = 0.0;
        }
        nf = (nf * nf + (old - slip * slip) * 0.72).max(0.0).sqrt();
        sh.vs = nf * cy - slip * sy;
        sh.vx = nf * sy + slip * cy;
        sh.vs = sh.vs.clamp(-20.0, 430.0);

        // --- Bewegung
        sh.x += sh.vx * DT;
        let old_s = sh.s;
        let advance = sh.vs * DT / stretch;
        sh.s += advance;
        if sh.s >= tr.len {
            // Der Linienübertritt liegt zwischen zwei Physik-Ticks. So werden
            // auch Gleiter unterschieden, die im selben Tick ins Ziel kommen.
            let fraction = if advance > 0.0 { ((tr.len - old_s) / advance).clamp(0.0, 1.0) } else { 1.0 };
            sh.s -= tr.len;
            sh.lap += 1;
            register_crossing(sh, i, (time - DT + fraction * DT).max(0.0), laps, mode, ev);
        } else if sh.s < 0.0 {
            sh.s += tr.len;
            sh.lap -= 1;
        }

        // --- Höhe
        let b = tr.at(sh.s);
        if b.gap && !a.gap {
            sh.vh = sh.vh.max(15.0);
            sh.h = sh.h.max(0.05);
            sh.loft = true;
        }
        if pad == Some(PadKind::Jump) && !sh.loft && sh.vs > 90.0 {
            sh.vh = 12.0 + 0.045 * sh.vs;
            sh.h = sh.h.max(0.05);
            sh.loft = true;
            ev.push(Event::Jump(i));
        }
        let pull = kn * sh.vs * sh.vs;
        let flying = sh.h > 0.4;
        let want = if flying { inp.pitch.clamp(-1.0, 1.0) } else { 0.0 };
        sh.pitch += (want - sh.pitch) * if flying { 5.0 } else { 9.0 } * DT;
        if sh.h > 0.0 || sh.vh > 0.0 || b.gap || pull < -MAGNET {
            let over = b.gap || a.gap;
            let g = if over { 30.0 } else if sh.loft { 36.0 } else { MAGNET };
            // Gleiten oder Abtauchen
            let g = if sh.h > 0.0 { g * (1.0 - 0.38 * sh.pitch.max(0.0) - 0.70 * sh.pitch.min(0.0)) } else { g };
            let press = if over { 8.0 } else { 60.0 };
            sh.vh += (-g - pull.clamp(-88.0, press)) * DT;
            sh.h += sh.vh * DT;
            if !b.gap && sh.h <= 0.0 {
                if sh.h < -2.5 && a.gap {
                    // Kante verfehlt
                    fall(sh, i, ev, a.t * sh.vs * 0.25 - Vec3::Y * 20.0);
                    return;
                }
                if sh.vh < -9.0 {
                    let clean = sh.pitch > 0.3;
                    if clean {
                        sh.kick_t = sh.kick_t.max(0.55);
                    } else if sh.vh < -16.0 {
                        sh.vs *= 1.0 - (0.0022 * -sh.vh).min(0.08) * (1.0 - 1.5 * sh.pitch.min(0.0));
                    }
                    ev.push(Event::Land(i, clean));
                }
                sh.sus_v = sh.vh * 0.32;
                sh.h = 0.0;
                sh.vh = 0.0;
                sh.loft = false;
            }
            if b.gap && sh.h < -9.0 {
                fall(sh, i, ev, a.t * sh.vs * 0.3 - Vec3::Y * 20.0);
                return;
            }
            sh.h = sh.h.min(16.0);
        }
        // Luftkissen federt: Senken drücken es zusammen, Kuppen entlasten es
        let load = if sh.h > 0.0 { 0.0 } else { pull.clamp(-60.0, 90.0) };
        sh.sus_v += (-170.0 * sh.sus - 13.0 * sh.sus_v - 0.75 * load) * DT;
        sh.sus = (sh.sus + sh.sus_v * DT).clamp(-0.42, 0.6);

        // --- Rand
        let closed = b.k.abs() * b.half > PI * 0.97;
        if closed {
            let w = 2.0 * b.half;
            if sh.x > b.half {
                sh.x -= w;
            } else if sh.x < -b.half {
                sh.x += w;
            }
        } else {
            let lim = b.half - 2.1;
            let guard = b.rail || sh.seat.is_none() || sh.finish.is_some() || b.k != 0.0;
            if guard && sh.x.abs() > lim {
                let side = sh.x.signum();
                let hit = (sh.vx * side).max(0.0);
                sh.x = lim * side;
                if hit > 0.0 {
                    sh.vx = -sh.vx * 0.42;
                    sh.yaw -= sh.yaw * 0.35;
                }
                sh.vs *= 1.0 - (0.0006 + hit * 0.0011).min(0.09);
                if hit > 4.0 && sh.rail_cd <= 0.0 {
                    sh.rail_cd = 0.12;
                    let dmg = (hit * 0.14).min(11.0) * (1.35 - 0.8 * c.armor);
                    if sh.finish.is_none() && sh.seat.is_some() {
                        sh.energy -= dmg;
                        sh.lost[1] += dmg;
                    } else {
                        // Im Abräumer lohnt es sich, Gegner in die Wand zu drücken
                        sh.energy -= if shoved { hit * 1.2 } else { dmg * 0.2 };
                    }
                    ev.push(Event::Rail(i, hit, surface(&tr, sh.s, sh.x + side * 1.8, 0.6).0));
                }
            } else if sh.x.abs() > b.half + 1.2 {
                fall(sh, i, ev, a.t * sh.vs * 0.35 + rw * sh.vx - Vec3::Y * 8.0);
                return;
            }
            // Mittelinsel
            let wall = b.isle + 2.0;
            if b.isle > 0.05 && sh.x.abs() < wall && sh.h < 3.0 {
                let side = if sh.x == 0.0 { 1.0 } else { sh.x.signum() };
                let hit = (-sh.vx * side).max(0.0);
                sh.x = side * (sh.x.abs() + 34.0 * DT).min(wall).max(if b.isle > 1.5 { wall } else { 0.0 });
                if hit > 0.0 {
                    sh.vx = -sh.vx * 0.42;
                    sh.yaw *= 0.65;
                }
                sh.vs *= 1.0 - (0.0006 + hit * 0.0011).min(0.09);
                if hit > 4.0 && sh.rail_cd <= 0.0 {
                    sh.rail_cd = 0.12;
                    sh.energy -= (hit * 0.14).min(11.0) * (1.35 - 0.8 * c.armor) * if sh.seat.is_some() && sh.finish.is_none() { 1.0 } else { 0.2 };
                    ev.push(Event::Rail(i, hit, surface(&tr, sh.s, sh.x - side * 1.8, 0.8).0));
                }
            }
        }

        // --- Felder und Energie
        sh.charge = pad == Some(PadKind::Charge);
        if sh.charge {
            sh.energy = (sh.energy + 46.0 * DT).min(100.0);
        }
        if pad == Some(PadKind::Boost) {
            if sh.pad_t < 0.5 {
                ev.push(Event::Pad(i, PadKind::Boost));
            }
            sh.pad_t = 0.75;
        }
        if sh.energy <= 0.0 && sh.finish.is_none() {
            sh.energy = 0.0;
            sh.state = State::Out;
            sh.gone_t = 0.0;
            ev.push(Event::Explode(i, surface(&tr, sh.s, sh.x, sh.h + 0.8).0));
            if let Some((by, t)) = sh.last_hit {
                if time - t < 3.0 {
                    ev.push(Event::Ko(by, i));
                    let k = &mut self.ships[by];
                    k.kos += 1;
                    k.energy = (k.energy + 25.0).min(100.0);
                }
            }
            return;
        }

        // --- Neigung fürs Auge
        let lean = -(sh.steer * 0.42 + sh.vx / 110.0 + inp.lean * 0.3).clamp(-0.95, 0.95) - sh.ram_t * sh.ram_dir * 1.4;
        sh.roll += (-lean - sh.roll) * 7.0 * DT;
    }

    fn collide(&mut self) {
        let n = self.ships.len();
        let len = self.track.len;
        let time = self.time;
        for i in 0..n {
            for j in i + 1..n {
                let (a, b) = {
                    let (l, r) = self.ships.split_at_mut(j);
                    (&mut l[i], &mut r[0])
                };
                if !a.active() || !b.active() || (a.h - b.h).abs() > 3.0 {
                    continue;
                }
                let mut d = b.s - a.s;
                if d > len * 0.5 {
                    d -= len;
                } else if d < -len * 0.5 {
                    d += len;
                }
                let dx = b.x - a.x;
                if d.abs() > 6.2 || dx.abs() > 3.9 {
                    continue;
                }
                let (wa, wb) = (CRAFTS[a.craft].weight as f32, CRAFTS[b.craft].weight as f32);
                let (ma, mb) = (wb / (wa + wb), wa / (wa + wb));
                let side = if dx.abs() < 0.05 { if i % 2 == 0 { 1.0 } else { -1.0 } } else { dx.signum() };
                let (oy, ox) = (6.2 - d.abs(), 3.9 - dx.abs());
                let mut force;
                if ox < oy * 0.9 {
                    // seitlicher Kontakt
                    a.x -= side * ox * ma;
                    b.x += side * ox * mb;
                    let rel = (a.vx - b.vx) * side;
                    force = rel.max(0.0);
                    if rel > 0.0 {
                        a.vx -= rel * side * 1.35 * ma;
                        b.vx += rel * side * 1.35 * mb;
                    }
                } else {
                    let front = d.signum();
                    a.s -= front * oy * ma * 0.5;
                    b.s += front * oy * mb * 0.5;
                    let rel = (a.vs - b.vs) * front;
                    force = rel.max(0.0) * 0.5;
                    if rel > 0.0 {
                        a.vs -= rel * front * 1.1 * ma;
                        b.vs += rel * front * 1.1 * mb;
                    }
                    a.vx -= side * 3.0;
                    b.vx += side * 3.0;
                }
                let hurt = |from: &Ship, to: &mut Ship, id: usize, dir: f32| {
                    let npc = from.seat.is_none() && to.seat.is_none();
                    let mut dmg = force * 0.10;
                    let mut blow = 0.0;
                    let fresh = from.strike <= 0.0;
                    if fresh && from.ram_t > 0.0 && from.ram_dir * dir > 0.0 {
                        blow += 18.0;
                        to.vx += dir * 24.0;
                    }
                    if fresh && from.spin_t > 0.0 {
                        blow += 14.0;
                        to.vx += dir * 17.0;
                    }
                    if fresh && blow == 0.0 && matches!(from.attack(), Some((Attack::Blade, s)) if s * dir > 0.0) {
                        blow += BLADE_BLOW;
                        to.vx += dir * 11.0;
                    }
                    if to.ram_t > 0.0 || to.spin_t > 0.0 {
                        dmg *= 0.35;
                        blow *= 0.35;
                    }
                    if npc {
                        dmg *= 0.2;
                        // Im Abräumer sollen sich auch die Gegner gegenseitig rauskicken
                        blow *= if self.mode == Mode::Knockout { 0.6 } else { 0.35 };
                    } else if to.seat.is_some() {
                        // Gedränge soll wehtun, aber nicht das Rennen entscheiden
                        dmg *= [0.15, 0.18, 0.24][self.level.min(2)];
                        blow *= [0.26, 0.31, 0.40][self.level.min(2)];
                        // nach einem Treffer kurz Luft lassen
                        if to.last_hit.is_some_and(|(_, t)| time - t < 0.9) {
                            blow = 0.0;
                        }
                    }
                    dmg += blow;
                    if dmg > 0.4 && to.finish.is_none() {
                        let dmg = dmg * (1.45 - 0.9 * CRAFTS[to.craft].armor);
                        to.energy -= dmg;
                        to.lost[if blow > 0.0 { 3 } else { 2 }] += dmg;
                        if blow > 0.0 || from.seat.is_some() || npc || to.last_hit.is_none_or(|(_, t)| time - t > 0.9) {
                            to.last_hit = Some((id, time));
                        }
                    }
                    (dmg, blow)
                };
                let ((h1, b1), (h2, b2)) = (hurt(a, b, i, side), hurt(b, a, j, -side));
                // Die Kante der Luftbremse trifft seltener als ein gezielter Angriff
                let pause = |s: &Ship| if s.ram_t > 0.0 || s.spin_t > 0.0 { 0.35 } else { 0.7 };
                if b1 > 0.0 {
                    a.strike = pause(a);
                }
                if b2 > 0.0 {
                    b.strike = pause(b);
                }
                force = force.max((h1 + h2) * 2.0);
                if h1 > 5.0 || h2 > 5.0 {
                    a.ram_t = 0.0;
                    b.ram_t = 0.0;
                }
                if force > 5.0 && a.rail_cd.min(b.rail_cd) <= 0.0 {
                    a.rail_cd = 0.12;
                    b.rail_cd = 0.12;
                    let p = surface(&self.track, a.s, (a.x + b.x) * 0.5, a.h + 0.8).0;
                    self.events.push(Event::Bump(i, j, force, p));
                }
            }
        }
    }
}

/// Eine Runde zählt nur bei neuem Fortschritt. Wer über die Ziellinie
/// zurückrutscht und erneut vorwärts fährt, erzeugt keine Phantom-Bestzeit.
fn register_crossing(sh: &mut Ship, i: usize, time: f32, laps: i32, mode: Mode, ev: &mut Vec<Event>) {
    if sh.finish.is_some() {
        return;
    }
    if sh.lap == 1 && sh.lap_start < 0.0 {
        sh.lap_start = time;
    } else if sh.lap > 1 && sh.lap_start >= 0.0 && sh.lap as usize == sh.laps.len() + 2 {
        let lt = time - sh.lap_start;
        let best = sh.laps.iter().all(|&l| lt < l);
        sh.laps.push(lt);
        sh.lap_start = time;
        ev.push(Event::Lap(i, lt, best));
        if sh.lap > laps && mode != Mode::Knockout {
            sh.finish = Some(time);
            ev.push(Event::Finish(i));
        }
    }
}

/// Begrenze zuerst die KI, damit jeder menschliche Spieler erhalten bleibt.
pub fn append_players(grid: &mut Vec<Entry>, players: Vec<Entry>) {
    grid.truncate(CRAFTS.len().saturating_sub(players.len()));
    grid.extend(players);
}

fn fall(sh: &mut Ship, i: usize, ev: &mut Vec<Event>, v: Vec3) {
    sh.state = State::Falling;
    sh.gone_t = 0.0;
    sh.fall_off = Vec3::ZERO;
    sh.fall_v = v;
    ev.push(Event::Fall(i));
}

pub fn points(place: usize) -> u32 {
    const P: [u32; 10] = [60, 52, 46, 41, 37, 34, 31, 29, 27, 25];
    if place <= 10 { P[place.max(1) - 1] } else { (32u32).saturating_sub(place as u32).max(1).min(22) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::track;

    #[test]
    fn duplicate_craft_in_duel_keeps_both_players() {
        let mut grid: Vec<_> = (1..30).map(|craft| Entry { craft, human: None, tune: 0.5, skill: 0.5 }).collect();
        append_players(&mut grid, (0..2).map(|h| Entry { craft: 0, human: Some(h), tune: 0.5, skill: 0.5 }).collect());
        assert_eq!(grid.len(), 30);
        assert!(grid.iter().any(|e| e.human == Some(0)));
        assert!(grid.iter().any(|e| e.human == Some(1)));
    }

    #[test]
    fn crossing_back_and_forth_does_not_create_laps() {
        let mut r = Race::new(Arc::new(track::track(0)), Mode::Time, 3, 0,
            &[Entry { craft: 0, human: Some(0), tune: 0.5, skill: 0.5 }], 1);
        let sh = &mut r.ships[0];
        let mut ev = vec![];
        // Zurück und erneut über Start, dann über die erste echte Runde.
        for (lap, time) in [(1, 1.0), (1, 2.0), (2, 31.0), (2, 31.2), (3, 61.0), (4, 91.0), (5, 121.0)] {
            sh.lap = lap;
            register_crossing(sh, 0, time, 3, Mode::Time, &mut ev);
        }
        assert_eq!(sh.laps, vec![30.0, 30.0, 30.0]);
        assert_eq!(sh.finish, Some(91.0));
        assert_eq!(ev.iter().filter(|e| matches!(e, Event::Finish(_))).count(), 1);
    }

    #[test]
    fn later_retirement_ranks_ahead_of_earlier_retirement() {
        let entries = [0, 1].map(|craft| Entry { craft, human: None, tune: 0.5, skill: 0.5 });
        let mut r = Race::new(Arc::new(track::track(0)), Mode::Single, 3, 0, &entries, 1);
        r.ships[0].state = State::Out;
        r.ships[0].gone_t = 10.0;
        r.ships[1].state = State::Out;
        r.ships[1].gone_t = 1.0;
        r.update_order();
        assert_eq!(r.order, vec![1, 0]);
    }

    #[test]
    fn simulation_delta_keeps_low_fps_and_bounds_stalls() {
        assert_eq!(simulation_delta(1.0 / 12.0), 1.0 / 12.0);
        assert_eq!(simulation_delta(1.0), MAX_FRAME_TIME);
        assert_eq!(simulation_delta(-1.0), 0.0);
        assert_eq!(simulation_delta(f32::NAN), 0.0);
        for fps in [8, 12, 16, 30, 60, 120, 144, 240] {
            let mut steps = 0i32;
            let mut acc = 0.0;
            for _ in 0..fps * 5 {
                acc += simulation_delta(1.0 / fps as f32);
                while acc >= DT {
                    steps += 1;
                    acc -= DT;
                }
            }
            assert!((steps - 600).abs() <= 1, "{fps} FPS: {steps} Schritte");
        }
    }

    fn each_track<T: Send>(f: impl Fn(usize) -> T + Sync) -> Vec<T> {
        std::thread::scope(|sc| {
            let h: Vec<_> = (0..12).map(|i| { let f = &f; sc.spawn(move || f(i)) }).collect();
            h.into_iter().map(|x| x.join().unwrap()).collect()
        })
    }

    #[test]
    fn full_field_finishes_every_track() {
        let out = each_track(|i| {
            let tr = Arc::new(track::track(i));
            let grid: Vec<Entry> =
                (0..30).map(|c| Entry { craft: c, human: None, tune: 0.5, skill: c as f32 / 29.0 }).collect();
            let mut r = Race::new(tr.clone(), Mode::Single, 3, 1, &grid, 9);
            r.time = 0.0;
            let mut top = 0.0f32;
            let mut n = [0usize; 7];
            while r.time < 240.0 && r.ships.iter().any(|s| s.active() && s.finish.is_none()) {
                r.step(&[Input::default(); 2], true);
                top = top.max(r.ships.iter().map(|s| s.kmh()).fold(0.0, f32::max));
                for e in r.events.drain(..) {
                    n[match e { Event::Rail(..) => 0, Event::Boost(_) => 1, Event::Bump(..) => 2, Event::Ram(_) => 3, Event::Kick(_) => 4, Event::Land(..) => 5, _ => 6 }] += 1;
                }
            }
            let fell = r.ships.iter().filter(|s| s.fall_off != Vec3::ZERO).count();
            let done = r.ships.iter().filter(|s| s.finish.is_some()).count();
            let times: Vec<f32> = r.order.iter().filter_map(|&k| r.ships[k].finish).collect();
            let ok = r.ships.iter().all(|s| s.x.is_finite() && s.s.is_finite());
            (done, ok, format!(
                "{:15} im Ziel {:2}/30  Erster {:5.1}s  Letzter {:5.1}s  max {:4.0} km/h  Bande {:4} Boost {:3} Rempler {:4} Angriffe {:3} Driftschub {:3} Landungen {:3} Stürze {fell}",
                tr.name, done, times.first().unwrap_or(&0.0), times.last().unwrap_or(&0.0), top, n[0], n[1], n[2], n[3], n[4], n[5]
            ))
        });
        out.iter().for_each(|o| println!("{}", o.2));
        assert!(out.iter().all(|o| o.0 >= 20 && o.1));
    }

    /// Ein Mensch im Feld, gefahren vom Autopiloten, mit vollem Schaden.
    #[test]
    fn player_survives() {
        // Ein einzelner Startwert schwankt schon durch Rundung zwischen den Plattformen stark,
        // deshalb zählt der Schnitt aus mehreren
        const SEEDS: u32 = 16;
        let out = each_track(|i| {
            let tr = Arc::new(track::track(i));
            let mut dead = [0; 3];
            let mut lost = [[0f32; 4]; 3];
            for level in 0..3 {
                for k in 0..SEEDS {
                    let mut grid: Vec<Entry> = (1..30).map(|c| Entry { craft: c, human: None, tune: 0.5, skill: 1.0 - c as f32 / 32.0 }).collect();
                    grid.push(Entry { craft: 0, human: Some(0), tune: 0.5, skill: 0.6 });
                    let mut r = Race::new(tr.clone(), Mode::Cup, 3, level, &grid, 21 + 37 * k);
                    r.time = 0.0;
                    while r.time < 240.0 && r.ships[29].active() && r.ships[29].finish.is_none() {
                        r.step(&[Input::default(); 2], true);
                        r.events.clear();
                    }
                    let me = &r.ships[29];
                    dead[level] += me.finish.is_none() as u32;
                    for (sum, x) in lost[level].iter_mut().zip(me.lost) {
                        *sum += x / SEEDS as f32;
                    }
                }
            }
            (dead, format!("{:15} Ausfälle {dead:?} von {SEEDS}, Verlust Boost/Bande/Rempler/Angriffe {lost:3.0?}", tr.name))
        });
        out.iter().for_each(|o| println!("{}", o.1));
        // Novize soll fast immer ankommen, Meister darf wehtun. Ausfälle je zwölf Strecken im Schnitt
        let dead = [0, 1, 2].map(|l| out.iter().map(|o| o.0[l]).sum::<u32>() as f32 / SEEDS as f32);
        println!("Ausfälle je Stufe {dead:.2?}");
        assert!(dead[0] <= 1.0 && dead[1] <= 3.0 && dead[2] <= 5.0, "{dead:?}");
    }

    /// Kein Teil eines Gleiters darf sichtbar in der Fahrbahn stecken, auch nicht in voller Schräglage.
    #[test]
    fn hulls_stay_above_deck() {
        let hulls: Vec<Vec<Vec3>> = crate::craft::CRAFTS.iter().map(|c| crate::craft::build(c).mesh.v.iter().map(|v| Vec3::from(v.p)).collect()).collect();
        let out = each_track(|i| {
            let tr = Arc::new(track::track(i));
            let grid: Vec<Entry> = (0..30).map(|c| Entry { craft: c, human: None, tune: 0.5, skill: c as f32 / 29.0 }).collect();
            let mut r = Race::new(tr.clone(), Mode::Single, 3, 1, &grid, 9);
            r.time = 0.0;
            // je Fall: tiefster Punkt, Gleiter, Stelle, Höhe, Anteil der Lagen unter der Bahn
            let mut low = [(9.0f32, 0usize, 0.0f32, 0.0f32); 4];
            let mut bad = [0usize; 4];
            let mut all = 0usize;
            for round in 0..45 {
                for _ in 0..(0.9 / DT) as usize {
                    r.step(&[Input::default(); 2], true);
                }
                r.events.clear();
                for k in 0..30 {
                    if (k + round) % 3 != 0 || !r.ships[k].active() || r.ships[k].h < 0.0 {
                        continue;
                    }
                    all += 1;
                    let was = r.ships[k].roll;
                    for (q, roll) in [was, 0.95, -0.95, 1.8].into_iter().enumerate() {
                        r.ships[k].roll = roll;
                        let p = r.pose(k);
                        let s0 = r.ships[k].s + r.ships[k].vs * r.lag;
                        let mut min = 9.0f32;
                        for v in hulls[r.ships[k].craft].iter().step_by(3) {
                            let w = p.pos + p.right * v.x + p.up * v.y + p.fwd * v.z;
                            let a = tr.at(s0);
                            let b = tr.at(s0 + (w - a.pos).dot(a.t));
                            let d = w - b.pos;
                            let (x, y) = (d.dot(b.r), d.dot(b.u));
                            if b.gap || b.k == 0.0 && x.abs() > b.half {
                                continue;
                            }
                            let h = if b.k.abs() < 1e-4 { y } else { (1.0 / b.k.abs() - x.hypot(y - 1.0 / b.k)) * b.k.signum() };
                            min = min.min(h);
                        }
                        bad[q] += (min < 0.0) as usize;
                        if min < low[q].0 {
                            low[q] = (min, r.ships[k].craft, r.ships[k].s, r.ships[k].h);
                        }
                    }
                    r.ships[k].roll = was;
                }
            }
            (low, bad, all, tr.name.clone())
        });
        for (low, bad, all, name) in &out {
            println!("{name:15} {all} Lagen, davon im Boden: Rennen {} links {} rechts {} Rammen {}  tiefste {:.2?}", bad[0], bad[1], bad[2], bad[3], low);
        }
        let worst = out.iter().flat_map(|o| o.0).map(|l| l.0).fold(9.0f32, f32::min);
        assert!(worst > -0.05, "tiefster Punkt {worst:.2} m unter der Bahn");
    }

    /// Der Tuning-Regler muss eine Wahl bleiben: Wer sauber fährt, gewinnt mit Tempo,
    /// wer oft Tempo verliert, mit Beschleunigung.
    #[test]
    fn tuning_is_a_real_choice() {
        let times = |losses: usize| -> [f32; 2] {
            let out = each_track(|i| {
                let tr = Arc::new(track::track(i));
                let mut sum = [0.0; 2];
                for craft in [1, 8, 19, 29] {
                    let t = [0.0, 1.0].map(|tune| {
                        let mut r = Race::new(tr.clone(), Mode::Time, 3, 1, &[Entry { craft, human: Some(0), tune, skill: 0.6 }], 9);
                        r.time = 0.0;
                        let mut hit = 1;
                        while r.time < 240.0 && r.ships[0].active() && r.ships[0].finish.is_none() {
                            r.step(&[Input::default(); 2], true);
                            r.events.clear();
                            // Tempoverluste gleichmäßig über das Rennen, wie nach Bande oder Rempler
                            let done = r.ships[0].progress(tr.len) / tr.len - 1.0;
                            if hit <= losses && done > 3.0 * hit as f32 / (losses + 1) as f32 {
                                r.ships[0].vs *= 0.7;
                                hit += 1;
                            }
                        }
                        r.ships[0].finish
                    });
                    if let [Some(a), Some(b)] = t {
                        sum = [sum[0] + a, sum[1] + b];
                    }
                }
                sum
            });
            out.iter().fold([0.0; 2], |a, b| [a[0] + b[0], a[1] + b[1]])
        };
        let (clean, rough) = (times(0), times(18));
        println!("Beschleunigung / Tempo sauber {clean:.0?}, mit Verlusten {rough:.0?}");
        assert!(clean[1] < clean[0], "{clean:?}");
        assert!(rough[0] < rough[1], "{rough:?}");
    }

    /// Luftbremse, Rammen und Drehangriff treffen den, der auf der leuchtenden Seite fährt.
    #[test]
    fn attacks_hurt_only_on_the_glowing_side() {
        // Energieverlust des Nachbarn nach einem Kontakt, er fährt auf Seite `at`
        let hit = |inp: Input, at: f32| {
            let grid = [0, 1].map(|craft| Entry { craft, human: (craft == 0).then_some(0), tune: 0.5, skill: 0.5 });
            let mut r = Race::new(Arc::new(track::track(0)), Mode::Single, 3, 1, &grid, 3);
            r.time = 1.0;
            for s in &mut r.ships {
                (s.s, s.x, s.vs) = (200.0, 0.0, 200.0);
            }
            r.ships[1].x = at * 3.0;
            let mut glow = None;
            for _ in 0..12 {
                r.step(&[inp, Input::default()], false);
                glow = glow.or(r.ships[0].attack());
            }
            (100.0 - r.ships[1].energy, glow)
        };
        let gas = Input { gas: 1.0, ..Default::default() };
        let none = hit(gas, 1.0);
        assert!(none.0 < 2.0 && none.1.is_none(), "{none:?}");
        for side in [-1.0f32, 1.0] {
            let blade = Input { lean: side, ..gas };
            assert_eq!(hit(blade, side).1, Some((Attack::Blade, side)));
            assert!(hit(blade, side).0 > 5.0, "{:?}", hit(blade, side));
            assert!(hit(blade, -side).0 < 2.0, "{:?}", hit(blade, -side));
            let ram = Input { ram: side, ..gas };
            assert!(hit(ram, side).0 > hit(blade, side).0, "Rammen bleibt stärker");
            // der Drehangriff trifft rundum
            assert!(hit(Input { spin: true, ..gas }, side).0 > 8.0);
        }
    }

    /// Driften und Fliegen müssen sich lohnen.
    #[test]
    fn skills_pay_off() {
        let tr = Arc::new(track::track(0));
        let run = |f: &dyn Fn(&Ship, f32) -> Input, secs: f32| {
            let mut r = Race::new(tr.clone(), Mode::Time, 3, 1, &[Entry { craft: 0, human: Some(0), tune: 0.5, skill: 0.5 }], 3);
            r.time = 0.0;
            let mut ev = vec![];
            for _ in 0..(secs / DT) as usize {
                let i = f(&r.ships[0], r.time);
                r.step(&[i; 2], false);
                ev.append(&mut r.events);
            }
            (r.ships.remove(0), ev)
        };
        // Luftbremse dreht enger als Lenken allein
        let base = Input { gas: 1.0, steer: 1.0, ..Default::default() };
        let (a, _) = run(&|_, t| if t > 3.0 { base } else { Input { gas: 1.0, ..Default::default() } }, 3.4);
        let (b, _) = run(&|_, t| if t > 3.0 { Input { lean: 1.0, ..base } } else { Input { gas: 1.0, ..Default::default() } }, 3.4);
        println!("Gierwinkel ohne/mit Luftbremse {:.2} {:.2}", a.yaw, b.yaw);
        assert!(b.yaw > a.yaw * 1.2);
        // Nase hoch fliegt länger als Nase runter
        let air = |p: f32| {
            let (s, _) = run(&|s, _| Input { gas: 1.0, pitch: p, steer: (-s.x * 0.05 - s.yaw * 2.0).clamp(-1.0, 1.0), ..Default::default() }, 0.0);
            let mut r = Race::new(tr.clone(), Mode::Time, 3, 1, &[Entry { craft: 0, human: Some(0), tune: 0.5, skill: 0.5 }], 3);
            r.time = 0.0;
            r.ships[0] = s;
            (r.ships[0].vs, r.ships[0].s, r.ships[0].h, r.ships[0].vh, r.ships[0].loft) = (240.0, 60.0, 0.5, 22.0, true);
            let mut t = 0.0;
            while r.ships[0].h > 0.0 && t < 6.0 {
                r.step(&[Input { gas: 1.0, pitch: p, ..Default::default() }; 2], false);
                t += DT;
            }
            t
        };
        println!("Flugzeit hoch {:.2}s, neutral {:.2}s, runter {:.2}s", air(1.0), air(0.0), air(-1.0));
        assert!(air(1.0) > air(0.0) * 1.15 && air(-1.0) < air(0.0) * 0.9);
    }
}
