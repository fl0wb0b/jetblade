//! Anzeigezustand pro Fahrer. Die Uhr stammt aus der Simulation und steht bei Pause.
use crate::craft::CRAFTS;
use crate::sim::{BOOST_COST, Mode, Ship};

// Grenzwerte aus der Driftberechnung in Race. Oberhalb der
// Freigabe wächst die Dauer des Schubs noch bis zur maximalen Ladung.
pub(super) const DRIFT_READY: f32 = 0.4;
pub(super) const DRIFT_MAX: f32 = 1.3;

#[derive(PartialEq, Debug, Clone, Copy)]
pub(super) enum Boost {
    Locked,
    Low,
    Ready,
    Active,
    Off,
}

pub(super) fn boost(s: &Ship) -> Boost {
    if !s.active() || s.finish.is_some() {
        Boost::Off
    } else if s.boost_t > 0.0 {
        Boost::Active
    } else if s.lap <= 1 {
        Boost::Locked
    } else if s.energy > BOOST_COST + 1.0 {
        Boost::Ready
    } else {
        Boost::Low
    }
}

// Skalenreferenz für den Antrieb mit Boost, ohne Schubfeld, Windschatten
// und Drift. Nur der Balken sättigt, die Zahl bleibt Ship::kmh().
pub(super) fn speed_fraction(s: &Ship) -> f32 {
    let c = &CRAFTS[s.craft];
    let base = 252.0 + 26.0 * s.tune - 0.002 * (c.weight as f32 - 1300.0);
    (s.speed() / (base + 58.0 + 32.0 * c.boost)).clamp(0.0, 1.0)
}

#[derive(Default)]
pub(super) struct Reference(Vec<(f32, usize)>);

impl Reference {
    // Erste Vorwärtspassage. Rückwärtsfahrt und Stillstand erzeugen keine
    // zusätzlichen Durchgänge. Zum Interpolieren das echte Vorgängerbild nehmen.
    pub fn from_samples(g: &[[f32; 4]]) -> Self {
        let mut v = Vec::with_capacity(g.len());
        for (i, s) in g.iter().enumerate() {
            if !s[0].is_finite() {
                return Self::default();
            }
            if v.last().is_none_or(|&(p, _)| s[0] > p) {
                v.push((s[0], i));
            }
        }
        Self(v)
    }

    pub fn delta(&self, g: &[[f32; 4]], progress: f32, now: f32) -> Option<f32> {
        if self.0.len() < 2
            || !now.is_finite()
            || now < 0.0
            || !progress.is_finite()
            || progress < self.0[0].0
        {
            return None;
        }
        let j = self.0.partition_point(|&(p, _)| p < progress);
        let &(p, i) = self.0.get(j)?;
        let frame = if p == progress {
            i as f32
        } else {
            let prev = g.get(i.checked_sub(1)?)?[0];
            (i - 1) as f32 + (progress - prev) / (p - prev)
        };
        Some(now - frame / 30.0)
    }
}

#[derive(Debug, PartialEq)]
pub(super) enum Alert {
    Critical,
    Drift,
    Places(i32),
}

#[derive(Default)]
pub(super) struct Player {
    pub speed: f32,
    pub high: bool,
    pub energy_delta: f32,
    pub energy_at: f32,
    pub place_at: f32,
    pub place_dir: i32,
    pub boost_at: f32,
    pub drift_at: f32,
    last_time: Option<f32>,
    energy: f32,
    place: usize,
    settled: usize,
    next_place: f32,
    critical: bool,
    next_critical: f32,
    charged: bool,
    next_drift: f32,
    boosting: bool,
}

impl Player {
    pub fn update(&mut self, s: &Ship, mode: Mode, now: f32) -> Option<Alert> {
        let started = self.last_time.is_some();
        let dt = (now - self.last_time.unwrap_or(now)).max(0.0);
        self.last_time = Some(now);
        let target = speed_fraction(s);
        self.high = target > if self.high { 0.76 } else { 0.80 };
        let ready = s.drift > DRIFT_READY && s.active() && s.finish.is_none();
        let active = boost(s) == Boost::Active;
        if !started {
            self.speed = target;
            self.energy = s.energy;
            self.settled = s.place;
            self.place = s.place;
            self.place_at = now;
            self.boost_at = now - 1.0;
            self.drift_at = now - 1.0;
        }
        self.speed += (target - self.speed) * (1.0 - (-14.0 * dt).exp());
        if s.energy != self.energy {
            self.energy_delta = s.energy - self.energy;
            self.energy_at = now;
            self.energy = s.energy;
        }
        if active != self.boosting {
            self.boost_at = now;
        }
        self.boosting = active;
        if s.place != self.place {
            self.place_dir = self.place as i32 - s.place as i32;
            self.place = s.place;
            self.place_at = now;
        }
        let racing = now >= 0.0 && s.active() && s.finish.is_none();
        let mut alert = None;
        // Erst nach einer stabilen Platzierung melden, danach Abkühlzeit.
        if now < 2.0 {
            self.settled = s.place;
        }
        if now - self.place_at > 0.9 && self.settled != s.place {
            let gain = self.settled as i32 - s.place as i32;
            self.settled = s.place;
            if racing
                && !matches!(mode, Mode::Knockout | Mode::Time)
                && now >= self.next_place
                && gain.abs() >= 2
            {
                alert = Some(Alert::Places(gain));
                self.next_place = now + 5.0;
            }
        }
        if ready && !self.charged {
            self.drift_at = now;
            if racing && now >= self.next_drift {
                alert = Some(Alert::Drift);
                self.next_drift = now + 4.0;
            }
        }
        self.charged = ready;
        if s.energy >= 30.0 {
            self.critical = false;
        }
        if s.energy < 25.0 && !self.critical {
            self.critical = true;
            if racing && now >= self.next_critical {
                self.next_critical = now + 6.0;
                alert = Some(Alert::Critical);
            }
        }
        alert
    }
}
