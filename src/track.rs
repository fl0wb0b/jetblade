//! Strecken: geschlossene Kurven im Raum mit Querschnitt (flach, Röhre, Säule),
//! Loopings, Schrauben, Sprüngen und Bodenfeldern.
use glam::{Quat, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

pub const DS: f32 = 4.0;

#[derive(Clone, Copy, Debug)]
pub struct Sample {
    pub pos: Vec3,
    pub t: Vec3,
    pub r: Vec3,
    pub u: Vec3,
    /// Halbe Breite entlang der Oberfläche.
    pub half: f32,
    /// Krümmung des Querschnitts: > 0 Röhre (innen), < 0 Säule (außen).
    pub k: f32,
    /// Krümmungsvektor der Mittellinie.
    pub kv: Vec3,
    pub rail: bool,
    pub gap: bool,
    /// Halbe Breite der Insel, die die Bahn in zwei Wege teilt (0 = keine).
    pub isle: f32,
    pub tunnel: bool,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum PadKind {
    Boost,
    Charge,
    Rough,
    Slick,
    /// Sprungschanze
    Jump,
}

#[derive(Clone, Copy, Debug)]
pub struct Pad {
    pub kind: PadKind,
    pub s: f32,
    pub len: f32,
    pub x: f32,
    pub half: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Env {
    Amber,
    Coral,
    Ice,
    Rust,
    Night,
    Storm,
    Azure,
}

/// Baustein einer Strecke.
#[derive(Clone, Copy, Debug)]
pub enum Seg {
    /// Gerade: Länge, Höhenänderung
    G(f32, f32),
    /// Rechtskurve: Grad, Radius, Höhenänderung
    R(f32, f32, f32),
    /// Linkskurve
    L(f32, f32, f32),
}
use Seg::*;

/// Besonderheiten. Ortsangaben zählen in Bausteinen: 3.5 = Mitte des vierten Bausteins.
#[derive(Clone, Copy, Debug)]
pub enum Feat {
    /// Vertikaler Looping nahe dieser Stelle, Radius.
    Loop(f32, f32),
    Pipe(f32, f32),
    Column(f32, f32),
    HalfPipe(f32, f32),
    /// Schraube: ganze Umdrehungen.
    Twist(f32, f32, f32),
    NoRail(f32, f32),
    Width(f32, f32, f32),
    Gap(f32, f32),
    Boost(f32, f32),
    Rough(f32, f32, f32),
    Slick(f32, f32, f32),
    Charge(f32, f32, f32),
    /// Zwei Wege um eine Insel: von, bis, halbe Inselbreite.
    Split(f32, f32, f32),
    Tunnel(f32, f32),
    /// Schanze: Ort, seitliche Lage, halbe Breite
    Jump(f32, f32, f32),
}
use Feat::*;

impl Feat {
    fn moved(self, m: &dyn Fn(f32) -> f32) -> Feat {
        match self {
            Loop(a, r) => Loop(m(a), r),
            Pipe(a, b) => Pipe(m(a), m(b)),
            Column(a, b) => Column(m(a), m(b)),
            HalfPipe(a, b) => HalfPipe(m(a), m(b)),
            Twist(a, b, t) => Twist(m(a), m(b), t),
            NoRail(a, b) => NoRail(m(a), m(b)),
            Width(a, b, w) => Width(m(a), m(b), w),
            Gap(a, l) => Gap(m(a), l),
            Boost(a, x) => Boost(m(a), x),
            Rough(a, x, l) => Rough(m(a), x, l),
            Slick(a, x, l) => Slick(m(a), x, l),
            Charge(a, x, l) => Charge(m(a), x, l),
            Split(a, b, w) => Split(m(a), m(b), w),
            Tunnel(a, b) => Tunnel(m(a), m(b)),
            Jump(a, x, h) => Jump(m(a), x, h),
        }
    }
}

pub struct TrackDef {
    pub name: &'static str,
    pub place: &'static str,
    pub env: Env,
    pub half: f32,
    pub segs: &'static [Seg],
    pub feats: &'static [Feat],
}

pub struct Track {
    pub name: String,
    pub place: String,
    pub env: Env,
    pub samples: Vec<Sample>,
    pub len: f32,
    pub step: f32,
    pub pads: Vec<Pad>,
    pub seed: u32,
}

pub struct Rng(pub u32);
impl Rng {
    pub fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / 16_777_216.0
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.next()
    }
}

pub fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Weiche Einblendung innerhalb eines Bereichs, `ramp` am Rand.
fn window(f: f32, a: f32, b: f32, ramp: f32) -> f32 {
    smooth(a, a + ramp, f) * (1.0 - smooth(b - ramp, b, f))
}

fn catmull(p0: Vec3, p1: Vec3, p2: Vec3, p3: Vec3, t: f32) -> Vec3 {
    let (t2, t3) = (t * t, t * t * t);
    0.5 * (2.0 * p1
        + (p2 - p0) * t
        + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t2
        + (3.0 * p1 - p0 - 3.0 * p2 + p3) * t3)
}

fn resample(p: &[Vec3], extra: &[(f32, f32, Vec3)], ds: f32) -> (Vec<Vec3>, Vec<(f32, f32, Vec3)>) {
    let n = p.len();
    let mut cum = vec![0.0];
    for i in 0..n {
        cum.push(cum[i] + p[i].distance(p[(i + 1) % n]));
    }
    let total = cum[n];
    let m = (total / ds).round() as usize;
    let (mut out, mut ex) = (Vec::with_capacity(m), Vec::with_capacity(m));
    let mut j = 0;
    for i in 0..m {
        let d = total * i as f32 / m as f32;
        while cum[j + 1] < d {
            j += 1;
        }
        let f = (d - cum[j]) / (cum[j + 1] - cum[j]).max(1e-6);
        let k = (j + 1) % n;
        out.push(p[j].lerp(p[k], f));
        if !extra.is_empty() {
            let (a, mut b) = (extra[j], extra[k]);
            if b.0 < a.0 - 0.5 {
                b.0 += 1.0;
            }
            ex.push((a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f, a.2.lerp(b.2, f)));
        }
    }
    (out, ex)
}

fn smooth_closed<T: Copy + std::ops::Add<Output = T> + std::ops::Mul<f32, Output = T>>(v: &mut Vec<T>, passes: usize) {
    let n = v.len();
    for _ in 0..passes {
        let c = v.clone();
        for i in 0..n {
            v[i] = c[(i + n - 1) % n] * 0.25 + c[i] * 0.5 + c[(i + 1) % n] * 0.25;
        }
    }
}

/// Weitet Kurven, die enger als `min_r` sind, durch örtliches Glätten auf.
fn relax(p: &mut Vec<Vec3>, min_r: f32) {
    let n = p.len();
    for _ in 0..900 {
        let mut w = vec![0.0f32; n];
        let mut tight = false;
        for i in 0..n {
            let (a, b, c) = (p[(i + n - 2) % n], p[i], p[(i + 2) % n]);
            let flat = |v: Vec3| Vec3::new(v.x, 0.0, v.z);
            let (d, e) = (flat(b - a), flat(c - b));
            let bend = d.normalize_or_zero().distance(e.normalize_or_zero()) / (0.5 * (d.length() + e.length()));
            if bend > 1.0 / min_r {
                tight = true;
                for o in 0..15usize {
                    let q = &mut w[(i + n + o - 7) % n];
                    *q = q.max(1.0 - (o as f32 - 7.0).abs() / 8.0);
                }
            }
        }
        if !tight {
            break;
        }
        let c = p.clone();
        for i in 0..n {
            let m = (c[(i + n - 1) % n] + c[(i + 1) % n]) * 0.5;
            p[i] = c[i].lerp(m, 0.6 * w[i]);
        }
    }
}

/// Setzt Bausteine aneinander und schließt den Kreis, indem die Geraden etwas gestreckt oder gestaucht werden.
/// Ergebnis: Mittellinie und Rundenanteil am Anfang jedes Bausteins.
fn lay_out(segs: &[Seg]) -> (Vec<Vec3>, Vec<f32>) {
    let segs = &closing(segs)[..];
    let (mut p, mut a) = (Vec3::ZERO, 0.0f32);
    let mut pts: Vec<Vec3> = vec![];
    let mut marks = vec![0usize];
    for s in segs {
        let (len, turn, dh) = match *s {
            G(l, h) => (l, 0.0, h),
            R(d, r, h) => (d.to_radians() * r, d.to_radians(), h),
            L(d, r, h) => (d.to_radians() * r, -d.to_radians(), h),
        };
        let n = (len / 2.0).ceil().max(1.0) as usize;
        let y0 = p.y;
        for j in 0..n {
            pts.push(p);
            let da = turn / n as f32;
            let d = a + da * 0.5;
            p += Vec3::new(d.sin(), 0.0, -d.cos()) * (len / n as f32);
            p.y = y0 + dh * smooth(0.0, 1.0, (j + 1) as f32 / n as f32);
            a += da;
        }
        marks.push(pts.len());
    }
    // Resthöhe und Rundungsreste gleichmäßig verteilen
    let n = pts.len();
    for (i, q) in pts.iter_mut().enumerate() {
        *q -= p * (i as f32 / n as f32);
    }
    let mut hs: Vec<f32> = pts.iter().map(|q| q.y).collect();
    smooth_closed(&mut pts, 420);
    smooth_closed(&mut hs, 500);
    pts.iter_mut().zip(hs).for_each(|(q, h)| q.y = h);
    let mut cum = vec![0.0f32];
    for i in 0..n {
        cum.push(cum[i] + pts[i].distance(pts[(i + 1) % n]));
    }
    (pts, marks.iter().map(|&m| cum[m] / cum[n]).collect())
}

/// Passt Längen, Radien und Winkel gemeinsam ganz leicht an, bis der Kurs sich schließt.
/// Gesucht ist die kleinste Änderung; der Gesamtwinkel bleibt ein Vielfaches von 360 Grad.
fn closing(segs: &[Seg]) -> Vec<Seg> {
    let mut q = segs.to_vec();
    let end = |q: &[Seg]| -> [f32; 3] {
        let (mut e, mut a) = (Vec2::ZERO, 0.0f32);
        for s in q {
            let d = Vec2::new(a.sin(), -a.cos());
            match *s {
                G(l, _) => e += d * l,
                R(g, r, _) | L(g, r, _) => {
                    let sg = if matches!(s, R(..)) { 1.0 } else { -1.0 };
                    let b = g.to_radians();
                    e += Vec2::new(-d.y, d.x) * sg * r * (1.0 - b.cos()) + d * r * b.sin();
                    a += b * sg;
                }
            }
        }
        [e.x / 100.0, e.y / 100.0, a * 10.0]
    };
    let goal = (end(segs)[2] / 10.0 / TAU).round() * TAU * 10.0;
    // zwei Stellgrößen je Kurve, eine je Gerade; Winkel sind steifer
    let turn = |s: Seg, which: usize, v: f32| -> Seg {
        match (s, which) {
            (G(l, h), 0) => G(l * v.exp(), h),
            (R(g, r, h), 0) => R(g, r * (v * 0.55).exp(), h),
            (L(g, r, h), 0) => L(g, r * (v * 0.55).exp(), h),
            (R(g, r, h), 1) => R(g + v * 24.0, r, h),
            (L(g, r, h), 1) => L(g + v * 24.0, r, h),
            (s, _) => s,
        }
    };
    for _ in 0..60 {
        let e = end(&q);
        let e = [-e[0], -e[1], goal - e[2]];
        if e.iter().map(|x| x.abs()).sum::<f32>() < 0.002 {
            break;
        }
        let mut j: Vec<(usize, usize, [f32; 3])> = vec![];
        for i in 0..q.len() {
            for w in 0..2 {
                let mut p = q.clone();
                p[i] = turn(q[i], w, 0.01);
                let (a, b) = (end(&p), end(&q));
                j.push((i, w, [(a[0] - b[0]) * 100.0, (a[1] - b[1]) * 100.0, (a[2] - b[2]) * 100.0]));
            }
        }
        let mut m = [[0.0f32; 3]; 3];
        for (_, _, c) in &j {
            for x in 0..3 {
                for y in 0..3 {
                    m[x][y] += c[x] * c[y];
                }
            }
        }
        (0..3).for_each(|x| m[x][x] += 1e-3);
        let l = glam::Mat3::from_cols_array_2d(&m).inverse() * Vec3::from(e);
        let l = l.to_array();
        let d: Vec<f32> = j.iter().map(|(_, _, c)| (0..3).map(|x| c[x] * l[x]).sum()).collect();
        let big = d.iter().fold(0.0f32, |a, x| a.max(x.abs()));
        let f = (0.12 / big.max(1e-6)).min(1.0);
        for ((i, w, _), v) in j.iter().zip(d) {
            q[*i] = turn(q[*i], *w, v * f);
        }
    }
    q
}

impl Track {
    pub fn from_def(d: &TrackDef, seed: u32) -> Track {
        let (base, marks) = lay_out(d.segs);
        let feats: Vec<Feat> = d
            .feats
            .iter()
            .map(|f| {
                f.moved(&|u: f32| {
                    let i = (u.max(0.0) as usize).min(d.segs.len() - 1);
                    marks[i] + (marks[i + 1] - marks[i]) * (u - i as f32)
                })
            })
            .collect();
        Self::finish(d.name.into(), d.place.into(), d.env, base, d.half, &feats, seed)
    }

    /// Aus Stützpunkten, für Zufallsstrecken.
    pub fn build(name: String, place: String, env: Env, pts: &[Vec3], half: f32, feats: &[Feat], seed: u32) -> Track {
        let n = pts.len();
        let mut dense = vec![];
        for i in 0..n {
            let g = |k: usize| pts[(i + k + n - 1) % n];
            for j in 0..48 {
                dense.push(catmull(g(0), g(1), g(2), g(3), j as f32 / 48.0));
            }
        }
        let (mut base, _) = resample(&dense, &[], DS);
        smooth_closed(&mut base, 260);
        let (mut coarse, _) = resample(&base, &[], 16.0);
        relax(&mut coarse, 175.0);
        let m = coarse.len();
        let mut fine = vec![];
        for i in 0..m {
            let g = |k: usize| coarse[(i + k + m - 1) % m];
            for j in 0..4 {
                fine.push(catmull(g(0), g(1), g(2), g(3), j as f32 / 4.0));
            }
        }
        smooth_closed(&mut fine, 12);
        Self::finish(name, place, env, fine, half, feats, seed)
    }

    fn finish(name: String, place: String, env: Env, base: Vec<Vec3>, half: f32, feats: &[Feat], seed: u32) -> Track {
        let (mut base, _) = resample(&base, &[], DS);
        let nb = base.len();
        // tiefster Punkt: über dem Meer knapp, über den Wolken hoch
        let low = base.iter().map(|p| p.y).fold(f32::MAX, f32::min);
        let lift = match env {
            Env::Azure => 13.0,
            Env::Coral => 48.0,
            _ => 110.0,
        };
        base.iter_mut().for_each(|p| p.y += lift - low);
        let ramp = |m: f32| m / (nb as f32 * DS);

        // Loopings an der geradesten Stelle in der Nähe einsetzen.
        let mut loops: Vec<(usize, f32)> = vec![];
        for f in feats {
            if let Loop(at, r) = *f {
                let c = (at * nb as f32) as i32;
                let w = 30;
                let bend = |i: i32| {
                    let g = |o: i32| base[(i + o).rem_euclid(nb as i32) as usize];
                    let (a, b) = ((g(0) - g(-35)).normalize(), (g(35) - g(0)).normalize());
                    a.distance(b)
                };
                let best = (c - w..=c + w).min_by(|a, b| bend(*a).total_cmp(&bend(*b))).unwrap_or(c);
                loops.push((best.rem_euclid(nb as i32) as usize, r));
            }
        }
        loops.sort_by_key(|l| l.0);
        let flat_right = |i: usize, b: &[Vec3]| {
            let t = b[(i + 1) % nb] - b[(i + nb - 1) % nb];
            Vec3::new(t.x, 0.0, t.z).normalize().cross(Vec3::Y)
        };
        let off = half + 5.0;
        let orig = base.clone();
        for &(at, _) in &loops {
            let r = flat_right(at, &orig);
            for d in 0..110usize {
                let w = 1.0 - smooth(0.0, 110.0, d as f32);
                let (a, b) = ((at + nb - d) % nb, (at + 1 + d) % nb);
                base[a] -= r * off * w;
                base[b] += r * off * w;
            }
        }
        // (Anteil der Runde, Gewicht der Looping-Orientierung, Aufwärtsvektor)
        let (mut p, mut ex) = (vec![], vec![]);
        for i in 0..nb {
            p.push(base[i]);
            ex.push((i as f32 / nb as f32, 0.0, Vec3::Y));
            if let Some(&(_, rad)) = loops.iter().find(|l| l.0 == i) {
                let r = flat_right(i, &orig);
                let t = Vec3::Y.cross(r);
                let steps = (TAU * rad / DS) as usize;
                let dy = base[(i + 1) % nb].y - base[i].y;
                for j in 1..steps {
                    let q = j as f32 / steps as f32;
                    let a = q * TAU;
                    let side = 2.0 * off * smooth(0.0, 1.0, q);
                    p.push(base[i] + t * (rad * a.sin()) + Vec3::Y * (rad * (1.0 - a.cos()) + dy * q) + r * side);
                    let w = smooth(0.0, 0.06, q) * (1.0 - smooth(0.94, 1.0, q));
                    ex.push((i as f32 / nb as f32, w.max(0.001), Vec3::Y * a.cos() - t * a.sin()));
                }
            }
        }
        let (mut p, ex) = resample(&p, &ex, DS);
        smooth_closed(&mut p, 10);
        let n = p.len();
        let len: f32 = (0..n).map(|i| p[i].distance(p[(i + 1) % n])).sum();
        let step = len / n as f32;

        let tan: Vec<Vec3> = (0..n).map(|i| (p[(i + 1) % n] - p[(i + n - 1) % n]).normalize()).collect();
        let mut kv: Vec<Vec3> =
            (0..n).map(|i| (tan[(i + 1) % n] - tan[(i + n - 1) % n]) / (2.0 * step)).collect();
        smooth_closed(&mut kv, 12);

        // Automatische Überhöhung in Kurven.
        let mut bank: Vec<f32> = (0..n)
            .map(|i| {
                let r = tan[i].cross(Vec3::Y).normalize_or_zero();
                (kv[i].dot(r) * 125.0).clamp(-0.62, 0.62) * (1.0 - ex[i].1)
            })
            .collect();
        smooth_closed(&mut bank, 160);

        let mut samples = Vec::with_capacity(n);
        for i in 0..n {
            let f = ex[i].0.rem_euclid(1.0);
            let looped = ex[i].1 > 0.0;
            let t = tan[i];
            let (mut w, mut k, mut rail, mut gap, mut twist, mut calm) = (half, 0.0f32, true, false, 0.0, 1.0f32);
            let (mut isle, mut tunnel) = (0.0f32, false);
            if !looped {
                for ft in feats {
                    match *ft {
                        Pipe(a, b) | Column(a, b) if f > a && f < b => {
                            let e = window(f, a, b, ramp(190.0).min((b - a) * 0.4));
                            let sgn = if matches!(ft, Pipe(..)) { 1.0 } else { -1.0 };
                            let wide = 29.0;
                            w += (wide - w) * e;
                            k = sgn * e * PI / w;
                            calm = 1.0 - e;
                        }
                        HalfPipe(a, b) if f > a && f < b => {
                            let e = window(f, a, b, ramp(160.0).min((b - a) * 0.4));
                            w += (24.0 - w) * e;
                            k = e * PI * 0.55 / w;
                        }
                        Twist(a, b, turns) if f > a && f < b => twist = turns * TAU * smooth(a, b, f),
                        NoRail(a, b) if f > a && f < b => rail = false,
                        Width(a, b, ww) if f > a && f < b => w += (ww - w) * window(f, a, b, ramp(110.0).min((b - a) * 0.4)),
                        Split(a, b, iw) if f > a && f < b => {
                            let r = ramp(150.0).min((b - a) * 0.35);
                            w += ((iw + 13.0).max(half) - half) * window(f, a, b, r);
                            isle = iw * window(f, a + r * 0.6, b - r * 0.6, r * 0.8);
                        }
                        Tunnel(a, b) if f > a && f < b => tunnel = true,
                        Gap(a, metres) => {
                            let d = (f - a) * nb as f32 * DS;
                            gap |= d >= 0.0 && d < metres;
                        }
                        _ => {}
                    }
                }
            }
            let up = Vec3::Y.lerp(ex[i].2, ex[i].1.clamp(0.0, 1.0));
            let up = if ex[i].1 > 0.5 { ex[i].2 } else { up };
            let mut r = t.cross(up).normalize();
            let mut u = r.cross(t);
            let q = Quat::from_axis_angle(t, bank[i] * calm + twist);
            r = q * r;
            u = q * u;
            samples.push(Sample { pos: p[i], t, r, u, half: w, k, kv: kv[i], rail, gap, isle, tunnel });
        }

        let mut tr = Track { name, place, env, samples, len, step, pads: vec![], seed };
        // Anteil der Grundkurve in Streckenmeter umrechnen.
        let at = |f: f32| -> f32 {
            let i = (0..n).find(|&i| ex[i].0 >= f).unwrap_or(0);
            i as f32 * step
        };
        for ft in feats {
            let pad = match *ft {
                Boost(f, x) => Pad { kind: PadKind::Boost, s: at(f), len: 26.0, x: x * half, half: 4.2 },
                Rough(f, x, l) => Pad { kind: PadKind::Rough, s: at(f), len: l, x: x * half, half: half * 0.4 },
                Slick(f, x, l) => Pad { kind: PadKind::Slick, s: at(f), len: l, x: x * half, half: half * 0.55 },
                Charge(f, x, l) => Pad { kind: PadKind::Charge, s: at(f), len: l, x: x * half, half: 5.0 },
                Jump(f, x, h) => Pad { kind: PadKind::Jump, s: at(f), len: 16.0, x: x * half, half: h },
                _ => continue,
            };
            tr.pads.push(pad);
        }
        tr
    }

    pub fn at(&self, s: f32) -> Sample {
        let n = self.samples.len();
        let f = s.rem_euclid(self.len) / self.step;
        let i = f as usize % n;
        let q = f - f.floor();
        let (a, b) = (&self.samples[i], &self.samples[(i + 1) % n]);
        let t = a.t.lerp(b.t, q).normalize();
        let r = a.r.lerp(b.r, q);
        let r = (r - t * r.dot(t)).normalize();
        Sample {
            pos: a.pos.lerp(b.pos, q),
            t,
            r,
            u: r.cross(t),
            half: a.half + (b.half - a.half) * q,
            k: a.k + (b.k - a.k) * q,
            kv: a.kv.lerp(b.kv, q),
            rail: a.rail,
            gap: a.gap,
            isle: a.isle + (b.isle - a.isle) * q,
            tunnel: a.tunnel,
        }
    }

    /// Vorzeichenbehafteter kürzester Abstand b - a auf der Runde.
    pub fn delta(&self, a: f32, b: f32) -> f32 {
        let d = (b - a).rem_euclid(self.len);
        if d > self.len * 0.5 { d - self.len } else { d }
    }

    pub fn pad_at(&self, s: f32, x: f32) -> Option<PadKind> {
        self.pads
            .iter()
            .find(|p| (s - p.s).rem_euclid(self.len) < p.len && (x - p.x).abs() < p.half + 0.8)
            .map(|p| p.kind)
    }

    pub fn outline(&self, count: usize) -> Vec<Vec2> {
        (0..count)
            .map(|i| {
                let p = self.samples[i * self.samples.len() / count].pos;
                Vec2::new(p.x, p.z)
            })
            .collect()
    }

    /// Zufallsstrecke für den Zufalls-Cup.
    pub fn random(seed: u32) -> Track {
        let mut g = Rng(seed.wrapping_mul(2_654_435_761) | 1);
        for _ in 0..8 {
            g.next();
        }
        let n = 11 + (g.next() * 4.0) as usize;
        let mut pts = vec![];
        for i in 0..n {
            let a = i as f32 / n as f32 * TAU;
            let r = if i < 2 { 950.0 } else { g.range(620.0, 1250.0) };
            let y = if i < 2 { 20.0 } else { g.range(-10.0, 110.0) };
            pts.push(Vec3::new(a.sin() * r * 1.25, y + 110.0, a.cos() * r));
        }
        let mut f = vec![Charge(0.955, 0.55, 150.0)];
        f.push(Charge(g.range(0.42, 0.52), g.range(-0.6, 0.6), 120.0));
        let slots = [0.2f32, 0.38, 0.56, 0.74];
        for s in slots {
            let d = g.next();
            f.push(match (d * 9.0) as u32 {
                0 => Loop(s + 0.05, g.range(85.0, 120.0)),
                1 => Pipe(s, s + 0.13),
                2 => Column(s, s + 0.13),
                3 => HalfPipe(s, s + 0.12),
                4 => Twist(s, s + 0.12, 1.0),
                5 => NoRail(s, s + 0.07),
                6 => Split(s, s + 0.11, 5.0),
                7 => Jump(s + 0.05, 0.0, 7.0),
                _ => Gap(s + 0.05, 130.0),
            });
            f.push(Boost(s - 0.03, g.range(-0.6, 0.6)));
        }
        let envs = [Env::Amber, Env::Coral, Env::Ice, Env::Rust, Env::Night, Env::Storm, Env::Azure];
        let env = envs[(g.next() * 6.99) as usize];
        Self::build(format!("Zufall {:04}", seed % 10_000), env_name(env).into(), env, &pts, 15.5, &f, seed)
    }
}

pub fn env_name(e: Env) -> &'static str {
    match e {
        Env::Amber => "Bernsteinmeer",
        Env::Coral => "Korallenstadt",
        Env::Ice => "Eisnadel",
        Env::Rust => "Rostwüste",
        Env::Night => "Nachtwerft",
        Env::Storm => "Gewitterkrone",
        Env::Azure => "Tiefblau",
    }
}

pub const CUPS: [(&str, &str); 3] =
    [("Kiesel-Cup", "Zum Warmfahren"), ("Prisma-Cup", "Loopings und Röhren"), ("Orkan-Cup", "Für Schwindelfreie")];

pub static TRACKS: [TrackDef; 12] = [
    // ---- Kiesel-Cup
    TrackDef {
        name: "Weite See", place: "Tiefblau", env: Env::Azure, half: 19.0,
        // weite Bögen knapp über dem Wasser, fast ohne Bremsen
        segs: &[G(750., 0.), R(55., 480., 6.), G(280., 0.), R(75., 420., 8.), G(420., 8.), L(60., 400., -6.), G(240., -4.), R(120., 340., -6.), G(620., 0.),
            L(50., 420., 6.), G(220., 4.), R(95., 360., -8.), G(380., -4.), R(125., 380., -4.), G(420., 0.)],
        feats: &[Boost(0.55, 0.0), HalfPipe(2.9, 4.1), Jump(4.45, 0.0, 8.0), Boost(6.5, -0.5), Split(8.08, 8.92, 6.0), Boost(8.3, -0.72), Boost(8.65, -0.72),
            Charge(8.35, 0.72, 190.), Boost(12.4, 0.4), Charge(14.2, -0.5, 130.)],
    },
    TrackDef {
        name: "Lagunenring", place: "Korallenstadt", env: Env::Coral, half: 17.0,
        // Stadtkurs: Schikanen, Tunnel unter den Türmen, Wegwahl am Wasser
        segs: &[G(750., 0.), R(85., 230., 10.), G(260., 10.), L(65., 210., 0.), G(200., 0.), R(80., 210., 10.), G(420., -10.), R(80., 300., -10.), G(650., 0.),
            R(60., 320., 10.), G(160., 0.), L(45., 230., 0.), G(120., 0.), R(50., 230., 0.), G(300., 0.), R(115., 260., -10.), G(380., 0.)],
        feats: &[Boost(0.55, 0.4), Boost(2.5, -0.5), Charge(4.3, 0.5, 90.), Tunnel(6.0, 7.5), Boost(6.4, 0.0), Split(8.05, 8.95, 6.5), Boost(8.3, 0.78),
            Boost(8.62, 0.78), Charge(8.3, -0.78, 200.), Rough(10.4, -0.6, 90.), Jump(14.45, 0.0, 7.0), Charge(16.2, 0.5, 110.)],
    },
    TrackDef {
        name: "Zunderschleife", place: "Rostwüste", env: Env::Rust, half: 16.5,
        // Looping, Bergauffahrt, Sprung über die Schlucht
        segs: &[G(900., 0.), R(100., 250., 40.), G(320., 40.), R(80., 210., 10.), G(520., -50.), L(95., 260., -20.), G(260., 0.), R(95., 220., 10.), G(300., 10.),
            L(110., 240., 0.), G(420., -20.), R(150., 230., -10.), G(350., 0.), R(140., 260., -10.), G(400., 0.)],
        feats: &[Boost(0.35, 0.0), Loop(0.62, 100.), Slick(2.5, 0.4, 120.), Boost(4.12, 0.0), Gap(4.35, 150.), HalfPipe(4.95, 6.05), Charge(6.4, -0.5, 130.), Boost(8.5, 0.4),
            Split(10.08, 10.92, 6.0), Boost(10.45, -0.78), Charge(10.3, 0.78, 130.), Boost(12.5, 0.4), Charge(14.2, 0.5, 110.)],
    },
    TrackDef {
        name: "Dockfieber", place: "Nachtwerft", env: Env::Night, half: 16.0,
        // Achter: die Hochbahn kreuzt über die Startgerade
        segs: &[G(700., 0.), R(75., 260., 8.), G(200., 8.), R(195., 250., 30.), G(620., 14.), L(40., 300., 0.), G(200., 0.), R(40., 300., -5.), G(250., -5.),
            L(150., 240., -20.), G(300., -10.), L(120., 250., -20.), G(380., 0.)],
        feats: &[Boost(0.5, 0.0), Charge(2.4, 0.5, 100.), Boost(4.3, 0.0), Column(5.0, 8.1), NoRail(8.2, 8.9), Boost(8.5, 0.5), Tunnel(9.0, 10.1), Slick(10.3, -0.3, 110.),
            Boost(10.75, -0.4), Charge(12.15, 0.5, 130.)],
    },
    // ---- Prisma-Cup
    TrackDef {
        name: "Treibinsel", place: "Bernsteinmeer", env: Env::Amber, half: 16.0,
        // Wendel nach oben, dann im Sprung wieder hinunter
        segs: &[G(800., 0.), R(90., 260., 10.), G(300., 10.), L(70., 240., 10.), G(350., 0.), R(470., 230., 95.), G(420., 10.), L(60., 300., 0.), G(450., -60.),
            R(100., 250., -30.), G(300., -20.), R(80., 300., -10.), G(250., 0.), R(110., 260., -10.), G(380., 0.)],
        feats: &[Boost(0.3, 0.0), Loop(0.62, 95.), HalfPipe(2.9, 4.1), Boost(4.5, 0.0), Charge(6.3, 0.5, 130.), Boost(8.08, 0.0), Gap(8.3, 160.), NoRail(10.1, 10.9),
            Boost(10.5, 0.4), Jump(12.4, 0.0, 7.0), Charge(14.2, -0.5, 110.)],
    },
    TrackDef {
        name: "Nadelöhr", place: "Eisnadel", env: Env::Ice, half: 15.5,
        // eng und verwinkelt: Luftbremsen zählen mehr als Boost
        segs: &[G(650., 0.), L(50., 200., 5.), G(100., 5.), R(95., 180., 10.), G(100., 5.), L(45., 200., 5.), G(350., 20.), R(110., 190., 0.), G(240., -10.),
            L(60., 180., -10.), G(90., 0.), R(120., 180., -10.), G(500., -20.), L(40., 300., 0.), G(180., 0.), R(140., 210., 0.), G(400., 0.), R(90., 250., 0.), G(400., 0.)],
        feats: &[Boost(0.5, 0.4), Slick(6.1, 0.0, 130.), Charge(6.65, 0.5, 100.), Width(8.6, 11.5, 11.0), Boost(12.03, 0.0), Twist(12.08, 12.95, 1.0), Pipe(14.7, 16.6),
            Boost(16.75, 0.0), Charge(18.2, -0.5, 110.)],
    },
    TrackDef {
        name: "Tiefenrausch", place: "Tiefblau", env: Env::Azure, half: 16.5,
        // Dünung hebt ab, danach die lange Glasröhre
        segs: &[G(800., 0.), R(70., 300., 10.), G(170., 22.), G(170., -22.), G(170., 22.), G(170., -22.), L(100., 260., 0.), G(300., 0.), R(180., 230., 10.), G(600., 30.),
            L(90., 280., 10.), G(250., -20.), R(120., 300., -20.), G(420., -10.), L(60., 350., 0.), G(200., 0.), R(130., 260., 0.), G(250., 0.), R(110., 260., 0.), G(400., 0.)],
        feats: &[Boost(0.55, 0.0), Boost(3.5, 0.0), HalfPipe(5.9, 7.1), Boost(7.5, 0.0), Pipe(8.9, 11.4), Boost(9.6, 0.3), Boost(10.5, -0.4), Split(13.05, 13.95, 6.5),
            Boost(13.45, 0.8), Charge(13.25, -0.8, 160.), Jump(15.4, 0.0, 7.0), NoRail(17.05, 17.95), Charge(19.2, 0.5, 100.)],
    },
    TrackDef {
        name: "Mesasprung", place: "Rostwüste", env: Env::Rust, half: 16.0,
        // drei große Sprünge
        segs: &[G(800., 10.), R(80., 350., 40.), G(550., 30.), R(70., 300., 0.), G(600., -90.), L(110., 250., -20.), G(300., 10.), L(60., 300., 20.), G(500., 30.),
            R(170., 240., 20.), G(520., -20.), R(70., 300., -10.), G(350., -10.), R(140., 280., -10.), G(420., 0.)],
        feats: &[Boost(0.4, 0.0), Gap(0.6, 160.), Boost(2.5, 0.4), Boost(4.1, 0.0), Gap(4.3, 180.), Charge(6.35, -0.5, 130.), Boost(8.03, 0.0), Twist(8.08, 8.95, -1.0),
            HalfPipe(8.98, 9.98), Boost(10.2, -0.4), NoRail(10.25, 10.8), Jump(12.4, 0.0, 7.0), Charge(14.2, 0.5, 100.)],
    },
    // ---- Orkan-Cup
    TrackDef {
        name: "Kranballett", place: "Nachtwerft", env: Env::Night, half: 15.0,
        // rechte Winkel zwischen den Kränen
        segs: &[G(700., 0.), R(90., 175., 0.), G(300., 10.), L(90., 175., 0.), G(350., 15.), R(90., 175., 10.), G(260., 0.), R(90., 175., 10.), G(620., 20.),
            L(90., 190., 0.), G(300., -10.), R(90., 180., -10.), G(420., -20.), R(90., 180., 0.), G(700., -20.), R(90., 200., -5.), G(400., 0.)],
        feats: &[Boost(0.5, 0.3), Boost(2.4, 0.0), Tunnel(4.0, 5.95), Boost(4.4, -0.4), Charge(6.3, 0.5, 100.), Split(8.08, 8.92, 6.0), Boost(8.3, 0.85), Boost(8.62, 0.85),
            Charge(8.35, -0.85, 140.), NoRail(10.05, 10.95), Boost(12.1, 0.0), Gap(12.4, 150.), Boost(14.2, -0.4), Loop(14.5, 90.), Charge(16.2, -0.5, 90.)],
    },
    TrackDef {
        name: "Blitzableiter", place: "Gewitterkrone", env: Env::Storm, half: 15.0,
        segs: &[G(750., 0.), R(60., 350., 20.), G(450., 30.), L(80., 260., 10.), G(250., 20.), R(140., 240., 20.), G(300., 10.), R(60., 300., -30.), G(400., -40.),
            L(120., 240., -20.), G(350., 0.), R(100., 220., 0.), G(260., 10.), R(90., 250., 0.), G(550., -10.), R(110., 280., -20.), G(420., 0.)],
        feats: &[Boost(0.35, 0.0), Loop(0.62, 90.), Column(1.8, 4.5), Boost(6.5, 0.4), Slick(8.4, 0.0, 150.), NoRail(10.1, 10.9), Charge(10.35, 0.5, 110.), Jump(12.4, 0.0, 6.0),
            Boost(14.03, 0.0), Twist(14.08, 14.95, -1.0), Charge(16.2, 0.5, 90.)],
    },
    TrackDef {
        name: "Polarkrone", place: "Eisnadel", env: Env::Ice, half: 15.0,
        // die schnellste: lange Radien, wenig Halt
        segs: &[G(900., 0.), R(70., 550., 30.), G(500., 20.), L(110., 420., 20.), G(400., 10.), R(130., 380., 10.), G(600., -30.), R(80., 450., -10.), G(300., 10.),
            L(70., 400., 10.), G(450., -20.), R(140., 330., -20.), G(500., -20.), R(120., 380., -10.), G(450., 0.)],
        feats: &[Boost(0.5, 0.5), Slick(1.4, -0.2, 200.), HalfPipe(2.9, 4.05), Charge(4.35, 0.5, 120.), NoRail(5.6, 6.3), Boost(6.12, 0.0), Gap(6.38, 160.), Pipe(8.6, 10.5),
            Boost(10.75, 0.0), Boost(12.03, 0.3), Twist(12.08, 12.95, 1.0), Charge(14.2, -0.5, 90.)],
    },
    TrackDef {
        name: "Sturmauge", place: "Gewitterkrone", env: Env::Storm, half: 14.5,
        // hinauf ins Gewitter und in der Wendel durchs Auge zurück
        segs: &[G(700., 0.), R(90., 260., 20.), G(500., 60.), R(90., 240., 20.), G(350., 20.), L(80., 220., 0.), G(400., 20.), R(470., 220., -110.), G(500., 0.),
            L(110., 240., -10.), G(300., 0.), R(80., 210., 0.), G(200., 0.), L(50., 210., 0.), G(420., -10.), R(140., 230., 0.), G(350., 0.), R(90., 250., -10.), G(400., 0.)],
        feats: &[Boost(0.5, 0.0), Boost(2.2, 0.0), Loop(2.5, 88.), NoRail(4.1, 4.9), Boost(4.5, 0.4), Charge(6.3, 0.5, 110.), Boost(8.05, 0.0), Column(8.2, 9.95),
            Width(10.5, 13.6, 11.0), Boost(14.1, 0.0), Gap(14.4, 140.), Pipe(14.95, 16.6), Charge(18.2, 0.5, 80.)],
    },
];

pub fn track(i: usize) -> Track {
    Track::from_def(&TRACKS[i % TRACKS.len()], 77 + i as u32 * 131)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(t: &Track) -> (f32, f32) {
        let n = t.samples.len();
        let mut min_r = f32::MAX;
        for s in &t.samples {
            let side = s.kv.dot(s.t.cross(Vec3::Y).normalize_or_zero()).abs();
            if s.t.y.abs() < 0.5 && s.u.y > 0.5 {
                min_r = min_r.min(1.0 / side.max(1e-5));
            }
            assert!(s.pos.is_finite() && s.u.is_finite() && (s.r.length() - 1.0).abs() < 0.01);
        }
        let mut clear = f32::MAX;
        for i in (0..n).step_by(4) {
            for j in (i + 60..n).step_by(4) {
                if n - (j - i) < 60 {
                    continue;
                }
                clear = clear.min(t.samples[i].pos.distance(t.samples[j].pos));
            }
        }
        (min_r, clear)
    }

    /// Alle Kurse von oben als Bild, Helligkeit = Höhe.
    #[test]
    fn draw_plan() {
        let mut im = image::RgbImage::new(1600, 1200);
        for (i, d) in TRACKS.iter().enumerate() {
            let g: Vec<String> = closing(d.segs)
                .iter()
                .zip(d.segs)
                .map(|(a, b)| match (*a, *b) {
                    (G(x, _), G(y, _)) => format!("G{:.0}/{y:.0}", x),
                    (R(g, x, _) | L(g, x, _), R(h, y, _) | L(h, y, _)) => format!("K{g:.0}°{x:.0}/{h:.0}°{y:.0}"),
                    _ => String::new(),
                })
                .collect();
            println!("{:15} {}", d.name, g.join(" "));
            let t = track(i);
            let (lo, hi) = t.samples.iter().fold((Vec3::MAX, Vec3::MIN), |a, s| (a.0.min(s.pos), a.1.max(s.pos)));
            let z = 370.0 / (hi.x - lo.x).max(hi.z - lo.z);
            let (ox, oy) = ((i % 4) as f32 * 400.0 + 15.0, (i / 4) as f32 * 400.0 + 15.0);
            for (j, s) in t.samples.iter().enumerate() {
                let h = (s.pos.y - lo.y) / (hi.y - lo.y).max(1.0);
                let c = if j < 20 { [255, 255, 255] } else if s.gap { [255, 0, 0] } else if s.isle > 0.5 { [80, 255, 120] } else if s.k.abs() > 0.01 { [90, 160, 255] } else if s.tunnel { [255, 80, 255] } else { [(90.0 + 165.0 * h) as u8, (70.0 + 120.0 * h) as u8, 40] };
                for q in 0..9 {
                    let (x, y) = (ox + (s.pos.x - lo.x) * z + (q % 3) as f32, oy + (s.pos.z - lo.z) * z + (q / 3) as f32);
                    im.put_pixel((x as u32).min(1599), (y as u32).min(1199), image::Rgb(c));
                }
            }
        }
        let _ = im.save(std::env::temp_dir().join("jetblade_plan.png"));
    }

    #[test]
    fn tracks_are_drivable() {
        let mut bad = vec![];
        for i in 0..TRACKS.len() {
            let t = track(i);
            let (r, c) = check(&t);
            println!("{:16} {:5.0} m  engster Radius {:4.0}  Abstand {:4.0}", t.name, t.len, r, c);
            if r < 120.0 || c < 34.0 || t.len < 5000.0 || t.len > 10_500.0 {
                bad.push(t.name.clone());
            }
        }
        for i in 0..40 {
            let t = Track::random(1000 + i * 37);
            let (r, c) = check(&t);
            if r < 100.0 || c < 34.0 {
                bad.push(format!("{} r{r:.0} c{c:.0}", t.name));
            }
        }
        assert!(bad.is_empty(), "{bad:?}");
    }
}
