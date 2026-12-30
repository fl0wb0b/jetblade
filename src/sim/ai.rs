//! Fahrentscheidungen der KI: wohin auf der Bahn und wann Schub. Rechnet nur mit dem Rennzustand,
//! ohne eigenen Zufall und ohne eigene Uhr, damit Läufe wiederholbar bleiben.
use super::*;

/// Seitenabstand, ab dem sich zwei Gleiter nicht mehr berühren, mit etwas Luft.
const ROOM: f32 = 4.7;

impl Race {
    /// Freie Spur in der Nähe von `want`. `reach` ist die nutzbare halbe Bahnbreite.
    /// Bewertet feste Spuren: Umweg, Verkehr voraus und Gleiter daneben.
    pub(super) fn free_line(&self, i: usize, want: f32, reach: f32) -> f32 {
        let me = &self.ships[i];
        let want = want.clamp(-reach, reach);
        // Seitlicher Spielraum bis zu den Nachbarn auf gleicher Höhe
        let (mut left, mut right) = (-reach, reach);
        let mut ahead = [(0.0f32, 0.0f32, 0.0f32); 30];
        let mut n = 0;
        let sight = 55.0 + 35.0 * me.skill;
        for (j, o) in self.ships.iter().enumerate() {
            if j == i || !o.active() || (o.h - me.h).abs() > 3.0 {
                continue;
            }
            let d = self.track.delta(me.s, o.s);
            if d.abs() < 9.0 {
                // Wer daneben liegt, bekommt Platz, auch wenn er herüberzieht
                let x = o.x + o.vx * 0.15;
                if o.x >= me.x { right = right.min(x - ROOM) } else { left = left.max(x + ROOM) }
            } else if d > 0.0 && d < sight {
                ahead[n] = (d, o.x + o.vx * 0.3, me.vs - o.vs);
                n += 1;
            }
        }
        if left > right {
            // Eingeklemmt: Mitte der Lücke halten
            return ((left + right) * 0.5).clamp(-reach, reach);
        }
        let cost = |x: f32| {
            let mut c = (x - want).abs() / reach + 0.45 * (x - me.x).abs() / reach;
            for &(d, ox, closing) in &ahead[..n] {
                let over = 1.0 - (x - ox).abs() / ROOM;
                if over > 0.0 {
                    let near = 1.0 - d / sight;
                    c += 2.4 * over.min(0.6) * near * (0.35 + closing / 18.0).clamp(0.0, 1.6);
                    // Gute Fahrer hängen sich in den Windschatten, bis sie nah genug zum Ausscheren sind
                    if (20.0..52.0).contains(&d) && closing < 12.0 {
                        c -= 0.55 * me.skill * over;
                    }
                }
            }
            c
        };
        let mut best = want.clamp(left, right);
        let mut low = cost(best);
        for k in 0..=12 {
            let x = (reach * (k as f32 / 6.0 - 1.0)).clamp(left, right);
            let c = cost(x);
            if c < low {
                (best, low) = (x, c);
            }
        }
        best
    }

    /// Lenkung auf die Spur `want`, dazu der Anteil der Lenkfähigkeit, den die Kurve hier verlangt.
    pub(super) fn hold_line(&self, i: usize, want: f32) -> (f32, f32) {
        let me = &self.ships[i];
        let v = me.vs.max(60.0);
        let bow = |t: f32| {
            let a = self.track.at(me.s + v * t);
            let (_, _, rr) = cross(a.k, me.x);
            a.kv.dot(a.r * rr.0 + a.u * rr.1)
        };
        let bend = bow(0.06) * me.vs / turn_rate(me.vs);
        let side = ((want - me.x) / (v * 0.5)).clamp(-0.25, 0.25);
        let drift = me.vx / v;
        // Vorhaltewinkel: In der Kurve rutscht der Gleiter nach außen. So weit muss die Nase nach
        // innen zeigen, damit die Haftung ihn auf der Spur hält. Gleiche Haftung wie in `drive`.
        let grip = 3.4 + 3.4 * CRAFTS[me.craft].grip;
        let nose = (drift + (bow(0.12) * v + 7.0 * (side - drift)) / grip).clamp(-0.6, 0.6);
        ((nose - me.yaw) * 8.0 + bend, bend.abs())
    }

    /// Lohnt sich jetzt ein Boost? Freie Gerade voraus und genug Energie bis zum nächsten Laden.
    pub(super) fn boost_pays(&self, i: usize) -> bool {
        let me = &self.ships[i];
        let v = me.vs.max(60.0);
        let straight = [0.2f32, 0.6, 1.0, 1.4].iter().all(|t| {
            let a = self.track.at(me.s + v * t);
            a.k.abs() * a.half > 1.5 || (a.kv.dot(a.r) * v / turn_rate(v)).abs() < 0.42
        });
        straight && me.pad_t <= 0.0 && !self.ships.iter().enumerate().any(|(j, o)| {
            j != i && o.active() && (o.x - me.x).abs() < 4.0 && (0.0..45.0).contains(&self.track.delta(me.s, o.s))
        })
    }

    /// Tagesform von -1 bis 1. Schwankt langsam und bei jedem Fahrer anders.
    pub(super) fn form(&self, i: usize) -> f32 {
        let me = &self.ships[i];
        let (a, b) = (me.seek * 40.0, me.lane * 23.0);
        let t = self.time;
        0.6 * (t / (5.0 + 3.0 * me.seek) + a).sin() + 0.4 * (t / 2.7 + b).sin()
    }

    /// Fahrfehler dieses Augenblicks. Alle paar Sekunden entscheidet sich neu, ob einer passiert:
    /// auf niedriger Stufe, bei schwachen Fahrern und in schlechter Form öfter.
    pub(super) fn slip_up(&self, i: usize) -> Option<Mistake> {
        const EVERY: f32 = 4.5;
        let me = &self.ships[i];
        // Menschen im Autopilot, auch im Netz, und der Ausrollende nach dem Ziel fahren sauber
        if me.seat.is_some() || me.finish.is_some() || self.time < 3.0 {
            return None;
        }
        let t = self.time / EVERY + me.seek * 7.0;
        let dice = |k: u32| {
            let x = (t as u32).wrapping_mul(0x9e37_79b9) ^ (i as u32 + 1).wrapping_mul(0x85eb_ca6b) ^ k.wrapping_mul(0xc2b2_ae35);
            let x = (x ^ (x >> 15)).wrapping_mul(0x2c1b_3c6d);
            ((x ^ (x >> 13)) >> 8) as f32 / 16_777_216.0
        };
        let odds = [0.34, 0.20, 0.09][self.level.min(2)] * (1.35 - 0.7 * me.skill) * (1.0 - 0.45 * self.form(i));
        // Dauer 0,6 bis 1,5 s
        if dice(1) > odds || t.fract() * EVERY > 0.6 + 0.9 * dice(2) {
            return None;
        }
        let side = if dice(4) < 0.5 { -1.0 } else { 1.0 };
        Some(match (dice(3) * 4.0) as u32 {
            0 => Mistake::Wide,
            1 => Mistake::Lift,
            2 => Mistake::Weave(side),
            _ => Mistake::Drift(side),
        })
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Mistake {
    /// Kurve zu spät gelesen: trägt nach außen
    Wide,
    /// unnötig vom Gas
    Lift,
    /// verrissen und zu stark korrigiert
    Weave(f32),
    /// unaufmerksam, treibt von der Spur
    Drift(f32),
}

#[cfg(test)]
mod tests {
    use super::*;

    fn race(level: usize, humans: usize) -> Race {
        let grid: Vec<Entry> = (0..30).map(|c| Entry { craft: c, human: (c < humans).then_some(c), tune: 0.5, skill: c as f32 / 29.0 }).collect();
        Race::new(Arc::new(crate::track::track(1)), Mode::Single, 3, level, &grid, 9)
    }

    #[test]
    fn mistakes_fade_with_level_repeat_exactly_and_spare_humans() {
        let count = |level: usize| {
            let mut r = race(level, 1);
            let mut n = 0;
            for k in 0..900 {
                r.time = 3.0 + k as f32 * 0.1;
                assert_eq!(r.slip_up(0), None, "Mensch");
                for i in 1..30 {
                    let form = r.form(i);
                    assert!((-1.0..=1.0).contains(&form));
                    assert_eq!(r.slip_up(i), r.slip_up(i));
                    n += r.slip_up(i).is_some() as i32;
                }
            }
            n as f32 / (900.0 * 29.0)
        };
        let share = [0, 1, 2].map(count);
        assert!(share[0] > share[1] * 1.3 && share[1] > share[2] * 1.5, "{share:?}");
        // Fehler bleiben die Ausnahme, fehlen aber auch auf Meister nicht
        assert!(share[0] < 0.12 && share[2] > 0.005, "{share:?}");
    }

    #[test]
    fn free_line_passes_slower_ships_and_leaves_room_beside() {
        let mut r = race(1, 0);
        for (k, s) in r.ships.iter_mut().enumerate() {
            // alle anderen weit weg
            (s.s, s.x, s.vs, s.vx) = (600.0 + 100.0 * k as f32, 0.0, 200.0, 0.0);
        }
        (r.ships[0].s, r.ships[0].vs) = (100.0, 260.0);
        assert!(r.free_line(0, 0.0, 10.0).abs() < 0.01, "freie Bahn: Ideallinie");
        (r.ships[1].s, r.ships[1].vs) = (130.0, 215.0);
        assert!(r.free_line(0, 0.0, 10.0).abs() > 2.5, "Langsamer voraus: ausweichen");
        (r.ships[1].s, r.ships[1].x) = (102.0, 5.0);
        assert!(r.free_line(0, 8.0, 10.0) <= 0.31, "Nachbar rechts: nicht hineinziehen");
    }

    /// Vor der Überarbeitung schrammte jeder KI-Gleiter rund zehnmal pro Rennen an der Bande.
    #[test]
    fn field_drives_cleanly_on_narrow_tracks() {
        for id in [1, 5, 8] {
            let tr = Arc::new(crate::track::track(id));
            let grid: Vec<Entry> = (0..30).map(|c| Entry { craft: c, human: None, tune: 0.5, skill: c as f32 / 29.0 }).collect();
            let mut r = Race::new(tr.clone(), Mode::Single, 3, 1, &grid, 9);
            let mut rail = 0;
            while r.time < 80.0 {
                r.step(&[Input::default(); 2], true);
                rail += r.events.drain(..).filter(|e| matches!(e, Event::Rail(..))).count();
            }
            assert!(rail < 30 * 7, "{}: {rail} Bandenkontakte", tr.name);
        }
    }
}
