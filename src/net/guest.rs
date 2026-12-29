//! Ein Spiel am Tisch: spricht mit dem Host, rechnet das Rennen voraus und übernimmt Korrekturen.
use super::host::get_ship;
use super::*;
use crate::sim::state::{Past, WORDS};
use crate::sim::{DT, State};
use std::collections::VecDeque;

const STEP: f64 = DT as f64;
/// Aufbewahrte Rennstände, zwei Sekunden
const PAST: usize = 240;
/// Ohne Nachricht vom Host gilt die Verbindung als verloren.
const LOST: f64 = 6.0;

struct Snap {
    tick: u32,
    away: u8,
    lanes: Vec<Vec<Pack>>,
    ships: Vec<(usize, [u32; WORDS])>,
}

struct Run {
    id: u32,
    seat: usize,
    delay: u32,
    tick: u32,
    acc: f64,
    /// `past[k]` ist der Stand nach Schritt `first + k`
    past: VecDeque<Past>,
    first: u32,
    lanes: [Lane; SEATS],
    tap: u8,
    snaps: Vec<Snap>,
    latest: u32,
    clock: VecDeque<f64>,
    lead: u32,
    lead_at: f64,
    ack: u32,
    news: Vec<Major>,
}

/// Was seit dem letzten Bild geschah.
#[derive(Default)]
pub struct Advance {
    pub steps: u32,
    pub events: Vec<Event>,
}

pub struct Guest {
    id: u64,
    token: u64,
    pub me: Profile,
    /// Nur beim Host gesetzt
    pub settings: Option<Settings>,
    pub start: bool,
    pub loaded: u32,
    pub back: u32,
    bye: bool,
    pub kick: Option<u32>,
    pub view: Option<Down>,
    pub refuse: Option<String>,
    pub closed: bool,
    heard: f64,
    next: f64,
    stamp: f64,
    trips: VecDeque<f64>,
    run: Option<Run>,
    pub out: Vec<Vec<u8>>,
    #[cfg(test)]
    pub jolt: [f32; 2],
}

impl Guest {
    pub fn new(id: u64, me: Profile, now: f64) -> Self {
        Self {
            id, token: 0, me, settings: None, start: false, loaded: 0, back: 0, bye: false, kick: None, view: None, refuse: None, closed: false,
            heard: now, next: now, stamp: 0.0, trips: VecDeque::new(), run: None, out: vec![],
            #[cfg(test)]
            jolt: [0.0; 2],
        }
    }

    pub fn lost(&self, now: f64) -> bool {
        self.closed || now - self.heard > LOST
    }

    /// Hin- und Rückweg in Sekunden: Mittel und typische Schwankung.
    fn trip(&self) -> (f64, f64) {
        let n = self.trips.len().max(1) as f64;
        let mean = self.trips.iter().sum::<f64>() / n;
        (mean, self.trips.iter().map(|t| (t - mean).abs()).sum::<f64>() / n)
    }

    pub fn leave(&mut self) {
        self.bye = true;
        for _ in 0..3 {
            self.talk(0.0);
        }
    }

    /// Neuer Versuch unter einer anderen Adresse.
    pub fn retry(&mut self, now: f64) {
        (self.heard, self.next, self.token) = (now, now, 0);
    }

    fn talk(&mut self, now: f64) {
        let (mean, dev) = self.trip();
        self.out.push(talk(&Up {
            version: VERSION.into(), id: self.id, token: self.token, stamp: now, need: mean * 0.5 + dev * 1.5 + 0.010, ping: (mean * 1000.0).round() as u32,
            me: self.me.clone(), settings: self.settings.clone(), start: self.start, loaded: self.loaded, back: self.back, bye: self.bye, kick: self.kick,
        }));
    }

    /// Regelmäßig aufrufen, hält die Verbindung.
    pub fn tick(&mut self, now: f64) {
        if now >= self.next {
            self.next = now + 0.15;
            self.talk(now);
        }
    }

    /// Eigene Auswahl geändert, sofort mitteilen.
    pub fn touch(&mut self) {
        self.next = 0.0;
    }

    pub fn receive(&mut self, b: &[u8], now: f64) {
        match open(b) {
            Some((TALK, b)) => {
                let Some(d) = serde_json::from_slice::<Down>(b).ok().filter(|d| d.id == self.id) else { return };
                self.heard = now;
                if d.token != self.token {
                    self.token = d.token;
                    self.next = now;
                }
                if d.closed {
                    self.closed = true;
                } else if d.refuse.is_some() {
                    self.refuse = d.refuse;
                    self.view = None;
                } else if d.seat < d.players.len() && d.players.len() <= SEATS && d.host < d.players.len() && valid(&d) {
                    if d.stamp > self.stamp {
                        self.stamp = d.stamp;
                        self.trips.push_back((now - d.stamp - d.held.clamp(0.0, 1.0)).clamp(0.0, 2.0));
                        if self.trips.len() > 24 {
                            self.trips.pop_front();
                        }
                    }
                    self.kick = self.kick.filter(|no| d.players.iter().any(|p| p.no == *no));
                    if d.phase != Phase::Lobby {
                        self.start = false;
                        self.me.ready = false;
                    }
                    self.refuse = None;
                    self.view = Some(d);
                }
            }
            Some((STATE, b)) if b.starts_with(&self.id.to_le_bytes()) => {
                self.heard = now;
                self.snapshot(&b[8..], now);
            }
            _ => {}
        }
    }

    /// Rennen aufgebaut, ab jetzt werden Zustände angenommen.
    pub fn begin(&mut self, setup: &Setup, seat: usize, race: &mut Race) {
        for s in &mut race.ships {
            s.human = (s.seat == Some(seat)).then_some(0);
        }
        self.loaded = setup.id;
        self.next = 0.0;
        self.run = Some(Run {
            id: setup.id, seat, delay: setup.delay.min(*DELAY.end()), tick: 0, acc: 0.0, past: VecDeque::from([race.past()]), first: 0, lanes: Default::default(),
            tap: 0, snaps: vec![], latest: 0, clock: VecDeque::new(), lead: 0, lead_at: 0.0, ack: 0, news: vec![],
        });
    }

    pub fn end(&mut self) {
        self.run = None;
    }

    #[cfg(test)]
    pub fn racing(&self) -> bool {
        self.run.is_some()
    }

    fn snapshot(&mut self, b: &[u8], now: f64) -> Option<()> {
        let run = self.run.as_mut()?;
        let mut b = Read(b);
        let (id, tick, slack, away, seats) = (b.u32()?, b.u32()?, b.u8()? as i8, b.u8()?, b.u8()? as usize);
        if id != run.id || seats > SEATS {
            return None;
        }
        let mut lanes = vec![];
        for _ in 0..seats {
            let n = b.u8()?;
            lanes.push((0..n).map(|_| b.bytes()).collect::<Option<Vec<Pack>>>()?);
        }
        for _ in 0..b.u8()? {
            let id = b.u32()?;
            let [kind, a, c] = b.bytes()?;
            let v = f32::from_bits(b.u32()?);
            if id == run.ack + 1 {
                run.ack = id;
                run.news.push(Major { kind, a, b: c, v });
            }
        }
        let mut ships = vec![];
        while !b.0.is_empty() {
            ships.push(get_ship(&mut b)?);
        }
        // Solange niemand hinsieht, etwa in der Wertung, nicht endlos sammeln
        if run.snaps.len() >= 64 {
            run.snaps.remove(0);
        }
        run.snaps.push(Snap { tick, away, lanes, ships });
        // Das am schnellsten zugestellte Paket verrät die Uhr des Hosts am genauesten.
        run.clock.push_back(now - tick as f64 * STEP);
        if run.clock.len() > 90 {
            run.clock.pop_front();
        }
        run.latest = run.latest.max(tick);
        // Reicht der gemeinsame Vorlauf auf dieser Leitung nicht, rechnet dieser Gast weiter voraus.
        if tick > 240 {
            if slack < 1 && now - run.lead_at > 0.1 && run.lead < 40 {
                run.lead += 1;
                run.lead_at = now;
            } else if slack < 5 && run.lead > 0 && now - run.lead_at > 0.1 {
                run.lead_at = run.lead_at.max(now - 2.0);
            } else if run.lead > 0 && now - run.lead_at > 4.0 {
                run.lead -= 1;
                run.lead_at = now;
            }
        }
        Some(())
    }

    /// Bringt das Rennen auf den Stand dieses Bildes.
    pub fn advance(&mut self, race: &mut Race, now: f64, dt: f64, input: Input) -> Advance {
        let mut ret = Advance::default();
        let owd = self.trips.iter().copied().fold(f64::MAX, f64::min).min(2.0) * 0.5;
        let over = self.view.as_ref().is_some_and(|v| v.phase == Phase::Over);
        let Some(run) = &mut self.run else { return ret };
        for s in &mut race.ships {
            s.ease = s.ease.map(|e| e * (-9.0 * dt as f32).exp());
        }
        run.tap |= pack(&input)[4] & !BRAKE;
        let mut held = pack(&input);
        held[4] &= BRAKE;

        let mut snaps = std::mem::take(&mut run.snaps);
        snaps.sort_by_key(|s| s.tick);
        // Hängt dieses Spiel hinterher, erst bis zum neuesten Stand des Hosts vorrechnen.
        let behind = snaps.last().map_or(0, |s| s.tick.saturating_sub(run.tick)).min(2400);
        for _ in 0..behind {
            run.step(race, held, &mut ret);
        }
        let jolt = run.correct(race, snaps, over);
        #[cfg(test)]
        {
            self.jolt = [self.jolt[0].max(jolt[0]), self.jolt[1].max(jolt[1])];
        }
        let _ = jolt;
        if !over && !run.clock.is_empty() {
            let base = run.clock.iter().copied().fold(f64::MAX, f64::min);
            let goal = (now - base + owd) / STEP + run.lead as f64;
            let off = goal - (run.tick as f64 + run.acc);
            if off > 60.0 {
                run.acc += off.min(2400.0);
            } else if off > -60.0 {
                // Kleine Abweichungen der Uhren unmerklich ausgleichen
                run.acc += dt / STEP * (1.0 + (off * 0.03).clamp(-0.08, 0.08));
            }
            while run.acc >= 1.0 {
                run.acc -= 1.0;
                run.step(race, held, &mut ret);
            }
            race.lag = run.acc as f32 * DT;
        } else {
            race.lag = 0.0;
        }
        ret.events.extend(run.news.drain(..).filter_map(|m| m.event(race)));
        if ret.steps > 0 {
            let last = run.tick + run.delay;
            let first = last.saturating_sub(11).max(1);
            let mut b = vec![HEAD[0], HEAD[1], STICK];
            b.extend_from_slice(&self.token.to_le_bytes());
            for v in [run.id, run.ack, first] {
                b.extend_from_slice(&v.to_le_bytes());
            }
            b.push((last - first + 1) as u8);
            (first..=last).for_each(|n| b.extend_from_slice(&run.lanes[run.seat].get(n)));
            self.out.push(b);
        }
        ret
    }
}

impl Run {
    fn inputs(&self, n: u32) -> [Input; SEATS] {
        std::array::from_fn(|h| unpack(self.lanes[h].get(n)))
    }

    /// Ein neuer Schritt. Die jetzige Eingabe gilt, wie bei allen, erst `delay` Schritte später.
    fn step(&mut self, race: &mut Race, held: Pack, ret: &mut Advance) {
        self.tick += 1;
        let mut q = held;
        q[4] |= std::mem::take(&mut self.tap);
        self.lanes[self.seat].0.insert(self.tick + self.delay, q);
        race.step(&self.inputs(self.tick), false);
        self.past.push_back(race.past());
        while self.past.len() > PAST {
            self.past.pop_front();
            self.first += 1;
        }
        if self.tick.is_multiple_of(120) {
            let keep = self.first.saturating_sub(1);
            self.lanes.iter_mut().for_each(|l| {
                let last = l.get(keep);
                l.forget(keep + 1);
                l.0.entry(keep).or_insert(last);
            });
        }
        ret.steps += 1;
        ret.events.extend(race.events.drain(..).filter(|e| Major::of(e).is_none()));
    }

    /// Setzt bestätigte Zustände an ihrem Zeitpunkt ein und rechnet von dort wieder bis jetzt.
    /// Liefert die größte Verschiebung des eigenen und der fremden Gleiter.
    fn correct(&mut self, race: &mut Race, snaps: Vec<Snap>, over: bool) -> [f32; 2] {
        let len = race.track.len;
        let shown: Vec<_> = race.ships.iter().map(|s| (s.s + s.ease[0], s.x + s.ease[1], s.h + s.ease[2], s.yaw + s.ease[3], s.state)).collect();
        let mut at = self.tick;
        let mut dirty = false;
        for snap in snaps {
            if snap.tick < self.first || snap.tick > self.tick {
                continue;
            }
            // Bis zu diesem Zeitpunkt mit den bisherigen Korrekturen weiterrechnen
            if dirty {
                self.replay(race, &mut at, snap.tick);
            }
            let k = (snap.tick - self.first) as usize;
            for (seat, known) in snap.lanes.iter().enumerate().filter(|(s, _)| *s != self.seat) {
                for (n, q) in (snap.tick..).zip(known) {
                    if self.lanes[seat].get(n) != *q {
                        dirty = true;
                    }
                    self.lanes[seat].0.insert(n, *q);
                }
            }
            let mut other = race.away != snap.away;
            let good: Vec<_> = snap.ships.iter().filter(|(i, w)| race.ships.get(*i).is_some() && self.past[k].ship(*i).words() != *w).collect();
            other |= !good.is_empty();
            if other || dirty {
                race.rewind(&self.past[k]);
                race.away = snap.away;
                let n = race.ships.len();
                for (i, w) in good {
                    race.ships[*i].set_words(w, n, len);
                }
                race.update_order();
                self.past[k] = race.past();
                at = snap.tick;
                dirty = true;
            }
            if over {
                // Das Rennen steht. Der bestätigte Stand ist der letzte, auch wenn die Vorhersage stimmte.
                race.rewind(&self.past[k]);
                race.update_order();
                at = snap.tick;
                dirty = true;
                self.past.truncate(k + 1);
                (self.tick, self.acc) = (snap.tick, 0.0);
            }
        }
        if !dirty {
            return [0.0; 2];
        }
        self.replay(race, &mut at, self.tick);
        race.events.clear();
        let mut jolt = [0.0f32; 2];
        for (ship, old) in race.ships.iter_mut().zip(shown) {
            let mut ds = (old.0 - ship.s).rem_euclid(len);
            if ds > len * 0.5 {
                ds -= len;
            }
            let e = [ds, old.1 - ship.x, old.2 - ship.h, old.3 - ship.yaw];
            // Große Sprünge und Ausfälle nicht als Gleiten zeigen
            let small = ds.abs() < 30.0 && e[1].abs() < 14.0 && old.4 == ship.state && ship.state == State::Racing;
            ship.ease = if small { e } else { [0.0; 4] };
            let j = &mut jolt[(ship.human.is_none()) as usize];
            *j = j.max(ds.abs().max(e[1].abs()));
        }
        jolt
    }

    fn replay(&mut self, race: &mut Race, at: &mut u32, to: u32) {
        while *at < to {
            *at += 1;
            race.step(&self.inputs(*at), false);
            self.past[(*at - self.first) as usize] = race.past();
        }
        race.events.clear();
    }
}

fn valid(d: &Down) -> bool {
    d.settings.track.is_none_or(|t| t < TRACKS.len())
        && d.players.iter().all(|p| p.me.craft < CRAFTS.len() && (0.0..=1.0).contains(&p.me.tune) && p.me.name.chars().count() <= NAME)
        && d.setup.as_ref().is_none_or(|s| s.settings.track.is_none_or(|t| t < TRACKS.len()))
}
