//! Zustand eines Rennens sichern, zurückspulen und für das Netzwerk in Zahlen zerlegen.
use super::*;

pub const WORDS: usize = 47;

/// Rennstand nach einem Rechenschritt.
#[derive(Clone)]
pub struct Past {
    ships: Vec<Ship>,
    time: f32,
    count: i32,
}

impl Past {
    pub fn ship(&self, i: usize) -> &Ship {
        &self.ships[i]
    }
}

impl Race {
    pub fn past(&self) -> Past {
        Past { ships: self.ships.clone(), time: self.time, count: self.count }
    }
    pub fn rewind(&mut self, p: &Past) {
        self.ships.clone_from(&p.ships);
        (self.time, self.count) = (p.time, p.count);
    }
}

impl Ship {
    /// Alles, was sich im Rennen ändert. Startwerte wie Tuning und Können kennt jeder schon.
    pub fn words(&self) -> [u32; WORDS] {
        let lap = |i: usize| self.laps.get(i).copied().unwrap_or(0.0);
        let hit = self.last_hit.unwrap_or((0, 0.0));
        let state = match self.state { State::Racing => 0, State::Falling => 1, State::Out => 2 };
        let flags = state | (self.charge as u32) << 2 | (self.draft as u32) << 3 | (self.loft as u32) << 4
            | (self.finish.is_some() as u32) << 5 | (self.last_hit.is_some() as u32) << 6 | (self.laps.len().min(3) as u32) << 7;
        let f = [
            self.s, self.x, self.h, self.vh, self.yaw, self.vs, self.vx, self.steer, self.energy, self.boost_t,
            self.pad_t, self.ram_t, self.ram_dir, self.spin_t, self.cool, self.gone_t,
            self.fall_off.x, self.fall_off.y, self.fall_off.z, self.fall_v.x, self.fall_v.y, self.fall_v.z,
            self.lap_start, self.rail_cd, self.gas, self.roll, self.pitch, self.drift, self.kick_t, self.strike,
            self.sus, self.sus_v, self.slip, self.lost[0], self.lost[1], self.lost[2], self.lost[3],
            self.finish.unwrap_or(0.0), hit.1, lap(0), lap(1), lap(2),
        ];
        let mut w = [0; WORDS];
        for (w, f) in w.iter_mut().zip(f) {
            *w = f.to_bits();
        }
        w[42..].copy_from_slice(&[self.lap as u32, flags, self.kos, hit.0 as u32, self.rng.0]);
        w
    }

    /// Übernimmt einen Stand aus dem Netz. Unsinnige Werte werden abgelehnt.
    pub fn set_words(&mut self, w: &[u32; WORDS], ships: usize, len: f32) -> bool {
        let f: [f32; 42] = std::array::from_fn(|i| f32::from_bits(w[i]));
        let (lap, flags, hit) = (w[42] as i32, w[43], w[45] as usize);
        let laps = (flags >> 7 & 3) as usize;
        if f.iter().any(|v| !v.is_finite() || v.abs() > 1e6) || !(0.0..=len).contains(&f[0]) || lap.abs() > 1000 || flags & 3 == 3 || hit >= ships {
            return false;
        }
        [
            self.s, self.x, self.h, self.vh, self.yaw, self.vs, self.vx, self.steer, self.energy, self.boost_t,
            self.pad_t, self.ram_t, self.ram_dir, self.spin_t, self.cool, self.gone_t,
            self.fall_off.x, self.fall_off.y, self.fall_off.z, self.fall_v.x, self.fall_v.y, self.fall_v.z,
            self.lap_start, self.rail_cd, self.gas, self.roll, self.pitch, self.drift, self.kick_t, self.strike,
            self.sus, self.sus_v, self.slip, self.lost[0], self.lost[1], self.lost[2], self.lost[3],
        ] = std::array::from_fn(|i| f[i]);
        self.state = [State::Racing, State::Falling, State::Out][(flags & 3) as usize];
        self.charge = flags >> 2 & 1 == 1;
        self.draft = flags >> 3 & 1 == 1;
        self.loft = flags >> 4 & 1 == 1;
        self.finish = (flags >> 5 & 1 == 1).then_some(f[37]);
        self.last_hit = (flags >> 6 & 1 == 1).then_some((hit, f[38]));
        self.laps.clear();
        self.laps.extend_from_slice(&f[39..39 + laps]);
        (self.lap, self.kos, self.rng) = (lap, w[44], Rng(w[46]));
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::track;

    fn race() -> Race {
        let grid: Vec<Entry> = (0..30).map(|c| Entry { craft: c, human: (c > 27).then(|| c - 28), tune: 0.5, skill: c as f32 / 29.0 }).collect();
        let mut r = Race::new(Arc::new(track::track(3)), Mode::Single, 3, 2, &grid, 9);
        r.away = 0b11;
        r
    }

    /// Wer irgendein Feld in `words` vergisst, läuft hier sofort auseinander.
    #[test]
    fn transferred_state_continues_identically() {
        let (mut a, mut b) = (race(), race());
        for _ in 0..120 * 50 {
            a.step(&[Input::default(); 2], false);
        }
        b.time = a.time;
        b.count = a.count;
        for (x, y) in a.ships.iter().zip(&mut b.ships) {
            assert!(y.set_words(&x.words(), 30, a.track.len));
        }
        for i in 0..120 * 20 {
            a.step(&[Input::default(); 2], false);
            b.step(&[Input::default(); 2], false);
            assert!(a.ships.iter().zip(&b.ships).all(|(x, y)| x.words() == y.words()), "Schritt {i}");
        }
        assert_eq!(a.order, b.order);
    }

    /// Klinge, Rammen und Drehangriff von Menschen müssen beim Gast genauso treffen wie beim Host.
    #[test]
    fn attacks_hit_the_same_after_a_transfer() {
        let (mut a, mut b) = (race(), race());
        (a.away, b.away) = (0, 0);
        let mut hits = 0;
        for i in 0..120 * 40 {
            let side = if i / 90 % 2 == 0 { 1.0 } else { -1.0 };
            let ins = [0, 1].map(|p| Input {
                gas: 1.0, steer: side * 0.12, lean: if i / 45 % 2 == p { side } else { 0.0 },
                ram: if i % 400 == 0 { side } else { 0.0 }, spin: i % 700 == 0, ..Default::default()
            });
            a.step(&ins, false);
            b.step(&ins, false);
            // wie im Netz: regelmäßig den ganzen Stand übernehmen
            if i % 40 == 0 {
                for (x, y) in a.ships.iter().zip(&mut b.ships) {
                    assert!(y.set_words(&x.words(), 30, a.track.len));
                }
            }
            assert!(a.ships.iter().zip(&b.ships).all(|(x, y)| x.words() == y.words() && x.attack() == y.attack()), "Schritt {i}");
            hits += a.ships.iter().filter(|s| s.seat.is_some() && s.attack().is_some_and(|x| x.0 == Attack::Blade)).count();
        }
        assert!(hits > 100, "Klinge kam nicht vor");
    }

    #[test]
    fn rewinding_repeats_the_same_race() {
        let mut a = race();
        for _ in 0..1000 {
            a.step(&[Input::default(); 2], false);
        }
        let past = a.past();
        let run = |r: &mut Race| {
            for _ in 0..600 {
                r.step(&[Input::default(); 2], false);
            }
            r.ships.iter().map(|s| s.words()).collect::<Vec<_>>()
        };
        let first = run(&mut a);
        a.rewind(&past);
        assert_eq!(first, run(&mut a));
    }

    #[test]
    fn broken_state_is_rejected() {
        let mut r = race();
        let good = r.ships[0].words();
        for (i, v) in [(0, f32::NAN.to_bits()), (0, (-5.0f32).to_bits()), (5, f32::INFINITY.to_bits()), (42, 5000), (43, 3), (45, 30)] {
            let mut w = good;
            w[i] = v;
            assert!(!r.ships[0].set_words(&w, 30, r.track.len), "Feld {i}");
        }
    }
}
