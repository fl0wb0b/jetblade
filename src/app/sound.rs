//! Was der Fahrer hört: Raum, Wandkontakt und Zündung, aus dem Rennzustand gelesen.
use crate::audio::Place;
use crate::sim::Ship;
use crate::track::{Env, Track};
use std::f32::consts::PI;

/// Merkt sich, was für die Übergänge nötig ist.
#[derive(Default)]
pub(super) struct Ear {
    inside: bool,
    /// Sekunden ohne Gas
    idle: f32,
}

/// Einmalige Geräusche dieses Bildes.
#[derive(Default, Debug, PartialEq)]
pub(super) struct Cues {
    pub(super) portal: bool,
    pub(super) ignite: bool,
}

impl Ear {
    pub(super) fn listen(&mut self, tr: &Track, s: &Ship, dt: f32) -> Cues {
        let inside = place(tr, s).wet > 0.4;
        let cues = Cues {
            portal: inside != self.inside && s.vs > 80.0,
            // nur nach echtem Rollen, nicht bei jedem Antippen
            ignite: s.gas > 0.6 && self.idle > 0.45,
        };
        self.inside = inside;
        self.idle = if s.gas < 0.3 { self.idle + dt } else if s.gas > 0.6 { 0.0 } else { self.idle };
        cues
    }
}

/// Raum am Ort des Gleiters.
pub(super) fn place(tr: &Track, s: &Ship) -> Place {
    let a = tr.at(s.s);
    // Anteil des geschlossenen Querschnitts, negativ gewölbte Stücke sind Säulen und offen
    let shut = (a.k * a.half / PI).clamp(0.0, 1.0);
    if a.tunnel {
        Place::TUNNEL
    } else if shut > 0.2 {
        Place { wet: Place::PIPE.wet * shut, ..Place::PIPE }
    } else if matches!(tr.env, Env::Night | Env::Coral) {
        Place::CITY
    } else {
        Place::OPEN
    }
}

/// Schleift der Gleiter gerade an Bande oder Mittelinsel? Stärke 0 bis 1 und Seite, 1 ist rechts.
pub(super) fn scraping(tr: &Track, s: &Ship) -> (f32, f32) {
    let a = tr.at(s.s);
    let shut = a.k.abs() * a.half > PI * 0.97;
    if !s.active() || s.h > 1.5 || shut {
        return (0.0, 0.0);
    }
    let force = (s.vs / 210.0).clamp(0.0, 1.0);
    let wall = a.half - 2.1;
    if (a.rail || a.k != 0.0) && s.x.abs() > wall - 0.10 {
        return (force, s.x.signum());
    }
    if a.isle > 0.05 && s.x.abs() < a.isle + 2.1 {
        return (force, -s.x.signum());
    }
    (0.0, 0.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::{Entry, Mode, Race};
    use std::sync::Arc;

    fn race(id: usize) -> Race {
        Race::new(Arc::new(crate::track::track(id)), Mode::Time, 3, 0, &[Entry { craft: 0, human: Some(0), tune: 0.5, skill: 0.5 }], 7)
    }

    #[test]
    fn tunnels_and_pipes_sound_closed_and_announce_themselves_once() {
        // Lagunenring hat einen Tunnel, Tiefenrausch eine Röhre
        for (id, want) in [(1, Place::TUNNEL), (6, Place::PIPE)] {
            let mut r = race(id);
            let tr = r.track.clone();
            let (mut ear, mut cues, mut hit) = (Ear::default(), 0, false);
            let s = &mut r.ships[0];
            (s.vs, s.gas) = (250.0, 1.0);
            for k in 0..tr.samples.len() {
                s.s = k as f32 * tr.step;
                cues += ear.listen(&tr, s, 0.016).portal as i32;
                hit |= place(&tr, s) == want;
            }
            assert!(hit, "{}", tr.name);
            // je Durchfahrt genau einmal hinein und einmal hinaus
            assert!(cues >= 2 && cues % 2 == 0 && cues <= 8, "{} {cues}", tr.name);
        }
    }

    #[test]
    fn scraping_needs_contact_and_knows_the_side() {
        let mut r = race(0);
        let tr = r.track.clone();
        let s = &mut r.ships[0];
        (s.s, s.vs, s.x) = (120.0, 250.0, 0.0);
        let wall = tr.at(s.s).half - 2.1;
        assert_eq!(scraping(&tr, s).0, 0.0);
        s.x = wall;
        assert_eq!(scraping(&tr, s), (1.0, 1.0));
        s.x = -wall;
        assert_eq!(scraping(&tr, s), (1.0, -1.0));
        s.vs = 20.0;
        assert!(scraping(&tr, s).0 < 0.15);
        s.h = 4.0;
        assert_eq!(scraping(&tr, s).0, 0.0);
    }

    #[test]
    fn engine_only_lights_up_after_real_coasting() {
        let mut r = race(0);
        let tr = r.track.clone();
        let mut ear = Ear::default();
        let s = &mut r.ships[0];
        let mut press = |gas: f32, secs: f32| {
            s.gas = gas;
            (0..(secs * 60.0) as i32).filter(|_| ear.listen(&tr, s, 1.0 / 60.0).ignite).count()
        };
        assert_eq!(press(1.0, 1.0), 0);
        assert_eq!(press(0.0, 0.2) + press(1.0, 0.5), 0, "kurzes Lupfen");
        assert_eq!(press(0.0, 1.0) + press(1.0, 0.5), 1);
    }
}
