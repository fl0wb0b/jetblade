//! Große Effekte: Druckwellen, Rauch, Funkenregen, Wetter am Fahrer vorbei, Blitze.
//! Eigener Zufall. Der Startwert des nächsten Rennens und die Simulation bleiben unberührt.
use super::*;
use crate::app::sprite;
use crate::save::FxLevel;
use crate::track::Env;

const LIMIT: usize = 900;
const GLOW: u32 = 0;
const RING: u32 = 2;
const SMOKE: u32 = 3;
const FLARE: u32 = 4;

struct Bit {
    p: Vec3,
    v: Vec3,
    life: f32,
    max: f32,
    /// Größe am Anfang und am Ende
    size: [f32; 2],
    col: Vec3,
    alpha: f32,
    kind: u32,
    seed: u32,
    grav: f32,
    drag: f32,
    /// Ebene eines Rings, sonst Streckung entlang der Bewegung in `x`
    axis: Vec3,
}

struct Light {
    p: Vec3,
    v: Vec3,
    power: f32,
    col: Vec3,
    life: f32,
    max: f32,
}

pub(in crate::app) struct Show {
    bits: Vec<Bit>,
    lights: Vec<Light>,
    bolt: Option<(f32, f32, f32)>,
    rng: Rng,
    /// Staub oder Gischt der Landschaft
    dust: Vec3,
    /// 1 unter freiem Himmel, 0 in Tunnel und Röhre
    open: f32,
}

impl Default for Show {
    fn default() -> Self {
        Self { bits: Vec::with_capacity(LIMIT), lights: vec![], bolt: None, rng: Rng(0x5eed), dust: Vec3::splat(0.4), open: 1. }
    }
}

impl Show {
    pub(in crate::app) fn reset(&mut self, env: Env) {
        *self = Self::default();
        self.dust = match env {
            Env::Amber => Vec3::new(0.62, 0.38, 0.18),
            Env::Coral | Env::Azure => Vec3::new(0.70, 0.86, 0.92),
            Env::Ice => Vec3::new(0.72, 0.80, 0.92),
            Env::Rust => Vec3::new(0.78, 0.48, 0.24),
            Env::Night => Vec3::new(0.10, 0.11, 0.14),
            Env::Storm => Vec3::new(0.22, 0.28, 0.29),
        };
    }

    fn unit(&mut self) -> Vec3 {
        let r = &mut self.rng;
        Vec3::new(r.range(-1., 1.), r.range(-1., 1.), r.range(-1., 1.)).normalize_or(Vec3::Y)
    }

    fn push(&mut self, b: Bit) {
        // Rauch darf nie den Platz für Treffer aufbrauchen
        if self.bits.len() < if b.kind == SMOKE { LIMIT * 2 / 3 } else { LIMIT } {
            self.bits.push(b);
        }
    }

    fn sparks(&mut self, n: usize, p: Vec3, base: Vec3, speed: f32, col: Vec3, life: f32) {
        for _ in 0..n {
            let v = base + (self.unit() + Vec3::Y * 0.35) * speed * self.rng.range(0.25, 1.);
            let l = life * self.rng.range(0.4, 1.);
            let s = self.rng.range(0.04, 0.10);
            self.push(Bit { p, v, life: l, max: l, size: [s, s * 0.3], col, alpha: 1., kind: GLOW, seed: 0, grav: 26., drag: 0.9, axis: Vec3::X * 0.035 });
        }
    }

    fn smoke(&mut self, n: usize, p: Vec3, base: Vec3, spread: f32, size: [f32; 2], alpha: f32, life: f32) {
        for _ in 0..n {
            let v = base + self.unit() * spread * self.rng.range(0.3, 1.);
            let l = life * self.rng.range(0.6, 1.);
            let (seed, tone) = ((self.rng.next() * 7.99) as u32, self.rng.range(0.75, 1.1));
            self.push(Bit { p: p + v * 0.01, v, life: l, max: l, size, col: self.dust * tone, alpha, kind: SMOKE, seed, grav: -1.2, drag: 1.6, axis: Vec3::ZERO });
        }
    }

    /// `n` ist die Achse, um die sich der Ring ausbreitet.
    fn ring(&mut self, p: Vec3, v: Vec3, n: Vec3, size: [f32; 2], col: Vec3, life: f32) {
        self.push(Bit { p, v, life, max: life, size, col, alpha: 1., kind: RING, seed: 0, grav: 0., drag: 0., axis: n });
    }

    fn flare(&mut self, p: Vec3, v: Vec3, size: f32, col: Vec3, life: f32) {
        self.push(Bit { p, v, life, max: life, size: [size, size * 0.3], col, alpha: 1., kind: FLARE, seed: 0, grav: 0., drag: 0., axis: Vec3::ZERO });
    }

    fn light(&mut self, p: Vec3, v: Vec3, power: f32, col: Vec3, life: f32) {
        if self.lights.len() < 12 {
            self.lights.push(Light { p, v, power, col, life, max: life });
        }
    }

    pub(in crate::app) fn boost(&mut self, q: &Pose, v: Vec3, col: Vec3) {
        let (p, back) = (q.pos - q.fwd * 2.6 + q.up * 0.4, v * 0.97);
        self.ring(p, back, q.fwd, [0.8, 4.4], col * 2.2 + Vec3::splat(0.5), 0.30);
        self.ring(p - q.fwd * 1.5, v * 0.93, q.fwd, [0.4, 3.0], Vec3::new(3.2, 1.7, 0.7), 0.42);
        self.sparks(26, p, v * 0.72, 15., col * 4. + Vec3::splat(1.), 0.55);
        self.light(p, v, 16., col.lerp(Vec3::new(1., 0.7, 0.4), 0.5), 0.45);
    }

    pub(in crate::app) fn pad(&mut self, q: &Pose, v: Vec3) {
        let col = Vec3::new(3.4, 1.5, 0.25);
        self.ring(q.pos, v * 0.98, q.fwd, [1.6, 4.6], col, 0.34);
        self.sparks(12, q.pos - q.up * 0.4, v * 0.8, 10., col * 1.6, 0.4);
    }

    pub(in crate::app) fn kick(&mut self, q: &Pose, v: Vec3) {
        let col = Vec3::new(0.3, 3.2, 2.5);
        self.ring(q.pos - q.fwd * 3., v * 0.97, q.fwd, [0.8, 5.2], col, 0.4);
        self.sparks(16, q.pos - q.fwd * 3., v * 0.75, 13., col * 1.6, 0.45);
    }

    /// Anhaltendes Schrammen liefert viele kleine Ereignisse, `first` nur den Aufprall.
    pub(in crate::app) fn rail(&mut self, p: Vec3, v: Vec3, force: f32, first: bool) {
        let k = (force / 26.).clamp(0.15, 1.);
        let hot = Vec3::new(9., 4.2, 0.9);
        self.sparks(if first { 14 + (26. * k) as usize } else { 8 }, p, v, 15. + 15. * k, hot, 0.55);
        if first {
            self.flare(p, v, 1.2 + 2.6 * k, Vec3::new(4., 2.4, 1.), 0.16);
            self.smoke(2 + (4. * k) as usize, p, v * 0.55, 6., [0.5, 2.8], 0.30, 0.8);
            self.light(p, v, 7. + 9. * k, Vec3::new(1., 0.6, 0.25), 0.22);
        }
    }

    pub(in crate::app) fn bump(&mut self, p: Vec3, v: Vec3, force: f32, first: bool) {
        let k = (force / 30.).clamp(0.2, 1.);
        self.sparks(if first { 16 + (22. * k) as usize } else { 6 }, p, v, 18. + 12. * k, Vec3::new(7.5, 5.6, 2.6), 0.5);
        if first {
            self.flare(p, v, 1.6 + 2.8 * k, Vec3::new(4., 3.4, 2.4), 0.18);
            let n = self.unit();
            self.ring(p, v, n, [0.3, 2.2 + 2.4 * k], Vec3::new(2., 1.7, 1.2), 0.26);
            self.light(p, v, 8. + 8. * k, Vec3::new(1., 0.85, 0.6), 0.22);
        }
    }

    pub(in crate::app) fn explode(&mut self, p: Vec3, v: Vec3) {
        let fire = Vec3::new(9., 3.4, 0.7);
        self.flare(p, v * 0.3, 15., Vec3::new(5., 3.4, 1.9), 0.35);
        self.ring(p, v * 0.3, Vec3::Y, [1., 24.], Vec3::new(3.4, 1.9, 0.8), 0.7);
        let n = self.unit();
        self.ring(p, v * 0.3, n, [1., 15.], Vec3::new(2.6, 2.1, 1.6), 0.5);
        for _ in 0..16 {
            let d = self.unit();
            let l = self.rng.range(0.35, 0.8);
            let seed = (self.rng.next() * 7.99) as u32;
            let speed = self.rng.range(4., 17.);
            self.push(Bit { p: p + d * 0.8, v: v * 0.35 + d * speed, life: l, max: l, size: [1.4, 5.2], col: fire, alpha: 0.9, kind: GLOW, seed, grav: -4., drag: 2.4, axis: Vec3::ZERO });
        }
        self.sparks(70, p, v * 0.4, 52., Vec3::new(11., 5.5, 1.6), 1.3);
        let dust = std::mem::replace(&mut self.dust, Vec3::splat(0.05));
        self.smoke(16, p, v * 0.25 + Vec3::Y * 5., 11., [2., 9.5], 0.72, 2.6);
        self.dust = dust;
        self.light(p, v * 0.3, 60., Vec3::new(1., 0.55, 0.2), 0.8);
    }

    pub(in crate::app) fn land(&mut self, q: &Pose, v: Vec3, clean: bool) {
        let p = q.pos - q.up * 0.9;
        self.ring(p, v * 0.95, q.up, [1.4, if clean { 7. } else { 10. }], self.dust * if clean { 1.4 } else { 2. }, 0.45);
        self.smoke(if clean { 5 } else { 10 }, p, v * 0.75, 12., [0.8, 3.8], 0.34, 0.9);
        if !clean {
            self.sparks(28, p, v * 0.85, 17., Vec3::new(8., 4., 1.), 0.5);
            self.light(p, v, 10., Vec3::new(1., 0.6, 0.3), 0.25);
        }
    }

    /// Funkenfontänen links und rechts, zum Start und im Ziel.
    pub(in crate::app) fn fountain(&mut self, at: [Vec3; 2], up: Vec3, col: Vec3) {
        for p in at {
            for _ in 0..46 {
                let v = up * self.rng.range(12., 30.) + self.unit() * 5.;
                let l = self.rng.range(0.7, 1.7);
                self.push(Bit { p, v, life: l, max: l, size: [0.16, 0.05], col: col * 2.6, alpha: 1., kind: GLOW, seed: 0, grav: 22., drag: 0.5, axis: Vec3::X * 0.05 });
            }
            self.light(p + up * 5., Vec3::ZERO, 26., col.normalize_or(Vec3::ONE), 1.);
        }
    }

    pub(in crate::app) fn strike(&mut self) {
        self.bolt = Some((self.rng.range(-0.8, 0.8), self.rng.range(0., 900.), 0.34));
    }

    /// Dauerhafte Spuren je Gleiter: Schub, Drift, Ladung, Schaden.
    pub(in crate::app) fn ship(&mut self, s: &Ship, q: &Pose, v: Vec3, glow: Vec3, dt: f32) {
        let tail = q.pos - q.fwd * 3.3 + q.up * 0.35;
        let chance = |r: &mut Rng, rate: f32| r.next() < rate * dt;
        if s.boost_t > 0. && chance(&mut self.rng, 70.) {
            self.sparks(1, tail, v * 0.7, 9., glow * 5. + Vec3::splat(1.), 0.45);
        }
        if s.drift > 0. && chance(&mut self.rng, 60.) {
            let edge = q.pos - q.right * (1.9 * s.slip.signum()) - q.fwd * 1.5 - q.up * 0.5;
            self.sparks(2, edge, v * 0.8, 8., Vec3::new(8., 3.4, 0.8), 0.4);
            if chance(&mut self.rng, 14.) {
                self.smoke(1, edge, v * 0.6, 3., [0.5, 2.4], 0.22, 0.7);
            }
        }
        if s.charge && chance(&mut self.rng, 55.) {
            let o = q.right * self.rng.range(-2.2, 2.2) + q.fwd * self.rng.range(-3., 3.);
            self.push(Bit { p: q.pos + o - q.up * 0.8, v: v + q.up * 7., life: 0.5, max: 0.5, size: [0.12, 0.03], col: Vec3::new(0.7, 7., 4.2), alpha: 1., kind: GLOW, seed: 0, grav: 0., drag: 0., axis: Vec3::ZERO });
        }
        // Angeschlagen: Rauchfahne, unter 15 Energie sprühen Funken
        if s.energy < 30. && chance(&mut self.rng, 16. * (1. - s.energy / 30.) + 4.) {
            let dust = std::mem::replace(&mut self.dust, Vec3::splat(0.07));
            self.smoke(1, tail + q.up * 0.5, v * 0.55 + q.up * 2., 2., [0.4, 2.2], 0.42, 0.9);
            self.dust = dust;
            if s.energy < 15. {
                self.sparks(3, q.pos + q.up * 0.4, v * 0.9, 7., Vec3::new(4., 6., 9.), 0.3);
            }
        }
    }

    pub(in crate::app) fn step(&mut self, dt: f32, covered: bool) {
        self.open = ease(self.open, f32::from(!covered), 6., dt);
        self.bits.retain_mut(|b| {
            b.life -= dt;
            b.v = b.v * (-b.drag * dt).exp() - Vec3::Y * b.grav * dt;
            b.p += b.v * dt;
            b.life > 0.
        });
        self.lights.retain_mut(|l| {
            l.life -= dt;
            l.p += l.v * dt;
            l.life > 0.
        });
        if let Some(b) = &mut self.bolt {
            b.2 -= dt;
        }
        self.bolt = self.bolt.filter(|b| b.2 > 0.);
    }

    pub(in crate::app) fn lights<'a>(&'a self) -> impl Iterator<Item = (Vec3, f32, Vec3)> + 'a {
        self.lights.iter().map(|l| (l.p, l.power * (l.life / l.max).powi(2), l.col))
    }

    /// `smoke` zuerst zeichnen: Rauch deckt, alles andere leuchtet darüber.
    pub(in crate::app) fn draw(&self, view: &ViewFx, smoke: bool, collisions: bool, out: &mut Vec<Spark>) {
        if !collisions {
            return;
        }
        for b in self.bits.iter().filter(|b| (b.kind == SMOKE) == smoke) {
            let d = b.p - view.cam;
            let dist = d.length();
            if dist > view.range * 1.6 || d.dot(view.fwd) < -3. {
                continue;
            }
            let t = 1. - b.life / b.max;
            // schnell auf, langsam aus
            let size = b.size[0] + (b.size[1] - b.size[0]) * (1. - (1. - t).powi(3));
            // direkt vor der Kamera ausblenden, damit nichts die Bahn verdeckt
            let clear = smooth(1.5, 7., dist - size * 0.5);
            let f = b.alpha * clear * if b.kind == SMOKE { (t * 9.).min(1.) * (1. - t) } else { (1. - t).powf(1.4) };
            if f < 0.004 {
                continue;
            }
            match b.kind {
                RING => {
                    let x = b.axis.any_orthonormal_vector() * size;
                    ring(out, b.p, x, b.axis.cross(x), b.col, f);
                }
                GLOW if b.axis.x > 0. => {
                    let ax = b.v * b.axis.x;
                    sprite(out, view.cam, b.p, if ax.length() < size { Vec3::Y * size } else { ax.clamp_length_max(2.6) }, size, b.col, f, GLOW, 0);
                }
                k => sprite(out, view.cam, b.p, view.up * size, size, b.col, f, k, b.seed),
            }
        }
    }

    /// Schnee, Sand, Regen und Glut in einem Würfel um die Kamera. Ohne Speicher je Teilchen:
    /// feste Zufallsorte, die beim Durchfahren vorne wieder auftauchen.
    pub(in crate::app) fn weather(&self, env: Env, view: &ViewFx, vel: Vec3, time: f32, save: &Save, out: &mut Vec<Spark>) {
        let gain = save.effects.speed.gain() * self.open;
        if gain < 0.05 || save.effects.speed == FxLevel::Off {
            return;
        }
        let calm = save.reduced_motion;
        // Farbe, Wind, Dicke, Anteil der Menge
        let (col, wind, thick, share) = match env {
            Env::Ice => (Vec3::new(0.85, 0.95, 1.1) * 0.75, Vec3::new(5., -5., 2.), 0.055, 1.0),
            Env::Rust => (Vec3::new(0.95, 0.60, 0.28) * 0.55, Vec3::new(13., 0.5, 5.), 0.045, 0.9),
            Env::Storm => (Vec3::new(0.45, 0.80, 0.85) * 0.42, Vec3::new(7., -44., 3.), 0.022, 1.0),
            Env::Amber => (Vec3::new(2.6, 1.0, 0.22), Vec3::new(3., 3.5, -2.), 0.045, 0.5),
            Env::Azure | Env::Coral => (Vec3::new(0.8, 0.95, 1.0) * 0.40, Vec3::new(4., -2., 3.), 0.035, 0.45),
            Env::Night => (Vec3::new(0.55, 0.70, 1.0) * 0.34, Vec3::new(3., -26., 2.), 0.020, 0.8),
        };
        let count = ([90., 180., 300.][(view.stride == 1) as usize + (view.range > 250.) as usize] * share * gain.min(1.3)) as u32;
        let (size, rel) = (Vec3::new(64., 34., 64.), wind - if calm { Vec3::ZERO } else { vel });
        let streak = (rel * 0.011).clamp_length_max(if calm { 0.35 } else { 3.2 });
        for i in 0..count {
            let h = |k: u32| {
                let x = (i * 3 + k).wrapping_mul(0x9e37_79b9);
                ((x ^ (x >> 15)).wrapping_mul(0x85eb_ca6b) >> 8) as f32 / 16_777_216.
            };
            let q = (Vec3::new(h(0), h(1), h(2)) + (wind * time - view.cam) / size).map(|x| x.rem_euclid(1.)) - Vec3::splat(0.5);
            let p = view.cam + q * size;
            let d = p - view.cam;
            if d.dot(view.fwd) < 2.5 {
                continue;
            }
            let far = q.abs().max_element();
            let f = (1. - smooth(0.36, 0.5, far)) * smooth(3., 11., d.length()) * gain.min(1.);
            if f > 0.02 {
                sprite(out, view.cam, p, if streak.length() < thick { Vec3::Y * thick } else { streak }, thick * (1. + d.length() * 0.02), col, f, GLOW, 0);
            }
        }
    }

    pub(in crate::app) fn lightning(&self, view: &ViewFx, out: &mut Vec<Spark>) {
        let Some((side, seed, life)) = self.bolt else { return };
        let ahead = Vec3::new(view.fwd.x, 0., view.fwd.z).normalize_or(Vec3::Z);
        let foot = view.cam + (ahead + ahead.cross(Vec3::Y) * side) * 720.;
        let h = |k: f32| ((k * 12.9898 + seed).sin() * 43758.547).rem_euclid(1.) - 0.5;
        let f = (life / 0.34) * if (life * 40.).sin() > -0.3 { 1. } else { 0.35 };
        let at = |k: i32| Vec3::new(foot.x + h(k as f32) * 74., view.cam.y + 330. - k as f32 * 36., foot.z + h(k as f32 + 50.) * 74.);
        for k in 0..12 {
            let (a, b) = (at(k), at(k + 1));
            sprite(out, view.cam, (a + b) * 0.5, (b - a) * 0.56, 2.2, Vec3::new(4., 6.5, 8.), f, GLOW, 0);
            sprite(out, view.cam, (a + b) * 0.5, (b - a) * 0.6, 13., Vec3::new(0.4, 0.8, 1.), f * 0.5, GLOW, 0);
            if k % 4 == 2 {
                let c = b + Vec3::new(h(k as f32 + 90.) * 150., -58., h(k as f32 + 130.) * 150.);
                sprite(out, view.cam, (b + c) * 0.5, (c - b) * 0.55, 1.3, Vec3::new(3., 5., 6.5), f * 0.8, GLOW, 0);
            }
        }
    }
}

/// Ring in einer festen Ebene statt zur Kamera gedreht.
pub(super) fn ring(o: &mut Vec<Spark>, c: Vec3, x: Vec3, y: Vec3, col: Vec3, al: f32) {
    let v = |a: f32, b: f32| Spark { p: (c + x * a + y * b).into(), uv: [a + 4. * RING as f32, b], c: [col.x, col.y, col.z, al] };
    let q = [v(-1., -1.), v(1., -1.), v(1., 1.), v(-1., 1.)];
    o.extend([q[0], q[1], q[2], q[0], q[2], q[3]]);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pose() -> Pose {
        Pose { pos: Vec3::ZERO, fwd: Vec3::Z, up: Vec3::Y, right: Vec3::X, shove: Vec3::ZERO }
    }

    #[test]
    fn effects_scale_with_force_stay_bounded_and_end() {
        let count = |force: f32| {
            let mut s = Show::default();
            s.rail(Vec3::ZERO, Vec3::Z * 200., force, true);
            s.bits.len()
        };
        assert!(count(3.) < count(12.) && count(12.) < count(40.));
        let mut s = Show::default();
        for _ in 0..200 {
            s.explode(Vec3::ZERO, Vec3::Z * 100.);
            s.boost(&pose(), Vec3::Z * 200., Vec3::ONE);
        }
        assert!(s.bits.len() <= LIMIT && s.lights.len() <= 12);
        for _ in 0..400 {
            s.step(1. / 120., false);
        }
        assert!(s.bits.is_empty() && s.lights.is_empty());
    }

    #[test]
    fn weather_moves_with_the_camera_and_respects_settings() {
        let s = Show::default();
        let mut save = Save::default();
        let draw = |save: &Save, cam: Vec3, vel: Vec3| {
            let mut out = vec![];
            s.weather(Env::Ice, &ViewFx::new(save, cam, Vec3::Z), vel, 3., save, &mut out);
            out
        };
        let fast = draw(&save, Vec3::ZERO, Vec3::Z * 250.);
        assert!(fast.len() > 300 && fast.len() < 300 * 6);
        assert!(draw(&save, Vec3::Z * 5000., Vec3::Z * 250.).iter().all(|q| (q.p[2] - 5000.).abs() < 40.));
        let reach = |v: &[Spark]| v.chunks(6).map(|q| (Vec3::from(q[0].p) - Vec3::from(q[2].p)).length()).fold(0., f32::max);
        save.reduced_motion = true;
        assert!(reach(&draw(&save, Vec3::ZERO, Vec3::Z * 250.)) < reach(&fast) * 0.3);
        save.effects.speed = FxLevel::Off;
        assert!(draw(&save, Vec3::ZERO, Vec3::Z * 250.).is_empty());
    }
}
