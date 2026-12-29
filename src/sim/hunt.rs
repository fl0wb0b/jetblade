//! Abräumer: Alle gegen alle, niemand kommt zurück. Wer zerstört ist, ist raus, der Letzte gewinnt.
//! Der Spieler hat dabei eine Uhr. Jeder Rausgekickte packt Zeit drauf, bei null ist auch er raus.
use super::*;

/// Sekunden auf der Uhr beim Start und je Abschuss. In einer Serie zählt ein Abschuss doppelt.
pub const START_TIME: f32 = 60.0;
pub const BONUS: f32 = 15.0;
/// Höchstens so viel Energie haben Gegner: wenige gute Treffer reichen.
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

impl Race {
    /// Gegner auf Jagdenergie setzen.
    pub(super) fn hunt_start(&mut self) {
        for s in self.ships.iter_mut().filter(|s| s.human.is_none()) {
            s.energy = TARGET_ENERGY;
        }
    }

    /// Wie viele noch dabei sind, der Spieler eingeschlossen.
    pub fn alive(&self) -> usize {
        self.ships.iter().filter(|s| s.state != State::Out).count()
    }

    /// Entschieden, sobald der Spieler raus ist oder nur noch einer fährt.
    pub fn hunt_over(&self) -> bool {
        self.alive() <= 1 || self.ships.iter().filter(|s| s.human.is_some()).all(|s| s.state == State::Out)
    }

    /// Nach jedem Rechenschritt: Uhr, Zeitgutschrift und Anschluss ans Feld. `from` ist das erste neue Ereignis.
    pub(super) fn hunt_step(&mut self, from: usize) {
        for e in from..self.events.len() {
            let Event::Ko(by, _) = self.events[e] else { continue };
            if self.ships[by].human.is_none() || !self.ships[by].active() {
                continue;
            }
            self.hunt.chain += 1;
            self.hunt.chain_left = CHAIN_TIME;
            let secs = BONUS * if self.hunt.chain > 1 { 2.0 } else { 1.0 };
            self.hunt.left += secs;
            self.events.push(Event::Bonus(by, secs, self.hunt.chain));
        }
        if self.hunt_over() {
            return;
        }
        let Some(me) = self.ships.iter().position(|s| s.human.is_some()) else { return };
        self.hunt.left = (self.hunt.left - DT).max(0.0);
        self.hunt.chain_left = (self.hunt.chain_left - DT).max(0.0);
        if self.hunt.chain_left == 0.0 {
            self.hunt.chain = 0;
        }
        if self.hunt.left == 0.0 {
            if self.ships[me].active() {
                let s = &mut self.ships[me];
                (s.state, s.gone_t, s.energy) = (State::Out, 0.0, 0.0);
                let at = surface(&self.track, s.s, s.x, s.h + 0.8).0;
                self.events.push(Event::Explode(me, at));
            }
            return;
        }
        let len = self.track.len;
        for i in 0..self.ships.len() {
            if i == me || !self.ships[i].active() {
                continue;
            }
            self.ships[i].energy = self.ships[i].energy.min(TARGET_ENERGY);
            // Abgehängte und Enteilte rücken wieder in Reichweite, sonst fährt man allein
            let ahead = self.ships[i].progress(len) - self.ships[me].progress(len);
            if self.ships[me].active() && !(-420.0..750.0).contains(&ahead) {
                self.regroup(i, me);
            }
        }
    }

    /// Setzt einen Gegner ein Stück vor den Spieler. Energie und Abschüsse behält er.
    fn regroup(&mut self, i: usize, me: usize) {
        let tr = self.track.clone();
        let (from, pace) = (self.ships[me].progress(tr.len), self.ships[me].vs);
        let s = &mut self.ships[i];
        let mut at = from + 260.0 + 300.0 * s.rng.next();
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
        (s.lap, s.s) = ((at / tr.len).floor() as i32, at.rem_euclid(tr.len));
        (s.x, s.vx, s.h, s.vh, s.yaw, s.steer) = ((s.rng.next() * 2.0 - 1.0) * half, 0.0, 0.0, 0.0, 0.0, 0.0);
        s.vs = (pace * 0.9).clamp(150.0, 235.0);
        (s.boost_t, s.pad_t, s.ram_t, s.spin_t, s.drift, s.kick_t) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
        (s.roll, s.pitch, s.loft, s.sus, s.sus_v) = (0.0, 0.0, false, 0.0, 0.0);
        s.last_hit = None;
        self.events.push(Event::Regroup(i));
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
    fn run(r: &mut Race, steps: usize) {
        for _ in 0..steps {
            r.step(&[Input { gas: 1.0, ..Default::default() }; 2], false);
        }
    }
    fn kill(r: &mut Race, i: usize, by: usize) {
        (r.ships[i].energy, r.ships[i].last_hit) = (-1.0, Some((by, r.time)));
        run(r, 1);
    }

    #[test]
    fn every_kill_adds_time_and_chains_count_double() {
        let mut r = race();
        run(&mut r, 240);
        assert!((r.hunt.left - 58.0).abs() < 0.1, "{}", r.hunt.left);
        r.events.clear();
        kill(&mut r, 3, 29);
        assert!((r.hunt.left - 73.0).abs() < 0.1, "{}", r.hunt.left);
        assert!(r.events.iter().any(|e| matches!(e, Event::Bonus(29, s, 1) if *s == 15.0)));
        kill(&mut r, 4, 29);
        assert!(r.events.iter().any(|e| matches!(e, Event::Bonus(29, s, 2) if *s == 30.0)));
        // Abschüsse der Gegner zählen für deren Rang, bringen dem Spieler aber keine Zeit
        let left = r.hunt.left;
        kill(&mut r, 7, 8);
        assert!(r.hunt.left < left && r.ships[8].kos == 1);
    }

    #[test]
    fn nobody_returns_and_the_last_one_wins() {
        let mut r = race();
        for i in 0..28 {
            kill(&mut r, i, 29);
        }
        run(&mut r, 400);
        assert_eq!(r.alive(), 2);
        assert!(!r.hunt_over());
        kill(&mut r, 28, 29);
        assert!(r.hunt_over());
        assert_eq!((r.ships[29].place, r.ships[29].kos), (1, 29));
        // danach steht die Uhr
        let left = r.hunt.left;
        run(&mut r, 600);
        assert_eq!(r.hunt.left, left);
        assert_eq!(r.ships[28].place, 2, "zuletzt raus heißt Platz zwei");
    }

    #[test]
    fn own_crash_is_final_and_ranks_behind_survivors() {
        let mut r = race();
        kill(&mut r, 3, 8);
        kill(&mut r, 4, 8);
        kill(&mut r, 29, 9);
        assert!(r.hunt_over());
        assert_eq!(r.ships[29].place, r.alive() + 1);
        assert_eq!(r.ships[8].place, 1, "vorn steht, wer am meisten abgeräumt hat");
        run(&mut r, 1200);
        assert_eq!(r.ships[29].state, State::Out);
    }

    #[test]
    fn empty_clock_ends_the_run() {
        let mut r = race();
        r.hunt.left = 0.02;
        run(&mut r, 10);
        assert_eq!((r.hunt.left, r.ships[29].state), (0.0, State::Out));
        assert!(r.hunt_over() && r.events.iter().any(|e| matches!(e, Event::Explode(29, _))));
    }

    #[test]
    fn pushing_off_the_track_counts() {
        let mut r = race();
        r.ships[3].last_hit = Some((29, r.time));
        (r.ships[3].state, r.ships[3].gone_t) = (State::Falling, 0.0);
        run(&mut r, 190);
        assert_eq!(r.ships[29].kos, 1);
    }

    #[test]
    fn stragglers_catch_up_with_their_damage() {
        let mut r = race();
        run(&mut r, 1200);
        r.ships[5].energy = 11.0;
        r.ships[5].lap -= 1;
        run(&mut r, 1);
        let gap = r.ships[5].progress(r.track.len) - r.ships[29].progress(r.track.len);
        assert!((200.0..800.0).contains(&gap) && r.ships[5].energy <= 11.5, "{gap} {}", r.ships[5].energy);
    }
}
