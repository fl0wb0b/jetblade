//! Baut die sichtbare Welt einer Strecke: Fahrbahn, Banden, Tore, Landschaft, Bauten.
use crate::craft::*;
use crate::sim::cross;
use crate::track::{Env, PadKind, Rng, Track, smooth};
use glam::{Quat, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

mod scenery;

#[derive(Clone, Copy)]
pub struct Look {
    pub sky: usize,
    pub sun: Vec3,
    pub sun_col: Vec3,
    pub sky_gain: f32,
    pub fog: f32,
    pub acc_a: Vec3,
    pub acc_b: Vec3,
    pub ground: Vec3,
    pub kind: f32,
    pub exposure: f32,
    /// Wie stark Fenster und Lichter leuchten.
    pub lamps: f32,
}

fn dir(az: f32, el: f32) -> Vec3 {
    let (a, e) = (az.to_radians(), el.to_radians());
    Vec3::new(a.sin() * e.cos(), e.sin(), a.cos() * e.cos())
}

pub fn look(e: Env) -> Look {
    let c = Vec3::new;
    match e {
        Env::Amber => Look { sky: 0, sun: dir(118., 17.), sun_col: c(5.2, 2.9, 1.35), sky_gain: 1.15, fog: 0.00016, acc_a: c(1.0, 0.36, 0.08), acc_b: c(0.2, 0.9, 0.85),
            ground: c(0.55, 0.33, 0.16), kind: 0., exposure: 0.95, lamps: 0.8 },
        Env::Coral => Look { sky: 1, sun: dir(60., 42.), sun_col: c(4.6, 4.1, 3.4), sky_gain: 1.1, fog: 0.00011, acc_a: c(1.0, 0.30, 0.22), acc_b: c(0.1, 0.85, 0.9),
            ground: c(0.05, 0.36, 0.40), kind: 1., exposure: 0.82, lamps: 0.15 },
        Env::Ice => Look { sky: 2, sun: dir(200., 20.), sun_col: c(2.5, 2.7, 3.4), sky_gain: 1.5, fog: 0.00015, acc_a: c(0.2, 1.0, 0.68), acc_b: c(1.0, 0.36, 0.55),
            ground: c(0.55, 0.65, 0.78), kind: 2., exposure: 1.15, lamps: 1.0 },
        Env::Rust => Look { sky: 3, sun: dir(140., 38.), sun_col: c(5.0, 4.0, 2.9), sky_gain: 1.05, fog: 0.00015, acc_a: c(0.12, 0.85, 0.8), acc_b: c(1.0, 0.5, 0.1),
            ground: c(0.62, 0.30, 0.14), kind: 3., exposure: 0.82, lamps: 0.2 },
        Env::Night => Look { sky: 4, sun: dir(250., 40.), sun_col: c(0.55, 0.72, 1.05), sky_gain: 1.5, fog: 0.00013, acc_a: c(1.0, 0.55, 0.12), acc_b: c(0.2, 0.62, 1.0),
            ground: c(0.03, 0.045, 0.06), kind: 4., exposure: 1.35, lamps: 2.4 },
        Env::Storm => Look { sky: 5, sun: dir(20., 30.), sun_col: c(1.5, 1.9, 1.9), sky_gain: 1.05, fog: 0.00017, acc_a: c(1.0, 0.82, 0.25), acc_b: c(0.3, 0.95, 0.9),
            ground: c(0.10, 0.16, 0.17), kind: 5., exposure: 1.2, lamps: 1.6 },
        Env::Azure => Look { sky: 6, sun: dir(75., 46.), sun_col: c(4.9, 4.5, 3.9), sky_gain: 1.05, fog: 0.00009, acc_a: c(1.0, 0.62, 0.05), acc_b: c(0.75, 0.95, 1.0),
            ground: c(0.012, 0.13, 0.36), kind: 6., exposure: 0.84, lamps: 0.15 },
    }
}

fn hash(x: i32, y: i32) -> f32 {
    let mut h = (x.wrapping_mul(374_761_393)).wrapping_add(y.wrapping_mul(668_265_263)) as u32;
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    ((h ^ (h >> 16)) & 0xffffff) as f32 / 16_777_215.0
}
fn noise(p: Vec2) -> f32 {
    let i = p.floor();
    let f = p - i;
    let f = f * f * (Vec2::splat(3.0) - 2.0 * f);
    let (x, y) = (i.x as i32, i.y as i32);
    let a = hash(x, y) + (hash(x + 1, y) - hash(x, y)) * f.x;
    let b = hash(x, y + 1) + (hash(x + 1, y + 1) - hash(x, y + 1)) * f.x;
    a + (b - a) * f.y
}
fn fbm(mut p: Vec2, oct: usize) -> f32 {
    let (mut a, mut s) = (0.5, 0.0);
    for _ in 0..oct {
        s += a * noise(p);
        p = Vec2::new(p.x * 1.62 - p.y * 1.18, p.x * 1.18 + p.y * 1.62) + Vec2::splat(17.3);
        a *= 0.5;
    }
    s
}
fn ridge(p: Vec2, oct: usize) -> f32 {
    let v = 1.0 - (fbm(p, oct) * 2.0 - 0.94).abs() * 2.0;
    v.clamp(0.0, 1.0)
}

struct Near<'a> {
    tr: &'a Track,
}
impl Near<'_> {
    /// Waagerechter Abstand zur Bahn und niedrigste Bahnhöhe in der Nähe.
    fn query(&self, p: Vec2) -> (f32, f32) {
        let (mut best, mut low) = (f32::MAX, f32::MAX);
        for s in self.tr.samples.iter().step_by(6) {
            let d = Vec2::new(s.pos.x, s.pos.z).distance(p);
            if d < best {
                best = d;
            }
            if d < 140.0 {
                low = low.min(s.pos.y);
            }
        }
        (best, low)
    }
}

pub fn ground_height(e: Env, p: Vec2, d: f32, low: f32) -> f32 {
    let far = smooth(120.0, 900.0, d);
    let h = match e {
        Env::Amber => fbm(p / 520.0, 5) * 170.0 - 130.0,
        Env::Storm => fbm(p / 430.0, 5) * 230.0 - 170.0,
        Env::Coral => (fbm(p / 900.0, 5) - 0.52) * 240.0 - 6.0 + far * (fbm(p / 1500.0, 3) - 0.5) * 420.0,
        Env::Ice => 10.0 + fbm(p / 420.0, 5) * 60.0 + far * ridge(p / 1700.0, 6).powf(2.2) * 900.0,
        Env::Rust => {
            let m = fbm(p / 900.0, 5);
            let mesa = smooth(0.52, 0.56, m) * 170.0 + smooth(0.60, 0.63, m) * 130.0 + smooth(0.67, 0.69, m) * 110.0;
            fbm(p / 260.0, 4) * 32.0 + mesa * (0.25 + 0.75 * far)
        }
        // einzelne Inseln im offenen Meer
        Env::Azure => (fbm(p / 760.0, 5) - 0.60) * 330.0 - 14.0 + smooth(900.0, 2600.0, d) * (ridge(p / 1500.0, 5) - 0.72).max(0.0) * 900.0,
        Env::Night => -8.0 + smooth(0.45, 0.5, fbm(p / 700.0, 4)) * 14.0 + smooth(2400.0, 5200.0, d) * ridge(p / 1900.0, 5) * 420.0,
    };
    let cap = if low < f32::MAX { low - 26.0 } else { f32::MAX };
    let w = smooth(140.0, 60.0, d);
    if h > cap { h + (cap - h) * w.max(smooth(200.0, 120.0, d)) } else { h }
}

/// Startampel: fünf Lampen nebeneinander, Blick zum Feld.
pub struct LampBoard {
    pub at: Vec3,
    pub right: Vec3,
    pub up: Vec3,
    pub size: f32,
}

/// Zuerst die große Tafel am Starttor, danach paarweise links und rechts Wiederholer am Startfeld.
pub fn start_lamps(tr: &Track) -> Vec<LampBoard> {
    let n = tr.samples.len();
    let s = &tr.samples[1];
    let mut v = vec![LampBoard { at: s.pos + s.u * 13.2 - s.t * 1.2, right: s.r, up: s.u, size: 0.95 }];
    for back in [58.0f32, 130.0, 202.0, 262.0] {
        let s = &tr.samples[n - 1 - (back / tr.step) as usize];
        for side in [-1.0f32, 1.0] {
            v.push(LampBoard { at: s.pos + s.r * side * (s.half + 4.6) + s.u * 7.4, right: s.r, up: s.u, size: 0.52 });
        }
    }
    v
}

/// Füße des Starttors und die Richtung nach oben.
pub fn gate_feet(tr: &Track) -> ([Vec3; 2], Vec3) {
    let s = &tr.samples[1];
    ([-1.0f32, 1.0].map(|d| s.pos + s.r * d * (s.half + 3.0)), s.u)
}

pub struct World {
    pub solid: Mesh,
    pub look: Look,
}

fn ribbon(m: &mut Mesh, tr: &Track) {
    let n = tr.samples.len();
    const COLS: usize = 36;
    let width = COLS as u32 + 1;
    for (mat, lower) in [(M_DECK, 0.0f32), (M_TUBE, 1.3)] {
        let base = m.v.len() as u32;
        for i in 0..=n {
            let s = &tr.samples[i % n];
            let close = s.k * s.half / PI;
            for j in 0..=COLS {
                let x = (j as f32 / COLS as f32 * 2.0 - 1.0) * s.half;
                let (o, nn, _) = cross(s.k, x);
                let nw = s.r * nn.0 + s.u * nn.1;
                let p = s.pos + s.r * o.0 + s.u * o.1 - nw * lower;
                let nrm = if lower > 0.0 { -nw } else { nw };
                m.vert(p, nrm, Vec2::new(x, i as f32 * tr.step), Vec3::new(s.half, close, if s.rail { 1.0 } else { 0.0 }), mat);
            }
        }
        for i in 0..n as u32 {
            if tr.samples[i as usize].gap {
                continue;
            }
            for j in 0..COLS as u32 {
                let a = base + i * width + j;
                m.i.extend([a, a + 1, a + width + 1, a, a + width + 1, a + width]);
            }
        }
    }
    // Banden und Seitenkanten
    for i in 0..n {
        let (a, b) = (&tr.samples[i], &tr.samples[(i + 1) % n]);
        if a.gap || a.k.abs() * a.half > PI * 0.9 {
            continue;
        }
        for side in [-1.0f32, 1.0] {
            let at = |s: &crate::track::Sample, x: f32, h: f32| {
                let (o, nn, _) = cross(s.k, x * side);
                s.pos + s.r * o.0 + s.u * o.1 + (s.r * nn.0 + s.u * nn.1) * h
            };
            let (h0, h1) = (a.half, b.half);
            let flip = |m: &mut Mesh, p: [Vec3; 4], c: Vec3, mat: f32| {
                if side > 0.0 { m.quad(p[0], p[1], p[2], p[3], c, mat) } else { m.quad(p[3], p[2], p[1], p[0], c, mat) }
            };
            let body = Vec3::new(0.16, 0.19, 0.2);
            if a.rail {
                let c = Vec3::splat(-1.0);
                flip(m, [at(a, h0 - 0.35, 0.0), at(b, h1 - 0.35, 0.0), at(b, h1 - 0.1, 1.05), at(a, h0 - 0.1, 1.05)], body, M_METAL);
                flip(m, [at(a, h0 - 0.1, 1.05), at(b, h1 - 0.1, 1.05), at(b, h1 + 0.1, 1.3), at(a, h0 + 0.1, 1.3)], c, M_GLOW);
                flip(m, [at(a, h0 + 0.1, 1.3), at(b, h1 + 0.1, 1.3), at(b, h1 + 0.5, 1.25), at(a, h0 + 0.5, 1.25)], body, M_METAL);
                flip(m, [at(a, h0 + 0.5, 1.25), at(b, h1 + 0.5, 1.25), at(b, h1 + 0.2, -1.3), at(a, h0 + 0.2, -1.3)], body, M_METAL);
            } else {
                flip(m, [at(a, h0, 0.0), at(b, h1, 0.0), at(b, h1, -1.3), at(a, h0, -1.3)], Vec3::new(2.4, 0.25, 0.1), M_GLOW);
            }
        }
    }
    // Stirnseiten an Lücken
    for i in 0..n {
        let (a, b) = (&tr.samples[i], &tr.samples[(i + 1) % n]);
        if a.gap != b.gap {
            let s = if b.gap { b } else { a };
            let s = if a.gap { b } else { s };
            let (l, r) = (s.pos - s.r * s.half, s.pos + s.r * s.half);
            let d = -s.u * 1.3;
            m.quad(l + d, r + d, r, l, Vec3::new(2.6, 0.3, 0.1), M_GLOW);
            m.quad(r + d, l + d, l, r, Vec3::new(2.6, 0.3, 0.1), M_GLOW);
        }
    }
}

fn pads(m: &mut Mesh, tr: &Track) {
    for p in &tr.pads {
        let kind = match p.kind {
            PadKind::Boost => 0.0,
            PadKind::Charge => 1.0,
            PadKind::Rough => 2.0,
            PadKind::Slick => 3.0,
            PadKind::Jump => 4.0,
        };
        let rise = if p.kind == PadKind::Jump { 1.7 } else { 0.0 };
        let steps = (p.len / 3.0).ceil() as usize;
        let at = |q: f32, e: f32| {
            let a = tr.at(p.s + q * p.len);
            let x = p.x + e * p.half;
            let (o, nn, _) = cross(a.k, x);
            let nw = a.r * nn.0 + a.u * nn.1;
            (a.pos + a.r * o.0 + a.u * o.1 + nw * (0.045 + rise * q * q), nw)
        };
        let base = m.v.len() as u32;
        for i in 0..=steps {
            let q = i as f32 / steps as f32;
            for j in 0..=6 {
                let e = j as f32 / 3.0 - 1.0;
                let (pos, nn) = at(q, e);
                m.vert(pos, nn, Vec2::new(e, q * p.len), Vec3::new(kind, p.half, p.len), M_PAD);
            }
        }
        for i in 0..steps as u32 {
            for j in 0..6u32 {
                let a = base + i * 7 + j;
                m.i.extend([a, a + 1, a + 8, a, a + 8, a + 7]);
            }
        }
    }
}

fn rock(m: &mut Mesh, c: Vec3, r: Vec3, rng: &mut Rng, col: Vec3, taper: f32) {
    let (su, sv) = (22usize, 15usize);
    let (ox, oy) = (rng.range(0., 900.), rng.range(0., 900.));
    let spin = Quat::from_rotation_y(rng.range(0., TAU));
    let pt = |i: usize, j: usize| {
        let (a, b) = ((i % su) as f32 / su as f32 * TAU, j as f32 / sv as f32 * PI);
        let d = Vec3::new(a.cos() * b.sin(), b.cos(), a.sin() * b.sin());
        let k = 0.68 + 0.65 * fbm(Vec2::new(d.x * 1.7 + d.y * 0.6 + ox, d.z * 1.7 - d.y * 0.9 + oy), 4);
        // unten spitz zulaufend (schwebende Insel) oder oben (Nadel)
        let q = if taper > 0.0 { 1.0 - taper * smooth(0.2, -1.0, d.y) } else { 1.0 + taper * smooth(-0.6, 1.0, d.y) };
        c + spin * (Vec3::new(d.x * q, if taper > 0.0 { d.y.min(0.25) } else { d.y }, d.z * q) * k * r)
    };
    let base = m.v.len() as u32;
    for j in 0..=sv {
        for i in 0..=su {
            let p = pt(i, j);
            let du = pt(i + 1, j) - pt(i + su - 1, j);
            let dv = pt(i, (j + 1).min(sv)) - pt(i, j.saturating_sub(1));
            let mut n = du.cross(dv).normalize_or(if j == 0 { Vec3::Y } else { -Vec3::Y });
            if n.dot(p - c) < 0.0 {
                n = -n;
            }
            m.vert(p, n, Vec2::ZERO, col, M_ROCK);
        }
    }
    let w = su as u32 + 1;
    for j in 0..sv as u32 {
        for i in 0..su as u32 {
            let a = base + j * w + i;
            m.i.extend([a, a + 1, a + w + 1, a, a + w + 1, a + w]);
        }
    }
}

fn tower(m: &mut Mesh, b: Vec3, w: f32, h: f32, rng: &mut Rng, col: Vec3) {
    let yaw = Quat::from_rotation_y(rng.range(0., TAU));
    let (x, z) = (yaw * Vec3::X, yaw * Vec3::Z);
    let style = rng.next();
    let slab = |m: &mut Mesh, cx: f32, cz: f32, wx: f32, wz: f32, y0: f32, y1: f32, mat: f32, c: Vec3| {
        let ctr = b + x * cx + z * cz + Vec3::Y * ((y0 + y1) * 0.5);
        m.oriented_box(ctr, x * wx, Vec3::Y * ((y1 - y0) * 0.5), z * wz, c, mat);
    };
    let deep = -60.0;
    if style < 0.35 {
        let mut y = deep;
        let mut ww = w;
        for q in [0.5f32, 0.78, 1.0] {
            slab(m, 0., 0., ww, ww * 0.8, y, h * q, M_FACADE, col);
            slab(m, 0., 0., ww * 1.04, ww * 0.84, h * q - 1.6, h * q, M_GLOW, Vec3::new(-0.8, -0.8, -0.8));
            y = h * q;
            ww *= 0.68;
        }
        slab(m, 0., 0., 0.8, 0.8, h, h * 1.22, M_METAL, Vec3::splat(0.4));
    } else if style < 0.68 {
        let d = w * 0.62;
        slab(m, -d, 0., w * 0.48, w * 0.7, deep, h, M_FACADE, col);
        slab(m, d, 0., w * 0.48, w * 0.7, deep, h * 0.82, M_FACADE, col * 0.86);
        slab(m, 0., 0., w * 0.3, w * 0.45, h * 0.5, h * 0.56, M_FACADE, col);
        slab(m, -d, 0., w * 0.5, w * 0.72, h, h + 1.8, M_GLOW, Vec3::new(-0.8, -0.8, -0.8));
    } else {
        slab(m, 0., 0., w * 0.72, w * 0.72, deep, h, M_FACADE, col);
        for (cx, cz) in [(0.72, 0.72), (-0.72, 0.72), (0.72, -0.72), (-0.72, -0.72)] {
            slab(m, cx * w, cz * w, w * 0.07, w * 0.07, deep, h * 1.06, M_METAL, col * 0.9);
        }
        slab(m, 0., 0., w * 0.9, w * 0.9, h * 0.985, h, M_METAL, col);
        slab(m, 0., 0., w * 0.5, w * 0.5, h, h * 1.04, M_GLOW, Vec3::new(-0.5, -0.5, -0.5));
    }
}

fn crane(m: &mut Mesh, b: Vec3, h: f32, rng: &mut Rng) {
    let q = Quat::from_rotation_y(rng.range(0., TAU));
    let (x, z) = (q * Vec3::X, q * Vec3::Z);
    let col = if rng.next() < 0.5 { Vec3::new(0.55, 0.16, 0.05) } else { Vec3::new(0.09, 0.26, 0.32) };
    let bar = |m: &mut Mesh, a: Vec3, e: Vec3, t: f32, c: Vec3, mat: f32| {
        let d = e - a;
        let l = d.length();
        let d = d / l;
        let s = if d.y.abs() > 0.9 { x } else { d.cross(Vec3::Y).normalize() };
        m.oriented_box((a + e) * 0.5, s * t, d * l * 0.5, s.cross(d) * t, c, mat);
    };
    for (sx, sz) in [(1., 1.), (-1., 1.), (1., -1.), (-1., -1.)] {
        bar(m, b + x * sx * 15. + z * sz * 11. - Vec3::Y * 40., b + x * sx * 9. + z * sz * 8. + Vec3::Y * h, 1.3, col, M_PAINT);
    }
    for k in 1..5 {
        let y = Vec3::Y * h * k as f32 / 5.0;
        bar(m, b + x * 13. + z * 10. + y, b - x * 13. + z * 10. + y, 0.7, col, M_PAINT);
        bar(m, b + x * 13. - z * 10. + y, b - x * 13. - z * 10. + y, 0.7, col, M_PAINT);
    }
    let top = b + Vec3::Y * h;
    bar(m, top - x * 45., top + x * 105., 2.6, col, M_PAINT);
    bar(m, top - x * 45. + Vec3::Y * 3.0, top + x * 105. + Vec3::Y * 3.0, 0.35, Vec3::new(5.0, 2.6, 0.7), M_GLOW);
    bar(m, top, top + Vec3::Y * 34., 1.8, col, M_PAINT);
    bar(m, top + Vec3::Y * 34., top + x * 90., 0.5, col, M_PAINT);
    bar(m, top + Vec3::Y * 34., top - x * 40., 0.5, col, M_PAINT);
    m.boxed(top + Vec3::Y * 36., Vec3::splat(1.3), Vec3::new(7.0, 0.5, 0.2), M_GLOW);
}

/// Segelturm: schlanker Mast mit zwei gewölbten Flächen.
fn sail(m: &mut Mesh, b: Vec3, h: f32, rng: &mut Rng) {
    let q = Quat::from_rotation_y(rng.range(0., TAU));
    let (x, z) = (q * Vec3::X, q * Vec3::Z);
    let white = Vec3::new(0.93, 0.94, 0.95);
    m.oriented_box(b + Vec3::Y * h * 0.5, x * h * 0.012, Vec3::Y * h * 0.56, z * h * 0.012, white * 0.8, M_PAINT);
    m.oriented_box(b, x * h * 0.13, Vec3::Y * 4.0, z * h * 0.13, Vec3::new(0.16, 0.24, 0.34), M_METAL);
    let trim = [Vec3::new(0.95, 0.42, 0.08), Vec3::new(0.05, 0.42, 0.72), Vec3::new(0.9, 0.78, 0.2)][(rng.next() * 2.99) as usize];
    for (side, top, wide) in [(1.0f32, 0.98f32, 0.36f32), (-1.0, 0.72, 0.26)] {
        const S: usize = 10;
        let pt = |i: usize| {
            let t = i as f32 / S as f32;
            let y = h * (0.10 + (top - 0.10) * t);
            let w = h * wide * (1.0 - t).powf(0.75);
            let belly = h * 0.10 * (t * PI).sin();
            (b + Vec3::Y * y + z * belly * 0.2, b + Vec3::Y * y + x * side * (w + h * 0.015) + z * belly)
        };
        for i in 0..S {
            let ((a, c), (d, e)) = (pt(i), pt(i + 1));
            let col = if i == 2 || i == 3 { trim } else { white };
            m.quad(a, c, e, d, col, M_PAINT);
            m.quad(c, a, d, e, col, M_PAINT);
        }
    }
}

/// Tunnelröhren, Mittelinseln und Schanzen.
fn structures(m: &mut Mesh, tr: &Track) {
    let n = tr.samples.len();
    let body = Vec3::new(0.24, 0.27, 0.30);
    const ARC: usize = 14;
    for i in 0..n {
        let (a, b) = (&tr.samples[i], &tr.samples[(i + 1) % n]);
        if a.tunnel && b.tunnel {
            let pt = |s: &crate::track::Sample, j: usize, g: f32| {
                let w = j as f32 / ARC as f32 * PI;
                let r = s.half + 2.2 + g;
                s.pos + s.r * (-w.cos() * r) + s.u * (w.sin() * (12.5 + g) - 0.6)
            };
            // Lichtband alle 24 m, sonst Schale; an den Enden dicker Rahmen
            let edge = !tr.samples[(i + n - 1) % n].tunnel || !tr.samples[(i + 2) % n].tunnel;
            let lamp = i % 6 == 0;
            for j in 0..ARC {
                let (p, q, r, s) = (pt(a, j, 0.0), pt(a, j + 1, 0.0), pt(b, j + 1, 0.0), pt(b, j, 0.0));
                let (c, mat) = if edge || lamp && j % 7 != 3 { (Vec3::splat(-0.9), M_GLOW) } else { (body, M_METAL) };
                m.quad(p, q, r, s, c, mat);
                let (p, q, r, s) = (pt(a, j, 1.2), pt(a, j + 1, 1.2), pt(b, j + 1, 1.2), pt(b, j, 1.2));
                m.quad(s, r, q, p, body * 1.3, M_METAL);
            }
        }
        if a.isle > 0.05 || b.isle > 0.05 {
            // Insel: schräge Flanken, helle Kanten, Mittelbalken
            let at = |s: &crate::track::Sample, x: f32, h: f32| s.pos + s.r * x + s.u * h;
            for side in [-1.0f32, 1.0] {
                let mut q = |x0: f32, h0: f32, x1: f32, h1: f32, c: Vec3, mat: f32| {
                    let v = [at(a, a.isle * x0 * side, h0), at(b, b.isle * x0 * side, h0), at(b, b.isle * x1 * side, h1), at(a, a.isle * x1 * side, h1)];
                    if side > 0.0 { m.quad(v[3], v[2], v[1], v[0], c, mat) } else { m.quad(v[0], v[1], v[2], v[3], c, mat) }
                };
                q(1.0, 0.0, 0.97, 1.2, body, M_METAL);
                q(0.97, 1.2, 0.90, 1.45, Vec3::splat(-1.2), M_GLOW);
                q(0.90, 1.45, 0.55, 3.0, body * 1.5, M_METAL);
                q(0.55, 3.0, 0.0, 3.3, body, M_METAL);
            }
        }
    }
    // Pfeilschild vor jeder Insel
    for i in 0..n {
        if tr.samples[i].isle <= 0.05 && tr.samples[(i + 1) % n].isle > 0.05 {
            let s = &tr.samples[(i + 10) % n];
            for side in [-1.0f32, 1.0] {
                let p = s.pos + s.u * 5.2 + s.r * side * 2.4;
                let (hx, hy) = (s.r * 2.2, s.u * 1.3);
                m.quad(p - hx - hy, p + hx - hy, p + hx + hy, p - hx + hy, Vec3::new(side * 0.8, 0., 0.), M_SIGN);
            }
            m.oriented_box(s.pos + s.u * 5.2 + s.t * 0.4, s.r * 4.9, s.u * 1.6, s.t * 0.25, body, M_METAL);
            m.oriented_box(s.pos + s.u * 2.2 + s.t * 0.4, s.r * 0.4, s.u * 2.2, s.t * 0.25, body, M_METAL);
        }
    }
}

fn furniture(m: &mut Mesh, tr: &Track, near: &Near, env: Env) {
    let n = tr.samples.len();
    let flat = |i: usize| {
        let s = &tr.samples[i % n];
        s.k == 0.0 && !s.gap && !s.tunnel && s.isle == 0.0 && s.u.y > 0.75
    };
    let every = |m: f32| (m / tr.step) as usize;
    // Tore
    let body = Vec3::new(0.30, 0.33, 0.35);
    let gate = |m: &mut Mesh, i: usize, big: f32| scenery::gate(m, &tr.samples[i % n], big);
    let mut i = every(300.0);
    while i + 60 < n {
        if (0..8).all(|d| flat(i + d)) && tr.samples[i].rail {
            gate(m, i, 1.0);
            i += every(520.0);
        } else {
            i += 12;
        }
    }
    let top = gate(m, 1, 1.5);
    scenery::lamp_boards(m, tr);
    let s = &tr.samples[1];
    // Startanzeige: Schachband
    for c in 0..16 {
        for r in 0..2 {
            let x = (c as f32 / 16.0 - 0.5) * s.half * 1.9 + s.half * 0.06;
            let on = (c + r) % 2 == 0;
            let p = top + s.r * x + s.u * (2.4 + r as f32 * 1.7) - s.t * 1.0;
            m.oriented_box(p, s.r * s.half * 0.058, s.u * 0.82, s.t * 0.2, if on { Vec3::splat(1.5) } else { Vec3::splat(0.02) }, if on { M_GLOW } else { M_METAL });
        }
    }
    // Kurvenpfeile
    let mut i = 0;
    while i < n {
        let s = &tr.samples[i];
        let k = s.kv.dot(s.t.cross(Vec3::Y).normalize_or_zero());
        if k.abs() > 1.0 / 430.0 && !s.tunnel && s.u.y > 0.6 && s.k == 0.0 && !s.gap {
            let side = -k.signum();
            let p = s.pos + s.r * side * (s.half + 2.2) + s.u * 3.6;
            let face = (-s.t - s.r * side * 0.55).normalize();
            let x = s.u.cross(face).normalize();
            let (hx, hy) = (x * 3.6, s.u * 1.45);
            let c = Vec3::new(-side, 0., 0.);
            let q = [p - hx - hy, p + hx - hy, p + hx + hy, p - hx + hy];
            m.quad(q[0], q[1], q[2], q[3], c, M_SIGN);
            let o = -face * 0.25;
            m.quad(q[1] + o, q[0] + o, q[3] + o, q[2] + o, body, M_METAL);
            m.oriented_box(p - s.u * 3.0, s.r * 0.18, s.u * 1.7, s.t * 0.18, body, M_METAL);
            i += every(30.0);
        } else {
            i += 3;
        }
    }
    // Stützen bis zum Boden
    for i in (every(80.0)..n).step_by(every(170.0)) {
        if !flat(i) {
            continue;
        }
        let s = &tr.samples[i];
        let blocked = tr.samples.iter().step_by(3).any(|o| o.pos.y < s.pos.y - 12.0 && Vec2::new(o.pos.x - s.pos.x, o.pos.z - s.pos.z).length() < 40.0);
        if blocked {
            continue;
        }
        let p2 = Vec2::new(s.pos.x, s.pos.z);
        let (d, low) = near.query(p2);
        let g = ground_height(env, p2, d, low) - 25.0;
        let f = Vec3::new(s.t.x, 0.0, s.t.z).normalize();
        let r = f.cross(Vec3::Y);
        m.oriented_box(s.pos - s.u * 2.4, s.r * s.half * 0.8, s.u * 1.0, s.t * 1.6, body, M_METAL);
        for side in [-0.5f32, 0.5] {
            // mit der Neigung der Fahrbahn, sonst ragt der Pfeiler auf der tiefen Seite heraus
            let c = s.pos + s.r * side * s.half - s.u * 2.4 - Vec3::Y * 1.6;
            m.oriented_box(Vec3::new(c.x, (c.y + g) * 0.5, c.z), r * 1.1, Vec3::Y * (c.y - g) * 0.5, f * 1.5, body * 1.2, M_METAL);
        }
    }
    // Zuschauerränge am Start
    for (k, side) in [(6usize, -1.0f32), (6, 1.0), (32, -1.0), (32, 1.0), (n - 26, 1.0), (n - 26, -1.0)] {
        let s = &tr.samples[k % n];
        let o = s.pos + s.r * side * (s.half + 16.0);
        for step in 0..7 {
            let q = step as f32;
            let c = o + s.r * side * q * 2.6 + s.u * (q * 1.7 - 2.0);
            m.oriented_box(c, s.r * 1.3, s.u * 0.9, s.t * 42.0, body * 0.8, M_METAL);
            for e in 0..46 {
                let h = hash(e * 31 + step, k as i32 + (side as i32) * 7);
                if h < 0.72 {
                    let col = Vec3::new(0.25 + 0.7 * hash(e, step), 0.25 + 0.5 * hash(e + 9, step), 0.2 + 0.6 * hash(e, step + 40));
                    let p = c + s.t * ((e as f32 - 23.0) * 1.8) + s.u * 1.45;
                    m.oriented_box(p, s.r * 0.35, s.u * 0.6, s.t * 0.4, col, M_PAINT);
                }
            }
        }
        m.oriented_box(o + s.r * side * 13.0 + s.u * 15.0, s.r * 12.0, s.u * 0.4, s.t * 43.0, body, M_METAL);
        m.oriented_box(o + s.r * side * 1.0 + s.u * 14.4, s.r * 0.3, s.u * 0.12, s.t * 42.0, Vec3::splat(-1.4), M_GLOW);
        m.oriented_box(o + s.r * side * 21.0 + s.u * 4.0, s.r * 0.6, s.u * 11.0, s.t * 42.0, body * 0.7, M_METAL);
    }
}

pub fn build(tr: &Track) -> World {
    let env = tr.env;
    let mut m = Mesh::default();
    ribbon(&mut m, tr);
    pads(&mut m, tr);
    let near = Near { tr };
    structures(&mut m, tr);
    furniture(&mut m, tr, &near, env);
    scenery::trackside(&mut m, tr);

    let ctr = tr.samples.iter().fold(Vec3::ZERO, |a, s| a + s.pos) / tr.samples.len() as f32;
    let ctr = Vec2::new(ctr.x, ctr.z);
    let mut rng = Rng(tr.seed.wrapping_mul(97) | 1);
    for _ in 0..6 {
        rng.next();
    }

    // Boden
    const N: usize = 270;
    let g = |i: usize| {
        let u = i as f32 / N as f32 * 2.0 - 1.0;
        u * 2700.0 + u.powi(5) * 7000.0
    };
    let mut hs = Vec::with_capacity((N + 1) * (N + 1));
    for j in 0..=N {
        for i in 0..=N {
            let p = ctr + Vec2::new(g(i), g(j));
            let (d, low) = near.query(p);
            hs.push(Vec3::new(p.x, ground_height(env, p, d, low), p.y));
        }
    }
    let w = N + 1;
    let base = m.v.len() as u32;
    let mat = if matches!(env, Env::Amber | Env::Storm) { M_CLOUD } else { M_GROUND };
    for j in 0..w {
        for i in 0..w {
            let at = |a: usize, b: usize| hs[b.min(N) * w + a.min(N)];
            let nx = at(i + 1, j) - at(i.saturating_sub(1), j);
            let nz = at(i, j + 1) - at(i, j.saturating_sub(1));
            m.vert(at(i, j), nz.cross(nx).normalize(), Vec2::ZERO, look(env).ground, mat);
        }
    }
    for j in 0..N as u32 {
        for i in 0..N as u32 {
            let a = base + j * w as u32 + i;
            m.i.extend([a, a + w as u32, a + w as u32 + 1, a, a + w as u32 + 1, a + 1]);
        }
    }
    if matches!(env, Env::Coral | Env::Night | Env::Azure) {
        let e = 9800.0;
        let c = Vec3::new(ctr.x, 0.0, ctr.y);
        m.quad(c + Vec3::new(-e, 0., e), c + Vec3::new(e, 0., e), c + Vec3::new(e, 0., -e), c + Vec3::new(-e, 0., -e), look(env).ground, M_WATER);
    }

    // Bauten und Felsen
    let count = match env {
        Env::Amber => 210,
        Env::Coral => 430,
        Env::Ice => 260,
        Env::Rust => 170,
        Env::Night => 470,
        Env::Storm => 230,
        Env::Azure => 250,
    };
    let n = tr.samples.len();
    // Belegte Plätze: das Wahrzeichen zuerst, davor und darin steht nichts anderes
    let vista = scenery::vista(tr, &near);
    let mut taken: Vec<(Vec2, f32)> = vista.iter().flat_map(|&(p, f)| [(p, scenery::REACH + 14.0), (p + f * 120.0, 60.0)]).collect();
    let marks = taken.len();
    for k in 0..count {
        // zwei Drittel nah an der Strecke, damit das Tempo spürbar wird
        let p = if k % 3 != 0 {
            let s = &tr.samples[(rng.next() * n as f32) as usize % n];
            let side = if rng.next() < 0.5 { -1.0 } else { 1.0 };
            let o = Vec3::new(s.r.x, 0.0, s.r.z).normalize_or_zero() * side * rng.range(62.0, 420.0);
            Vec2::new(s.pos.x + o.x, s.pos.z + o.z)
        } else {
            let a = rng.range(0.0, TAU);
            ctr + Vec2::new(a.sin(), a.cos()) * rng.range(500.0, 3600.0)
        };
        if taken[..marks].iter().any(|&(q, r)| q.distance(p) < r + 24.0) {
            continue;
        }
        let (d, low) = near.query(p);
        let gy = ground_height(env, p, d, low);
        taken.push((p, 22.0));
        let at = |y: f32| Vec3::new(p.x, y, p.y);
        match env {
            Env::Amber => {
                let r = rng.range(12.0, 60.0) * if d > 500.0 { 2.6 } else { 1.0 };
                if d < r * 1.35 + 34.0 {
                    continue;
                }
                let y = rng.range(20.0, 330.0);
                let col = Vec3::new(0.62, 0.46, 0.34) * rng.range(0.7, 1.15);
                rock(&mut m, at(y), Vec3::new(r, r * rng.range(1.0, 1.7), r), &mut rng, col, 0.8);
                if r > 40.0 {
                    for _ in 0..3 {
                        let o = Vec3::new(rng.range(-0.4, 0.4), 0.0, rng.range(-0.4, 0.4)) * r;
                        let h = rng.range(0.4, 1.3) * r;
                        m.oriented_box(at(y) + o + Vec3::Y * h * 0.5, Vec3::X * r * 0.07, Vec3::Y * h * 0.5, Vec3::Z * r * 0.07, Vec3::new(0.7, 0.58, 0.44), M_FACADE);
                    }
                }
            }
            Env::Coral | Env::Night => {
                let night = env == Env::Night;
                let w = rng.range(11.0, 27.0) * if d > 700.0 { 1.7 } else { 1.0 };
                if d < w * 1.9 + 30.0 {
                    continue;
                }
                if night && k % 9 == 0 {
                    if d > 150.0 {
                        crane(&mut m, at(0.0), rng.range(110.0, 210.0), &mut rng);
                    }
                    continue;
                }
                let h = rng.range(70.0, 250.0) * if d > 300.0 { 1.5 } else { 1.0 };
                let pal = if night {
                    [Vec3::new(0.10, 0.13, 0.16), Vec3::new(0.16, 0.12, 0.10), Vec3::new(0.08, 0.14, 0.15), Vec3::new(0.14, 0.15, 0.18)]
                } else {
                    [Vec3::new(0.88, 0.42, 0.32), Vec3::new(0.93, 0.86, 0.76), Vec3::new(0.30, 0.62, 0.62), Vec3::new(0.94, 0.66, 0.46)]
                };
                let c = pal[(rng.next() * 3.99) as usize];
                if k % 5 < 2 {
                    tower(&mut m, at(0.0), w, h, &mut rng, c);
                } else {
                    scenery::highrise(&mut m, at(0.0), w, h, night, &mut rng, c);
                }
            }
            Env::Ice => {
                let r = rng.range(8.0, 24.0) * if d > 500.0 { 2.0 } else { 1.0 };
                if d < r * 1.5 + 32.0 {
                    continue;
                }
                let h = r * rng.range(4.0, 9.0);
                scenery::cluster(&mut m, at(gy - 3.0), r * 1.2, h * 0.8, 5, &mut rng, Vec3::new(0.42, 0.72, 0.92));
            }
            Env::Rust => {
                let r = rng.range(14.0, 48.0);
                if d < r * 1.4 + 34.0 {
                    continue;
                }
                let h = r * rng.range(1.2, 4.2);
                let col = Vec3::new(0.72, 0.36, 0.2) * rng.range(0.75, 1.1);
                if k % 4 == 0 {
                    rock(&mut m, at(gy), Vec3::new(r, h, r), &mut rng, col, -0.35);
                } else {
                    // höchstens so breit wie der freie Radius oben, der Fuß misst das 1,5-Fache
                    scenery::mesa(&mut m, at(gy), r * 0.75, h * 0.9, &mut rng, col);
                }
            }
            Env::Azure => {
                let r = rng.range(9.0, 26.0) * if d > 500.0 { 2.6 } else { 1.0 };
                if d < r * 1.5 + 34.0 {
                    continue;
                }
                match k % 5 {
                    // weiße Segeltürme
                    0 => sail(&mut m, at(-4.0), rng.range(70.0, 150.0) * if d > 500.0 { 1.5 } else { 1.0 }, &mut rng),
                    // Bojen mit Licht
                    1 | 2 if d < 260.0 => {
                        m.oriented_box(at(1.0), Vec3::X * 3.2, Vec3::Y * 1.6, Vec3::Z * 3.2, Vec3::new(0.85, 0.28, 0.06), M_PAINT);
                        m.oriented_box(at(6.0), Vec3::X * 0.7, Vec3::Y * 5.0, Vec3::Z * 0.7, Vec3::new(0.9, 0.9, 0.88), M_PAINT);
                        m.boxed(at(12.0), Vec3::splat(1.0), Vec3::new(5.0, 2.8, 0.5), M_GLOW);
                    }
                    _ => {
                        let h = r * rng.range(1.4, 4.0);
                        rock(&mut m, at(-6.0), Vec3::new(r, h, r), &mut rng, Vec3::new(0.80, 0.78, 0.72), -0.45);
                    }
                }
            }
            Env::Storm => {
                let r = rng.range(14.0, 38.0) * if d > 600.0 { 2.4 } else { 1.0 };
                if d < r * 1.4 + 34.0 {
                    continue;
                }
                let h = r * rng.range(5.0, 11.0);
                if k % 4 == 0 {
                    rock(&mut m, at(-120.0), Vec3::new(r, h, r), &mut rng, Vec3::new(0.2, 0.24, 0.26), -0.8);
                } else {
                    scenery::basalt(&mut m, at(-120.0), r, h, &mut rng);
                }
                if k % 4 == 0 {
                    let y = -120.0 + h * 0.9;
                    m.oriented_box(at(y + 24.0), Vec3::X * 0.6, Vec3::Y * 34.0, Vec3::Z * 0.6, Vec3::splat(0.4), M_METAL);
                    m.boxed(at(y + 60.0), Vec3::splat(1.8), Vec3::new(6.0, 4.4, 1.2), M_GLOW);
                }
            }
        }
    }
    // Kulisse mit eigenem Zufall, damit die Bauten oben stehen bleiben, wo sie sind
    let mut rng = Rng(tr.seed.wrapping_mul(131) | 1);
    if let Some((p, face)) = vista {
        scenery::landmark(&mut m, tr, &near, p, face, &mut rng);
    }
    for k in 0..220 {
        let s = &tr.samples[(rng.next() * n as f32) as usize % n];
        let r = rng.range(16.0, 40.0);
        let side = if k % 2 == 0 { -1.0 } else { 1.0 };
        let o = Vec3::new(s.r.x, 0.0, s.r.z).normalize_or_zero() * side * rng.range(r + 40.0, r + 260.0);
        let p = Vec2::new(s.pos.x + o.x, s.pos.z + o.z);
        let (d, low) = near.query(p);
        if d > r * 1.3 + 32.0 && taken.iter().all(|&(q, o)| q.distance(p) > r + o) {
            taken.push((p, r));
            scenery::prop(&mut m, env, p, ground_height(env, p, d, low), r, &mut rng);
        }
    }
    World { solid: m, look: look(env) }
}

/// Podest für die Gleiterauswahl.
pub fn showroom() -> World {
    let mut m = Mesh::default();
    let seg = 96;
    for (r0, r1, y0, y1, c, mat) in [
        (0.0, 5.2, 0.0, 0.0, Vec3::new(0.055, 0.09, 0.145), M_PAINT),
        (5.2, 5.35, 0.0, 0.0, Vec3::splat(-0.56), M_GLOW),
        (5.35, 6.4, 0.0, -0.5, Vec3::new(0.05, 0.08, 0.11), M_METAL),
        (
            6.4,
            60.0,
            -0.5,
            -0.5,
            Vec3::new(0.016, 0.029, 0.045),
            M_PAINT,
        ),
    ] {
        for j in 0..seg {
            let d = |k: usize| {
                let a = k as f32 / seg as f32 * TAU;
                Vec3::new(a.cos(), 0.0, a.sin())
            };
            let (a, b) = (d(j), d(j + 1));
            m.quad(b * r0 + Vec3::Y * y0, a * r0 + Vec3::Y * y0, a * r1 + Vec3::Y * y1, b * r1 + Vec3::Y * y1, c, mat);
            let v = m.v.len();
            if m.v[v - 1].n[1] < 0.0 {
                for x in &mut m.v[v - 4..] {
                    x.n = [0.0, 1.0, 0.0];
                }
            }
        }
    }
    hangar_details(&mut m);
    let mut l = look(Env::Night);
    l.sky_gain = 0.6;
    l.exposure = 1.0;
    l.ground = Vec3::new(0.23, 0.31, 0.42);
    l.acc_a = Vec3::new(0.1, 0.56, 0.95);
    l.sun = dir(135.0, 52.0);
    l.sun_col = Vec3::new(3.7, 3.8, 4.1);
    World { solid: m, look: l }
}

/// Markierungen und Beleuchtung ausschließlich am Präsentationstisch.
fn hangar_details(m: &mut Mesh) {
    let rim = Vec3::new(0.08, 0.23, 0.34);
    let steel = Vec3::new(0.024, 0.042, 0.065);
    for j in 0..96 {
        let (s, c) = (TAU * j as f32 / 96.0).sin_cos();
        let d = Vec3::new(s, 0.0, c);
        let side = d.cross(Vec3::Y);
        let long = j % 4 == 0;
        let edge = |r: f32, t: f32| d * r + side * t + Vec3::Y * 0.018;
        let inner = if long { 4.58 } else { 4.87 };
        m.quad(
            edge(inner, -0.035),
            edge(inner, 0.035),
            edge(5.08, 0.035),
            edge(5.08, -0.035),
            rim,
            M_GLOW,
        );
        if long {
            m.oriented_box(
                d * 5.85 - Vec3::Y * 0.22,
                side * 0.08,
                Vec3::Y * 0.06,
                d * 0.3 + Vec3::Y * 0.14,
                steel,
                M_METAL,
            );
        }
    }
    for i in -6..=6 {
        let x = i as f32 * 2.4;
        m.boxed(
            Vec3::new(x, 1.2, -10.0),
            Vec3::new(1.17, 1.8, 0.22),
            steel,
            M_METAL,
        );
        m.boxed(
            Vec3::new(x, 0.18, -9.7),
            Vec3::new(1.02, 0.035, 0.04),
            rim,
            M_GLOW,
        );
        if i % 2 != 0 {
            m.boxed(
                Vec3::new(x, 1.6, -9.5),
                Vec3::new(0.19, 2.2, 0.3),
                steel,
                M_PAINT,
            );
            m.boxed(
                Vec3::new(x, 1.6, -9.18),
                Vec3::new(0.04, 1.63, 0.04),
                rim,
                M_GLOW,
            );
        }
        m.boxed(
            Vec3::new(x, -0.495, -7.9),
            Vec3::new(1.04, 0.006, 0.04),
            rim,
            M_GLOW,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::track::{TRACKS, track};

    /// Kulisse bleibt aus dem Fahrkorridor: über der Bahn und bis 9,5 m darüber ist nichts im Weg.
    #[test]
    fn scenery_keeps_the_racing_line_free() {
        let mut all: Vec<Track> = (0..TRACKS.len()).map(track).collect();
        all.extend([812, 4711, 90210].map(Track::random));
        for tr in &all {
            let near = Near { tr };
            assert!(scenery::vista(tr, &near).is_some(), "{} ohne Wahrzeichen", tr.name);
            let mut own = Mesh::default();
            scenery::trackside(&mut own, tr);
            scenery::lamp_boards(&mut own, tr);
            let whole = build(tr).solid;
            assert!(whole.v.iter().all(|v| v.p.iter().chain(&v.n).chain(&v.c).all(|x| x.is_finite())), "{}", tr.name);
            assert!(whole.i.len() / 3 < 950_000, "{} hat {} Dreiecke", tr.name, whole.i.len() / 3);
            let solid = whole.v.iter().filter(|v| [M_PAINT, M_ROCK, M_FACADE].contains(&v.m));
            let mut cells = std::collections::HashMap::<(i32, i32), Vec<usize>>::new();
            let cell = |p: Vec3| ((p.x / 40.0).floor() as i32, (p.z / 40.0).floor() as i32);
            for (i, s) in tr.samples.iter().enumerate() {
                cells.entry(cell(s.pos)).or_default().push(i);
            }
            for v in solid.chain(&own.v) {
                let p = Vec3::from(v.p);
                let (cx, cz) = cell(p);
                for i in (-1..=1).flat_map(|a| (-1..=1).map(move |b| (cx + a, cz + b))).filter_map(|k| cells.get(&k)).flatten() {
                    let s = &tr.samples[*i];
                    let d = p - s.pos;
                    if s.k == 0.0 && d.dot(s.t).abs() < tr.step {
                        let (x, y) = (d.dot(s.r).abs(), d.dot(s.u));
                        assert!(!(x < s.half - 0.2 && y > 0.1 && y < 9.5), "{} bei {:.0} m: {x:.1} seitlich, {y:.1} hoch, Material {}", tr.name, *i as f32 * tr.step, v.m);
                    }
                }
            }
        }
    }
}
