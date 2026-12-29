//! Abräumer: Die Uhr läuft ab, jeder abgeräumte Gegner packt Zeit drauf. Es kommen immer neue nach,
//! Schluss ist erst, wenn die Uhr auf null steht.
use super::*;

/// Sekunden beim Start und die Obergrenze der Uhr.
pub const START_TIME: f32 = 60.0;
const MAX_TIME: f32 = 99.0;
/// Energie der Gegner: wenige gute Treffer reichen.
const TARGET_ENERGY: f32 = 48.0;
/// So lange zählt der nächste Abschuss noch zur Serie.
pub const CHAIN_TIME: f32 = 5.0;

/// Stand der Jagd.
#[derive(Clone, Copy, Debug)]
pub struct Hunt {
    /// verbleibende Zeit
    pub left: f32,
    /// Abschüsse kurz hintereinander und Rest der Frist dafür
    pub chain: u32,
    pub chain_left: f32,
}

impl Default for Hunt {
    fn default() -> Self {
        Hunt { left: START_TIME, chain: 0, chain_left: 0.0 }
    }
}

/// Zeit für den nächsten Abschuss. Anfangs 15 Sekunden, mit jedem dritten eine weniger, mindestens 3:
/// So bleibt der Modus endlos, wird aber immer enger.
pub fn bonus(kos: u32) -> f32 {
    (15.0 - (kos / 3) as f32).max(3.0)
}

impl Race {
    /// Gegner auf Jagdenergie setzen.
    pub(super) fn hunt_start(&mut self) {
        for s in self.ships.iter_mut().filter(|s| s.human.is_none()) {
            s.energy = TARGET_ENERGY;
        }
    }

    /// Nach jedem Rechenschritt: Uhr, Zeitgutschrift und Nachschub. `from` ist das erste neue Ereignis.
    pub(super) fn hunt_step(&mut self, from: usize) {
        if self.hunt.left <= 0.0 {
            return;
        }
        self.hunt.left = (self.hunt.left - DT).max(0.0);
        self.hunt.chain_left = (self.hunt.chain_left - DT).max(0.0);
        if self.hunt.chain_left == 0.0 {
            self.hunt.chain = 0;
        }
        for e in from..self.events.len() {
            let Event::Ko(by, _) = self.events[e] else { continue };
            if self.ships[by].human.is_none() {
                continue;
            }
            self.hunt.chain += 1;
            self.hunt.chain_left = CHAIN_TIME;
            // Serien zählen doppelt: 30 statt 15 Sekunden
            let secs = bonus(self.ships[by].kos - 1) * if self.hunt.chain > 1 { 2.0 } else { 1.0 };
            self.hunt.left = (self.hunt.left + secs).min(MAX_TIME);
            self.events.push(Event::Bonus(by, secs, self.hunt.chain));
        }
        let Some(me) = self.ships.iter().position(|s| s.human.is_some()) else { return };
        let len = self.track.len;
        for i in 0..self.ships.len() {
            let s = &self.ships[i];
            let own = i == me;
            if s.state == State::Out {
                let wait = if own { 2.2 } else { 1.0 };
                self.ships[i].gone_t += DT;
                if self.ships[i].gone_t > wait {
                    self.revive(i, me);
                }
            } else if !own && s.active() {
                self.ships[i].energy = s.energy.min(TARGET_ENERGY);
                // Abgehängte und Enteilte rücken wieder in Reichweite, sonst fährt man allein
                let ahead = self.ships[i].progress(len) - self.ships[me].progress(len);
                if self.ships[me].active() && !(-420.0..750.0).contains(&ahead) {
                    self.revive(i, me);
                }
            }
        }
    }

    /// Setzt Gleiter `i` neu auf die Bahn: Gegner ein Stück vor dem Jäger, den Jäger an Ort und Stelle.
    fn revive(&mut self, i: usize, me: usize) {
        let tr = self.track.clone();
        let own = i == me;
        let hunter = &self.ships[me];
        let (from, pace) = (hunter.progress(tr.len), hunter.vs);
        let s = &mut self.ships[i];
        let mut at = if own { from } else { from + 260.0 + 300.0 * s.rng.next() };
        // nicht in Lücken, Inseln oder kurz davor
        for _ in 0..60 {
            let free = (0..8).all(|k| {
                let a = tr.at(at + k as f32 * 22.0);
                !a.gap && a.isle == 0.0 && a.rail
            });
            if free {
                break;
            }
            at += 20.0;
        }
        let half = tr.at(at).half - 4.5;
        let x = if own { 0.0 } else { (s.rng.next() * 2.0 - 1.0) * half };
        (s.lap, s.s) = ((at / tr.len).floor() as i32, at.rem_euclid(tr.len));
        (s.x, s.vx, s.h, s.vh, s.yaw, s.steer, s.lean) = (x, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
        s.vs = if own { 170.0 } else { (pace * 0.9).clamp(150.0, 235.0) };
        s.energy = if own { 100.0 } else { TARGET_ENERGY };
        (s.boost_t, s.pad_t, s.ram_t, s.spin_t, s.cool, s.drift, s.kick_t, s.strike) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
        (s.roll, s.pitch, s.loft, s.sus, s.sus_v, s.gone_t) = (0.0, 0.0, false, 0.0, 0.0, 0.0);
        (s.fall_off, s.fall_v, s.state) = (Vec3::ZERO, Vec3::ZERO, State::Racing);
        // Alte Treffer zählen nicht mehr, sonst brächte ein späterer Unfall noch Zeit
        s.last_hit = None;
        self.events.push(Event::Revive(i));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn race() -> Race {
        let grid: Vec<Entry> = (0..30).map(|c| Entry { craft: c, human: (c == 29).then_some(0), tune: 0.5, skill: 0.5 }).collect();
        let mut r = Race::new(Arc::new(crate::track::track(0)), Mode::Knockout, 3, 1, &grid, 5);
        r.time = 0.0;
        r
    }
    fn kill(r: &mut Race, i: usize) {
        (r.ships[i].energy, r.ships[i].last_hit) = (-1.0, Some((29, r.time)));
        r.step(&[Input { gas: 1.0, ..Default::default() }; 2], false);
    }

    #[test]
    fn every_kill_adds_time_and_chains_count_double() {
        let mut r = race();
        for _ in 0..240 {
            r.step(&[Input::default(); 2], false);
        }
        assert!((r.hunt.left - 58.0).abs() < 0.1, "{}", r.hunt.left);
        r.events.clear();
        kill(&mut r, 3);
        assert!((r.hunt.left - 73.0).abs() < 0.1, "{}", r.hunt.left);
        assert!(r.events.iter().any(|e| matches!(e, Event::Bonus(29, s, 1) if *s == 15.0)));
        r.events.clear();
        kill(&mut r, 4);
        assert!(r.events.iter().any(|e| matches!(e, Event::Bonus(29, s, 2) if *s == 30.0)));
        assert!(r.hunt.left <= MAX_TIME);
        // Abschüsse der KI untereinander bringen nichts
        let left = r.hunt.left;
        (r.ships[7].energy, r.ships[7].last_hit) = (-1.0, Some((8, r.time)));
        r.step(&[Input::default(); 2], false);
        assert!(r.hunt.left < left);
    }

    #[test]
    fn bonus_shrinks_but_never_vanishes() {
        assert_eq!([0, 2, 3, 15, 36, 500].map(bonus), [15.0, 15.0, 14.0, 10.0, 3.0, 3.0]);
    }

    #[test]
    fn field_refills_and_the_hunter_returns() {
        let mut r = race();
        for round in 0..3 {
            for i in 0..12 {
                kill(&mut r, i);
            }
            for _ in 0..200 {
                r.step(&[Input { gas: 1.0, ..Default::default() }; 2], false);
            }
            assert_eq!(r.ships.iter().filter(|s| s.active()).count(), 30, "Runde {round}");
        }
        assert_eq!(r.ships[29].kos, 36, "mehr als ein Startfeld");
        let near = r.ships[29].progress(r.track.len);
        assert!(r.ships[..12].iter().all(|s| (s.progress(r.track.len) - near).abs() < 1200.0));
        r.ships[29].energy = -1.0;
        r.step(&[Input::default(); 2], false);
        assert_eq!(r.ships[29].state, State::Out);
        for _ in 0..300 {
            r.step(&[Input::default(); 2], false);
        }
        assert!(r.ships[29].active() && r.ships[29].energy > 60.0 && r.ships[29].kos == 36);
    }

    #[test]
    fn pushing_off_the_track_counts_but_own_crashes_do_not() {
        let mut r = race();
        r.ships[3].last_hit = Some((29, r.time));
        (r.ships[3].state, r.ships[3].gone_t) = (State::Falling, 0.0);
        for _ in 0..190 {
            r.step(&[Input::default(); 2], false);
        }
        assert_eq!(r.ships[29].kos, 1);
        // zweimal kurz hintereinander selbst zerstört
        for _ in 0..2 {
            r.ships[29].energy = -1.0;
            for _ in 0..290 {
                r.step(&[Input::default(); 2], false);
            }
        }
        assert!(r.ships[29].active());
        assert_eq!(r.ships[29].kos, 1);
    }

    #[test]
    fn clock_runs_out_for_good() {
        let mut r = race();
        r.hunt.left = 0.02;
        for _ in 0..10 {
            r.step(&[Input::default(); 2], false);
        }
        assert_eq!(r.hunt.left, 0.0);
        kill(&mut r, 2);
        assert_eq!(r.hunt.left, 0.0);
    }
}
