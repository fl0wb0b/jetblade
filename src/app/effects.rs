//! Rein visuelle Historie. Antrieb und Kamera lesen dieselben geglätteten
//! Signale. Keine Eingaben, Schreibzugriffe auf Race oder eigenen Spieluhren.
use super::{Particle, flame, quad, sprite};
use crate::render::Spark;
use crate::save::Save;
use crate::sim::{Attack, Pose, Ship};
use crate::track::{Rng, smooth};
use glam::Vec3;
use std::collections::VecDeque;

pub(super) mod show;

const SAMPLES: usize = 24;
pub(super) const CONTACT_LIMIT: usize = 160;
pub(super) const PARTICLES: usize = CONTACT_LIMIT + 30 * 86;
pub(super) const BASE_FOV: f32 = 68.0;

pub(super) fn ease(value: f32, goal: f32, rate: f32, dt: f32) -> f32 {
    value + (goal - value) * (1.0 - (-rate * dt).exp())
}

#[derive(Clone, Copy, Default)]
struct Signals {
    speed: f32,
    gas: f32,
    boost: f32,
    pad: f32,
    draft: f32,
    drift: f32,
    slip: f32,
    kick: f32,
    accel: f32,
}

impl Signals {
    fn read(s: &Ship, kick: bool) -> Self {
        let drift = s.drift > 0.0;
        Self {
            speed: s.speed(),
            gas: s.gas.clamp(0., 1.),
            boost: f32::from(s.boost_t > 0.),
            pad: f32::from(s.pad_t > 0.),
            draft: f32::from(s.draft),
            drift: f32::from(drift),
            slip: if drift {
                (s.slip / 40.).clamp(-1., 1.)
            } else {
                0.
            },
            kick: f32::from(kick && s.kick_t > 0.),
            accel: 0.,
        }
    }

    fn power(self) -> f32 {
        0.30 + 0.46 * self.gas
            + 0.32 * smooth(0., 315., self.speed)
            + 0.68 * self.boost.max(self.pad * 0.68)
            + 0.24 * self.kick
    }

    fn length(self) -> f32 {
        smooth(12., 78., self.speed)
            * (3.
                + 13. * smooth(40., 330., self.speed)
                + 5. * self.gas
                + 17. * self.boost.max(0.65 * self.pad)
                + 6. * self.kick)
    }

    // Bei 300 km/h nahezu neutral, auch mit Boost nie über 83°.
    fn fov(self) -> f32 {
        BASE_FOV + 10.5 * smooth(62., 326., self.speed) + 4.5 * self.boost.max(self.pad * 0.44)
    }
}

#[derive(Clone, Copy)]
struct Sample {
    pos: Vec3,
    right: Vec3,
    up: Vec3,
    fwd: Vec3,
    time: f32,
}

impl Sample {
    fn new(p: &Pose, time: f32) -> Self {
        Self {
            pos: p.pos,
            right: p.right,
            up: p.up,
            fwd: p.fwd,
            time,
        }
    }

    fn point(self, n: Vec3) -> Vec3 {
        self.pos + self.right * n.x + self.up * n.y + self.fwd * n.z
    }
}

#[derive(Clone, Copy, Default)]
pub(super) struct EngineLight {
    pub(super) light: f32,
    pub(super) color: Vec3,
    power: f32,
}

pub(super) struct Motion {
    state: Signals,
    kick: bool,
    last_speed: f32,
    fov: f32,
    path: VecDeque<Sample>,
    /// Leuchtstärke des Rands links und rechts und die Farbe des Angriffs
    blade: [f32; 2],
    heat: Vec3,
}

/// Je Angriff eine Farbe, damit man ihn auch beim Gegner sofort erkennt.
fn attack_color(a: Attack) -> Vec3 {
    match a {
        Attack::Blade => Vec3::new(6.0, 0.75, 0.28),
        Attack::Ram => Vec3::new(9.0, 1.6, 0.9),
        Attack::Spin => Vec3::new(3.4, 0.7, 8.0),
    }
}

impl Motion {
    pub(super) fn new(s: &Ship) -> Self {
        let state = Signals::read(s, false);
        Self {
            state,
            last_speed: state.speed,
            fov: state.fov(),
            kick: false,
            path: VecDeque::with_capacity(SAMPLES),
            blade: [0.; 2],
            heat: Vec3::ZERO,
        }
    }

    /// Randfarbe links und rechts für die Darstellung.
    pub(super) fn edge(&self) -> [Vec3; 2] {
        self.blade.map(|k| if k > 0.01 { self.heat * k } else { Vec3::ZERO })
    }

    pub(super) fn fov(&self, save: &Save) -> f32 {
        if save.reduced_motion || !save.effects.dynamic_fov {
            BASE_FOV
        } else {
            self.fov
        }
    }

    /// Spur beenden, wenn der Gleiter an einen anderen Ort gesetzt wurde.
    pub(super) fn cut(&mut self) {
        self.path.clear();
    }

    pub(super) fn drift_kick(&self) -> bool {
        self.kick
    }

    pub(super) fn kick(&mut self) {
        self.kick = true;
    }

    // Aktionsflanken stammen aus dem 120-Hz-Schritt, unabhängig von der Bildrate.
    pub(super) fn step(&mut self, s: &Ship, dt: f32) {
        // springt an, klingt weich aus
        let attack = s.attack();
        let power = |a: Attack| if a == Attack::Blade { 0.75 } else { 1. };
        for (k, side) in [-1.0f32, 1.0].into_iter().enumerate() {
            let goal = attack.map_or(0., |(a, on)| if on == 0. || on == side { power(a) } else { 0. });
            self.blade[k] = ease(self.blade[k], goal, if goal > self.blade[k] { 30. } else { 9. }, dt);
        }
        if let Some((a, _)) = attack {
            self.heat = attack_color(a);
        }
        if !s.active() {
            self.path.clear();
            self.kick = false;
            self.state = Signals::default();
            self.fov = ease(self.fov, BASE_FOV, 5., dt);
            return;
        }
        self.kick &= s.kick_t > 0.;
        let t = Signals::read(s, self.kick);
        let a = &mut self.state;
        let quick = 1. - (-16. * dt).exp();
        let slow = 1. - (-8. * dt).exp();
        a.speed += (t.speed - a.speed) * slow;
        a.gas += (t.gas - a.gas) * quick;
        a.boost += (t.boost - a.boost) * if t.boost > 0. { quick } else { slow };
        a.pad += (t.pad - a.pad) * slow;
        a.draft += (t.draft - a.draft) * slow;
        a.drift += (t.drift - a.drift) * quick;
        a.slip += (t.slip - a.slip) * slow;
        a.kick += (t.kick - a.kick) * quick;
        let accel = ((t.speed - self.last_speed) / (115. * dt)).clamp(-1., 1.);
        a.accel += (accel - a.accel) * slow;
        self.last_speed = t.speed;
        self.fov = ease(self.fov, t.fov(), 5., dt);
    }

    // Nur ein Satz Posen für alle Düsen und beide Ansichten. Wegstrecke statt
    // Bildanzahl bestimmt die sichtbare Länge. Auch im Stand läuft der Rest aus.
    pub(super) fn record(&mut self, p: &Pose, now: f32, active: bool) {
        if !active {
            self.path.clear();
            return;
        }
        while self.path.front().is_some_and(|s| now - s.time > 0.29) {
            self.path.pop_front();
        }
        if let Some(q) = self.path.back() {
            let d = q.pos.distance_squared(p.pos);
            if d < 2.2 * 2.2 {
                return;
            }
            if d > 65. * 65. || q.time > now {
                self.path.clear();
            }
        }
        if self.path.len() == SAMPLES {
            self.path.pop_front();
        }
        self.path.push_back(Sample::new(p, now));
    }

    pub(super) fn camera(&self, save: &Save, racing: bool) -> CameraFx {
        if !racing || save.reduced_motion {
            return CameraFx::default();
        }
        let gain = save.effects.speed.gain();
        let s = self.state;
        let rush = smooth(94., 332., s.speed);
        let boost = s.boost.max(s.pad * 0.53);
        CameraFx {
            flow: Vec3::new(
                (rush * 0.74 + boost * 0.51 + s.kick * 0.16) * gain,
                s.boost * gain,
                s.draft * gain,
            ),
            pitch: (0.0045 * s.accel + 0.003 * boost) * gain.min(1.),
            bank: 0.009 * s.slip * gain.min(1.),
        }
    }

    pub(super) fn engine(&self, ship: &Ship, save: &Save) -> EngineLight {
        let color = Vec3::from(crate::craft::CRAFTS[ship.craft].glow);
        // Auch ohne Spur bleiben die bisherigen Düsen und ihre Beleuchtung erhalten.
        if save.effects.trails == crate::save::FxLevel::Off {
            let boost = ship.boost_t > 0. || ship.pad_t > 0.;
            return EngineLight {
                color: if ship.boost_t > 0. {
                    Vec3::new(1., 0.55, 0.2)
                } else {
                    color
                },
                light: (if boost { 9. } else { 3.5 }) * (0.3 + ship.gas * 0.7),
                power: (0.35 + ship.gas * 0.65) * if boost { 2.1 } else { 1. },
            };
        }
        let s = self.state;
        let col = color
            .lerp(Vec3::new(1.0, 0.82, 0.53), s.boost * 0.30)
            .lerp(Vec3::new(0.35, 1., 0.88), 0.38 * s.kick);
        EngineLight {
            light: (s.power() * 3.4).min(6.5),
            power: s.power(),
            color: col,
        }
    }

    pub(super) fn draw(
        &self,
        view: &ViewFx,
        p: &Pose,
        nozzles: &[(Vec3, f32)],
        engine: EngineLight,
        phase: f32,
        // halbe Rumpfbreite
        wide: f32,
        out: &mut Vec<Spark>,
    ) {
        let d = p.pos - view.cam;
        let dist = d.length_squared();
        if dist > 800. * 800. || d.dot(view.fwd) < -48. {
            return;
        }
        let s = self.state;
        let origin = Sample::new(p, 0.);
        self.draw_blade(view, p, wide, phase, out);
        let color = engine.color;
        let power = engine.power * (1. + 0.035 * phase.sin());
        let near = dist < view.range * view.range;
        let length = s.length() * (0.62 + 0.38 * view.trails);
        for &(n, r) in nozzles {
            let at = origin.point(n);
            if dist > 250. * 250. {
                quad(out, view.cam, at, p.up * r * 3., r * 3., color, power);
                continue;
            }
            flame(out, view.cam, at, -p.fwd, r, power, color);
            if near && view.trails > 0. && length > 0.1 {
                let glow = (0.21 + 0.28 * s.boost + 0.10 * s.pad + 0.14 * s.kick) * view.trails;
                self.ribbon(out, view, n, at, length, r * 1.35, color, glow);
            }
            let burst = s.boost.max(s.pad * 0.6).max(s.kick * 0.7) * view.trails.min(1.2);
            if near && burst > 0.05 {
                // Stoßwellenknoten im Strahl und ein Linsenstrich an der Düse
                let hot = color * 1.6 + Vec3::new(1.6, 1.9, 2.4);
                for k in 0..4 {
                    let q = r * (0.62 - 0.11 * k as f32);
                    let p = at - p.fwd * (r * (1.5 + 1.75 * k as f32) * (1. + 0.03 * (phase * 1.7).sin()));
                    quad(out, view.cam, p, view.up * q, q, hot, burst * (0.6 - 0.11 * k as f32));
                }
                sprite(out, view.cam, at, view.up * r * 5., r * 5., color * 1.5, 0.3 * burst, 4, 0);
            }
        }
        if near && view.speed > 0. && (s.drift > 0.01 || s.kick > 0.01) {
            let col = Vec3::new(1., 0.40, 0.11).lerp(Vec3::new(0.14, 1., 0.84), s.kick);
            for side in [-1., 1.] {
                let n = Vec3::new(side * 1.95, 0.10, -1.7);
                let glow = s.drift * (0.68 + 0.3 * side * s.slip) + s.kick * 0.65;
                self.ribbon(
                    out,
                    view,
                    n,
                    origin.point(n),
                    7. + 10. * s.kick,
                    0.24,
                    col,
                    glow * view.speed,
                );
            }
        }
    }

    /// Lichtklinge an der Angriffsseite. Beim Drehangriff wird daraus ein Ring um den Gleiter.
    fn draw_blade(&self, view: &ViewFx, p: &Pose, wide: f32, phase: f32, out: &mut Vec<Spark>) {
        let [l, r] = self.blade;
        let beat = 0.88 + 0.12 * (phase * 2.3).sin();
        if l.min(r) > 0.02 {
            let (k, size) = (l.min(r) * beat, wide + 1.5);
            let x = p.up.any_orthonormal_vector();
            for (grow, bright) in [(1.0, 0.9), (0.9, 0.45), (1.12, 0.3)] {
                show::ring(out, p.pos, x * (size * grow), p.up.cross(x) * (size * grow), self.heat * 0.8 + Vec3::splat(0.5), k * bright);
            }
            return;
        }
        for (k, side) in [(l, -1.0f32), (r, 1.0)] {
            if k < 0.02 {
                continue;
            }
            // Klinge ragt schräg nach hinten aus der Flanke, dazu eine Leuchtspur von der Spitze
            let k = k * beat;
            let out_dir = (p.right * side - p.fwd * 0.35).normalize();
            // etwas über der Mitte, sonst taucht sie in Schräglage in die Bahn
            let root = p.pos + p.right * (side * wide * 0.72) - p.fwd * 0.6 + p.up * 0.55;
            let at = root + out_dir * 1.25;
            quad(out, view.cam, at, out_dir * 1.9, 0.62, self.heat, 0.75 * k);
            quad(out, view.cam, at, out_dir * 1.6, 0.20, self.heat * 0.8 + Vec3::splat(2.), 1.3 * k);
            quad(out, view.cam, at, out_dir * 1.4, 0.07, Vec3::splat(8.), 1.4 * k);
            let n = Vec3::new(side * (wide * 0.72 + 2.4), 0.55, -1.4);
            self.ribbon(out, view, n, p.pos + p.right * n.x + p.up * n.y + p.fwd * n.z, 9., 0.28, self.heat, 0.55 * k);
        }
    }

    // Zwei Dreiecke pro Abschnitt. Gemeinsame Kanten und UV.y=0 nutzen das
    // vorhandene additive Querprofil ohne Lücken oder Helligkeitspumpen.
    fn ribbon(
        &self,
        out: &mut Vec<Spark>,
        view: &ViewFx,
        n: Vec3,
        start: Vec3,
        length: f32,
        width: f32,
        col: Vec3,
        alpha: f32,
    ) {
        let edge = |p: Vec3, side: Vec3, f: f32| {
            let v = |x: f32| Spark {
                p: (p + side * (width * x * (0.28 + 0.72 * f))).into(),
                uv: [x, 0.],
                c: [col.x, col.y, col.z, alpha * f * f],
            };
            [v(-1.), v(1.)]
        };
        let mut a = start;
        let mut prev = None;
        let mut dist = 0.;
        let stride = if start.distance_squared(view.cam) > 95. * 95. {
            3
        } else {
            view.stride
        };
        for q in self.path.iter().rev().step_by(stride) {
            let delta = q.point(n) - a;
            let len = delta.length();
            if len < 0.08 {
                continue;
            }
            let step = len.min(length - dist);
            let b = a + delta * (step / len);
            let side = delta.cross(view.cam - a).normalize_or(q.right);
            let [l, r] = prev.unwrap_or_else(|| edge(a, side, 1.));
            dist += step;
            let [u, v] = edge(b, side, (1. - dist / length).max(0.));
            out.extend([l, r, v, l, v, u]);
            if dist >= length {
                break;
            }
            prev = Some([u, v]);
            a = b;
        }
    }
}

#[derive(Default)]
pub(super) struct CameraFx {
    pub(super) flow: Vec3,
    pub(super) pitch: f32,
    pub(super) bank: f32,
}

pub(super) struct ViewFx {
    cam: Vec3,
    fwd: Vec3,
    pub(super) up: Vec3,
    trails: f32,
    speed: f32,
    range: f32,
    stride: usize,
}

impl ViewFx {
    pub(super) fn cam(&self) -> Vec3 {
        self.cam
    }
    pub(super) fn new(save: &Save, cam: Vec3, fwd: Vec3) -> Self {
        Self {
            cam,
            fwd,
            up: fwd.any_orthonormal_vector(),
            trails: save.effects.trails.gain(),
            speed: save.effects.speed.gain(),
            range: [135., 205., 285.][save.quality.min(2)],
            stride: if save.quality == 0 { 2 } else { 1 },
        }
    }
    pub(super) fn particle(&self, out: &mut Vec<Spark>, p: &Particle, collisions: bool) {
        let d = p.p - self.cam;
        if p.contact
            && (!collisions
                || d.length_squared() > self.range * self.range
                || d.dot(self.fwd) < -3.)
        {
            return;
        }
        let f = p.life / p.max;
        let ax = if p.contact {
            let v = p.v - p.base;
            v.normalize_or(Vec3::Y) * (v.length() * p.stretch).clamp(p.size, 1.1)
        } else {
            p.v * p.stretch
        };
        let ax = if ax.length() < p.size {
            ax.normalize_or(Vec3::Y) * p.size
        } else {
            ax
        };
        quad(out, self.cam, p.p, ax, p.size * (0.5 + 0.5 * f), p.col, f);
    }
}

// Ein eigener Zeitstempel je Bande/Gleiterpaar. Auch unterdrückte Ereignisse
// verlängern die Sperre, bis der Kontakt für eine Weile wirklich abreißt.
pub(super) struct Contacts {
    last: [[f32; 30]; 30],
}

impl Default for Contacts {
    fn default() -> Self {
        Self {
            last: [[f32::NEG_INFINITY; 30]; 30],
        }
    }
}

impl Contacts {
    pub(super) fn admit(&mut self, i: usize, j: usize, time: f32) -> bool {
        let last = std::mem::replace(&mut self.last[i.min(j)][i.max(j)], time);
        time - last > 0.32
    }
}

pub(super) enum Burst {
    Rail,
    Bump,
    Fire,
    Debris,
}

impl Burst {
    pub(super) fn emit(
        self,
        parts: &mut Vec<Particle>,
        rng: &mut Rng,
        p: Vec3,
        base: Vec3,
        emit: bool,
    ) {
        let contact = matches!(self, Self::Rail | Self::Bump);
        let (n, speed, col, size, life) = match self {
            Self::Rail => (7, 26., Vec3::new(7.5, 3.2, 0.55), 0.092, 0.32),
            Self::Bump => (9, 22., Vec3::new(6.5, 4.4, 1.7), 0.09, 0.29),
            Self::Fire => (46, 42., Vec3::new(11., 4.6, 1.2), 0.75, 1.1),
            Self::Debris => (40, 75., Vec3::new(12., 9., 5.), 0.16, 1.3),
        };
        let room = if !emit {
            0
        } else if contact {
            CONTACT_LIMIT.saturating_sub(parts.iter().filter(|p| p.contact).count())
        } else {
            n
        };
        for index in 0..n {
            // Gleiche sechs Ziehungen wie bisher, auch bei ausgeschalteten
            // Funken. Sonst ändert sich der Startwert für das nächste Rennen.
            let d = Vec3::new(rng.range(-1., 1.), rng.range(-0.4, 1.), rng.range(-1., 1.));
            let k = rng.range(0.3, 1.);
            let l = life * rng.range(0.4, 1.);
            let size = size * rng.range(0.5, 1.2);
            if index >= room || parts.len() >= PARTICLES {
                continue;
            }
            parts.push(Particle {
                p,
                v: base + d.normalize_or_zero() * speed * k,
                life: l,
                max: l,
                size,
                col,
                grav: 30.,
                stretch: if contact { 0.045 } else { 0.02 },
                contact,
                base,
            });
        }
    }
}

pub(super) fn advance(parts: &mut Vec<Particle>, dt: f32) {
    // Luftwiderstand und Schwerkraft analytisch integrieren.
    let decay = (-1.2 * dt).exp();
    let travel = (1. - decay) / 1.2;
    parts.retain_mut(|p| {
        p.life -= dt;
        if p.life <= 0. {
            return false;
        }
        let terminal = -Vec3::Y * (p.grav / 1.2);
        p.p += (p.v - terminal) * travel + terminal * dt;
        p.v = terminal + (p.v - terminal) * decay;
        true
    });
}

#[cfg(test)]
mod tests;
