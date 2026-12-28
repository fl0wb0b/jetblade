//! Die 30 Gleiter: Werte und selbst erzeugte 3D-Formen.
use glam::{Vec2, Vec3};
use std::f32::consts::TAU;

/// pos3 normal3 uv2 farbe3 material1
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vert {
    pub p: [f32; 3],
    pub n: [f32; 3],
    pub uv: [f32; 2],
    pub c: [f32; 3],
    pub m: f32,
}

pub const M_PAINT: f32 = 0.0;
pub const M_METAL: f32 = 1.0;
pub const M_GLASS: f32 = 2.0;
pub const M_GLOW: f32 = 3.0;
pub const M_ROCK: f32 = 4.0;
pub const M_FACADE: f32 = 5.0;
pub const M_GROUND: f32 = 6.0;
pub const M_DECK: f32 = 7.0;
pub const M_PAD: f32 = 8.0;
pub const M_WATER: f32 = 9.0;
pub const M_CLOUD: f32 = 10.0;
pub const M_SIGN: f32 = 11.0;
pub const M_TUBE: f32 = 12.0;

#[derive(Default, Clone)]
pub struct Mesh {
    pub v: Vec<Vert>,
    pub i: Vec<u32>,
}

impl Mesh {
    pub fn vert(&mut self, p: Vec3, n: Vec3, uv: Vec2, c: Vec3, m: f32) -> u32 {
        self.v.push(Vert { p: p.into(), n: n.into(), uv: uv.into(), c: c.into(), m });
        self.v.len() as u32 - 1
    }
    /// Viereck a-b-c-d gegen den Uhrzeigersinn, flach schattiert.
    pub fn quad(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3, col: Vec3, m: f32) {
        let n = (b - a).cross(d - a) + (c - b).cross(a - b) + (d - c).cross(b - c);
        let n = n.normalize_or_zero();
        let uv = [Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y];
        let i = self.vert(a, n, uv[0], col, m);
        self.vert(b, n, uv[1], col, m);
        self.vert(c, n, uv[2], col, m);
        self.vert(d, n, uv[3], col, m);
        self.i.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
    }
    pub fn boxed(&mut self, c: Vec3, h: Vec3, col: Vec3, m: f32) {
        self.oriented_box(c, Vec3::X * h.x, Vec3::Y * h.y, Vec3::Z * h.z, col, m);
    }
    pub fn oriented_box(&mut self, c: Vec3, x: Vec3, y: Vec3, z: Vec3, col: Vec3, m: f32) {
        self.quad(c - x - y + z, c + x - y + z, c + x + y + z, c - x + y + z, col, m);
        self.quad(c + x - y - z, c - x - y - z, c - x + y - z, c + x + y - z, col, m);
        self.quad(c + x - y + z, c + x - y - z, c + x + y - z, c + x + y + z, col, m);
        self.quad(c - x - y - z, c - x - y + z, c - x + y + z, c - x + y - z, col, m);
        self.quad(c - x + y + z, c + x + y + z, c + x + y - z, c - x + y - z, col, m);
        self.quad(c - x - y - z, c + x - y - z, c + x - y + z, c - x - y + z, col, m);
    }
    /// Rumpf aus Spanten: (z, Mitte x, Mitte y, halbe Breite, Höhe oben, Höhe unten).
    /// `sq` = Exponent des Querschnitts (2 rund, größer = kantiger). `seams` sind Plattenfugen quer
    /// zum Rumpf als Anteil der Länge. Farbe je Fläche aus (Länge, oben, rechts), damit Kanten scharf bleiben.
    fn loft(&mut self, st: &[[f32; 6]], sq: f32, seg: usize, m: f32, seams: &[f32], col: impl Fn(f32, f32, f32) -> Vec3) {
        let spans = (st.len() - 1) as f32;
        let at = |t: f32| -> [f32; 6] {
            let i = (t.max(0.0) as usize).min(st.len() - 2);
            let g = |k: i32| st[(i as i32 + k).clamp(0, st.len() as i32 - 1) as usize];
            let (a, b, c, d, t) = (g(-1), g(0), g(1), g(2), t - i as f32);
            let (t2, t3) = (t * t, t * t * t);
            std::array::from_fn(|k| {
                let (m0, m1) = ((c[k] - a[k]) * 0.4, (d[k] - b[k]) * 0.4);
                let o = (2.0 * t3 - 3.0 * t2 + 1.0) * b[k] + (t3 - 2.0 * t2 + t) * m0 + (3.0 * t2 - 2.0 * t3) * c[k] + (t3 - t2) * m1;
                if k > 2 { o.max(0.01) } else { o }
            })
        };
        let point = |t: f32, a: f32| {
            let s = at(t.clamp(0.0, spans));
            let (sa, ca) = a.sin_cos();
            let e = 2.0 / sq;
            let x = ca.signum() * ca.abs().powf(e) * s[3];
            let y = sa.signum() * sa.abs().powf(e) * if sa > 0.0 { s[4] } else { s[5] };
            Vec3::new(s[1] + x, s[2] + y, s[0])
        };
        // Fugen sind schmale Zusatzringe und zwei Längslinien an den Schultern
        let mut ts: Vec<f32> = (0..=(spans as usize) * 5).map(|k| k as f32 / 5.0).collect();
        let mut an: Vec<f32> = (0..=seg).map(|k| k as f32 / seg as f32 * TAU).collect();
        let cuts: Vec<f32> = seams.iter().map(|q| q * spans).collect();
        let lines = if seams.is_empty() { vec![] } else { vec![0.62, std::f32::consts::PI - 0.62] };
        ts.extend(cuts.iter().flat_map(|c| [c - 0.022, c + 0.022]));
        an.extend(lines.iter().flat_map(|c| [c - 0.02, c + 0.02]));
        ts.sort_by(f32::total_cmp);
        an.sort_by(f32::total_cmp);
        let normal = |t: f32, a: f32| {
            let n = (point(t, a + 0.04) - point(t, a - 0.04)).cross(point((t + 0.05).min(spans), a) - point((t - 0.05).max(0.0), a)).normalize_or(Vec3::Y);
            let s = at(t.clamp(0.0, spans));
            let out = point(t, a) - Vec3::new(s[1], s[2], s[0]);
            if n.dot(out) < 0.0 { -n } else { n }
        };
        for t in ts.windows(2) {
            let tm = (t[0] + t[1]) * 0.5;
            for a in an.windows(2) {
                let am = (a[0] + a[1]) * 0.5;
                let seam = cuts.iter().any(|c| (tm - c).abs() < 0.02) || lines.iter().any(|c| (am - c).abs() < 0.018);
                let c = col(tm / spans, am.sin(), am.cos()) * if seam { 0.22 } else { 1.0 };
                let q = [(t[0], a[0]), (t[0], a[1]), (t[1], a[1]), (t[1], a[0])].map(|(t, a)| self.vert(point(t, a), normal(t, a), Vec2::new(a / TAU, t / spans), c, m));
                self.i.extend([q[0], q[1], q[2], q[0], q[2], q[3]]);
            }
        }
        for (t, nz) in [(0.0, -Vec3::Z), (spans, Vec3::Z)] {
            let s = at(t);
            let c = col(t / spans, 0.0, 0.0) * 0.4;
            let mid = self.vert(Vec3::new(s[1], s[2], s[0]), nz, Vec2::ZERO, c, m);
            for a in an.windows(2) {
                let (p, q) = (self.vert(point(t, a[0]), nz, Vec2::ZERO, c, m), self.vert(point(t, a[1]), nz, Vec2::ZERO, c, m));
                self.i.extend([mid, p, q]);
            }
        }
    }
    /// Lufteinlass: Lippe und dunkler Schacht vor einem stumpfen Rumpfende bei `z`.
    fn mouth(&mut self, c: Vec3, w: f32, h: f32, sq: f32, lip: Vec3, core: Vec3) {
        let seg = 28;
        let p = |k: usize, r: f32, z: f32| {
            let (s, o) = (k as f32 / seg as f32 * TAU).sin_cos();
            let e = 2.0 / sq;
            c + Vec3::new(o.signum() * o.abs().powf(e) * w * r, s.signum() * s.abs().powf(e) * h * r, z)
        };
        for k in 0..seg {
            let j = k + 1;
            self.quad(p(k, 1.0, 0.0), p(j, 1.0, 0.0), p(j, 1.05, 0.1), p(k, 1.05, 0.1), lip, M_PAINT);
            self.quad(p(k, 1.05, 0.1), p(j, 1.05, 0.1), p(j, 0.84, 0.13), p(k, 0.84, 0.13), Vec3::splat(0.35), M_METAL);
            self.quad(p(k, 0.84, 0.13), p(j, 0.84, 0.13), p(j, 0.7, 0.02), p(k, 0.7, 0.02), Vec3::splat(0.03), M_METAL);
            // Verdichterschaufeln, dahinter ein schwaches Glimmen
            let blade = if k % 4 < 2 { Vec3::splat(0.16) } else { Vec3::splat(0.03) };
            self.quad(p(k, 0.7, 0.02), p(j, 0.7, 0.02), p(j, 0.24, 0.02), p(k, 0.24, 0.02), blade, M_METAL);
            self.quad(p(k, 0.24, 0.02), p(j, 0.24, 0.02), p(j, 0.0, 0.06), p(k, 0.0, 0.06), core * 0.35, M_GLOW);
        }
    }
    /// Flügel mit Profil: Wurzel und Spitze jeweils (Vorderkante, Hinterkante). Vorderkante in `trim`,
    /// dahinter die Fläche, eine Fuge und die Ruderklappe, hinten eine Leuchtkante.
    #[allow(clippy::too_many_arguments)]
    fn wing(&mut self, rf: Vec3, rb: Vec3, tf: Vec3, tb: Vec3, thick: f32, col: Vec3, trim: Vec3, edge: Vec3) {
        let up = (rb - rf).cross(tf - rf).normalize_or_zero();
        let up = if up.y.abs() > 0.2 { up * up.y.signum() } else { up * up.x.signum() };
        const CHORD: [(f32, f32); 7] = [(0.0, 0.0), (0.05, 0.55), (0.15, 0.85), (0.4, 1.0), (0.735, 0.62), (0.76, 0.58), (1.0, 0.2)];
        let at = |k: usize, tip: f32, s: f32| {
            let (q, h) = CHORD[k];
            rf.lerp(rb, q).lerp(tf.lerp(tb, q), tip) + up * (thick * h * s * (1.0 - 0.45 * tip))
        };
        for s in [1.0f32, -1.0] {
            for k in 0..CHORD.len() - 1 {
                let base = match k { 0 | 1 => trim, 4 => Vec3::splat(0.03), 5 => col * 0.8, _ => col };
                let c = if s > 0.0 { base } else { base * 0.4 };
                // Der äußere Streifen trägt die Zweitfarbe
                for (a, b, c) in [(0.0, 0.8, c), (0.8, 0.83, c * 0.25), (0.83, 1.0, if k == 4 { c } else { trim * if s > 0.0 { 1.0 } else { 0.4 } })] {
                    let (p, q, r, t) = (at(k, a, s), at(k + 1, a, s), at(k + 1, b, s), at(k, b, s));
                    let n = (q - p).cross(t - p);
                    if n.dot(up * s) > 0.0 { self.quad(p, q, r, t, c, M_PAINT) } else { self.quad(t, r, q, p, c, M_PAINT) }
                }
            }
        }
        // Randbogen schließen
        for k in 0..CHORD.len() - 1 {
            self.quad(at(k, 1.0, 1.0), at(k + 1, 1.0, 1.0), at(k + 1, 1.0, -1.0), at(k, 1.0, -1.0), trim * 0.7, M_PAINT);
        }
        let h = up * thick * 0.24;
        let back = (rb - rf).normalize_or_zero() * 0.015;
        self.quad(rb - h + back, tb - h + back, tb + h + back, rb + h + back, edge, M_GLOW);
    }
    /// Startnummer aus flachen Balken auf einer Fläche: Mitte, Leserichtung, Oben, Zeichenhöhe.
    fn number(&mut self, no: u8, mid: Vec3, along: Vec3, tall: Vec3, size: f32, col: Vec3) {
        // Segmente: oben, oben rechts, unten rechts, unten, unten links, oben links, Mitte
        const ON: [u8; 10] = [0x3f, 0x06, 0x5b, 0x4f, 0x66, 0x6d, 0x7d, 0x07, 0x7f, 0x6f];
        let (x, y) = (along.normalize() * size, tall.normalize() * size);
        for (k, d) in [no / 10, no % 10].into_iter().enumerate() {
            let o = mid + x * (k as f32 * 0.78 - 0.39);
            let mut bar = |x0: f32, y0: f32, x1: f32, y1: f32| {
                let p = |a: f32, b: f32| o + x * (a + b * 0.18) + y * b;
                self.quad(p(x0, y0), p(x1, y0), p(x1, y1), p(x0, y1), col, M_PAINT);
            };
            let (w, h, t) = (0.29, 0.5, 0.075);
            for (s, r) in [(0, (-w, h - 2.0 * t, w, h)), (1, (w - 2.0 * t, 0.0, w, h)), (2, (w - 2.0 * t, -h, w, 0.0)), (3, (-w, -h, w, -h + 2.0 * t)),
                (4, (-w, -h, -w + 2.0 * t, 0.0)), (5, (-w, 0.0, -w + 2.0 * t, h)), (6, (-w, -t, w, t))] {
                if ON[d as usize] >> s & 1 == 1 {
                    let y = (r.1 + r.3) * 0.5;
                    bar(r.0, r.1, r.2, y);
                    bar(r.0, y, r.2, r.3);
                }
            }
        }
    }
    /// Kühlschlitze: dunkle Wanne mit schrägen Lamellen.
    fn slats(&mut self, c: Vec3, half: Vec3, n: usize, col: Vec3) {
        let (x, z) = (Vec3::X * half.x, Vec3::Z * half.z);
        self.quad(c - x - z, c + x - z, c + x + z, c - x + z, Vec3::splat(0.02), M_METAL);
        for k in 0..n {
            let q = c + Vec3::Z * half.z * ((k as f32 + 0.5) / n as f32 * 2.0 - 1.0);
            let d = Vec3::Z * half.z / n as f32 * 0.62;
            self.quad(q - x - d, q + x - d, q + x + d + Vec3::Y * half.y, q - x + d + Vec3::Y * half.y, col * 0.45, M_METAL);
        }
    }
    fn nozzle(&mut self, c: Vec3, r: f32, len: f32, glow: Vec3) {
        let seg = 24;
        let metal = Vec3::splat(0.22);
        // Der glühende Trichter liegt hinter dem Rumpfende, sonst verdeckt es ihn
        let c = c - Vec3::Z * (r * 0.5);
        let p = |k: usize, q: f32, z: f32| {
            let (s, o) = (k as f32 / seg as f32 * TAU).sin_cos();
            c + Vec3::new(o, s, 0.0) * (r * q) + Vec3::Z * z
        };
        for k in 0..seg {
            let j = k + 1;
            // Schubklappen: jede dritte Lücke liegt tiefer
            let (q, dark) = if k % 3 == 2 { (0.98, 0.35) } else { (1.07, 1.0) };
            let tail = -0.1 * r;
            self.quad(p(j, q, tail), p(k, q, tail), p(k, 1.0, len * 0.45), p(j, 1.0, len * 0.45), metal * dark, M_METAL);
            self.quad(p(j, 1.0, len * 0.45), p(k, 1.0, len * 0.45), p(k, 0.88, len), p(j, 0.88, len), metal * 0.7, M_METAL);
            self.quad(p(k, q, tail), p(j, q, tail), p(j, 0.82, 0.0), p(k, 0.82, 0.0), metal * 1.8 * dark, M_METAL);
            self.quad(p(k, 0.82, 0.0), p(j, 0.82, 0.0), p(j, 0.68, r * 0.4), p(k, 0.68, r * 0.4), glow * 0.7, M_GLOW);
            self.quad(p(k, 0.68, r * 0.4), p(j, 0.68, r * 0.4), p(j, 0.3, r * 0.45), p(k, 0.3, r * 0.45), glow * if k % 4 < 2 { 1.1 } else { 0.5 }, M_GLOW);
            self.quad(p(k, 0.3, r * 0.45), p(j, 0.3, r * 0.45), p(j, 0.0, r * 0.3), p(k, 0.0, r * 0.3), glow * 1.7, M_GLOW);
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Shape {
    Needle,
    Manta,
    Twin,
    Wedge,
    Ring,
    Trike,
}
use Shape::*;

pub struct Craft {
    pub no: u8,
    pub name: &'static str,
    pub pilot: &'static str,
    pub shape: Shape,
    pub a: [f32; 3],
    pub b: [f32; 3],
    pub glow: [f32; 3],
    /// Panzerung, Schub, Haftung (0..1)
    pub armor: f32,
    pub boost: f32,
    pub grip: f32,
    pub weight: u16,
    /// Formvarianten
    pub long: f32,
    pub wide: f32,
    pub fin: f32,
}

macro_rules! crafts {
    ($(($no:expr, $n:expr, $p:expr, $s:expr, $a:expr, $b:expr, $g:expr, $ar:expr, $bo:expr, $gr:expr, $w:expr, $l:expr, $wi:expr, $f:expr)),* $(,)?) => {
        pub static CRAFTS: [Craft; 30] = [$(Craft { no: $no, name: $n, pilot: $p, shape: $s, a: $a, b: $b, glow: $g,
            armor: $ar, boost: $bo, grip: $gr, weight: $w, long: $l, wide: $wi, fin: $f }),*];
    };
}
const WARM: [f32; 3] = [1.0, 0.42, 0.12];
const MINT: [f32; 3] = [0.25, 1.0, 0.78];
const AQUA: [f32; 3] = [0.25, 0.7, 1.0];
const ROSE: [f32; 3] = [1.0, 0.28, 0.42];
const GOLD: [f32; 3] = [1.0, 0.75, 0.25];

crafts![
    (1, "White Heron", "Ivy Brandt", Needle, [0.90, 0.88, 0.82], [0.86, 0.20, 0.08], WARM, 0.55, 0.60, 0.70, 1180, 1.0, 1.0, 1.0),
    (2, "Steel Shark", "Viktor Kane", Wedge, [0.16, 0.30, 0.34], [0.92, 0.72, 0.20], GOLD, 0.95, 0.40, 0.35, 2140, 1.0, 1.15, 0.8),
    (3, "Dawn Manta", "Suna Reyes", Manta, [0.95, 0.52, 0.36], [0.98, 0.90, 0.78], ROSE, 0.45, 0.65, 0.75, 1090, 1.0, 1.0, 0.7),
    (4, "Jade Viper", "Jax Quinn", Twin, [0.20, 0.55, 0.50], [0.95, 0.93, 0.85], MINT, 0.50, 0.75, 0.55, 1240, 1.0, 1.0, 1.0),
    (5, "Burning Comet", "Baran Volk", Ring, [0.48, 0.09, 0.07], [0.96, 0.60, 0.12], WARM, 0.60, 0.95, 0.30, 1520, 1.0, 1.0, 1.0),
    (6, "Arctic Trident", "Mara Frost", Trike, [0.12, 0.22, 0.42], [0.75, 0.86, 0.92], AQUA, 0.65, 0.55, 0.60, 1410, 1.0, 1.0, 1.0),
    (7, "Neon Mantis", "Theo Lark", Needle, [0.36, 0.66, 0.22], [0.10, 0.16, 0.12], MINT, 0.20, 0.80, 0.90, 780, 1.12, 0.8, 0.6),
    (8, "Heavy Rhino", "Greta Stone", Wedge, [0.24, 0.24, 0.26], [0.85, 0.24, 0.12], WARM, 1.00, 0.30, 0.40, 2380, 0.9, 1.25, 0.5),
    (9, "Polar Ghost", "Aino Vale", Manta, [0.14, 0.42, 0.52], [0.62, 0.96, 0.84], MINT, 0.40, 0.70, 0.85, 1020, 1.1, 0.95, 1.2),
    (10, "Desert Cobra", "Doc Riley", Twin, [0.80, 0.66, 0.34], [0.30, 0.18, 0.10], GOLD, 0.75, 0.50, 0.50, 1680, 0.95, 1.1, 0.7),
    (11, "Silver Halo", "Zoya Marsh", Ring, [0.88, 0.89, 0.93], [0.16, 0.32, 0.72], AQUA, 0.45, 0.90, 0.50, 1210, 1.1, 0.9, 1.2),
    (12, "Night Scorpion", "Nico Thorne", Trike, [0.10, 0.12, 0.15], [0.96, 0.34, 0.44], ROSE, 0.70, 0.65, 0.40, 1590, 0.92, 1.1, 1.5),
    (13, "Black Raven", "Vera Crow", Needle, [0.07, 0.08, 0.09], [0.86, 0.18, 0.12], ROSE, 0.40, 0.95, 0.50, 1130, 1.05, 1.05, 1.5),
    (14, "Iron Mammoth", "Boss Okoro", Wedge, [0.62, 0.50, 0.34], [0.20, 0.36, 0.28], GOLD, 0.90, 0.55, 0.30, 2020, 0.85, 1.1, 1.0),
    (15, "Crimson Moth", "Rui Mori", Manta, [0.40, 0.12, 0.30], [0.96, 0.80, 0.42], GOLD, 0.35, 0.85, 0.70, 960, 0.95, 1.15, 1.4),
    (16, "Twin Lynx", "Lou & Lee", Twin, [0.92, 0.92, 0.90], [0.92, 0.44, 0.14], AQUA, 0.55, 0.60, 0.75, 1190, 1.1, 0.88, 1.3),
    (17, "Copper Saturn", "Otto Rusk", Ring, [0.74, 0.62, 0.46], [0.24, 0.42, 0.46], WARM, 0.80, 0.60, 0.45, 1760, 0.95, 1.15, 0.6),
    (18, "Yellow Hornet", "Cara Bishop", Trike, [0.95, 0.74, 0.10], [0.08, 0.08, 0.08], GOLD, 0.25, 0.85, 0.80, 840, 1.0, 0.82, 1.1),
    (19, "Blue Marlin", "Joon Seo", Needle, [0.08, 0.48, 0.62], [0.96, 0.50, 0.20], AQUA, 0.45, 0.70, 0.80, 990, 0.95, 0.95, 1.2),
    (20, "Grand Bison", "Mack Dolan", Wedge, [0.94, 0.58, 0.08], [0.18, 0.18, 0.18], WARM, 0.95, 0.45, 0.45, 2290, 1.05, 1.0, 1.3),
    (21, "Silent Puma", "Noor Shade", Manta, [0.24, 0.26, 0.30], [0.90, 0.72, 0.70], ROSE, 0.50, 0.50, 0.95, 1150, 0.92, 0.9, 0.9),
    (22, "Red Jackal", "Rhea Lund", Twin, [0.60, 0.12, 0.14], [0.92, 0.88, 0.80], WARM, 0.65, 0.70, 0.45, 1450, 1.0, 1.2, 0.5),
    (23, "Golden Eclipse", "Sol Aurel", Ring, [0.94, 0.92, 0.84], [0.86, 0.70, 0.30], GOLD, 0.55, 0.75, 0.60, 1300, 0.9, 1.0, 1.5),
    (24, "Deep Kraken", "Captain Moss", Trike, [0.04, 0.20, 0.24], [0.24, 0.80, 0.68], MINT, 0.75, 0.45, 0.65, 1720, 1.1, 1.05, 0.7),
    (25, "Toxic Gecko", "Ximena Rook", Needle, [0.74, 0.86, 0.14], [0.10, 0.20, 0.42], MINT, 0.15, 1.00, 0.65, 720, 1.15, 0.9, 0.9),
    (26, "Storm Coyote", "Rocko Dane", Wedge, [0.46, 0.60, 0.66], [0.94, 0.30, 0.16], AQUA, 0.85, 0.70, 0.20, 1890, 1.1, 0.95, 1.6),
    (27, "Sand Condor", "Yara Dune", Manta, [0.84, 0.70, 0.48], [0.50, 0.20, 0.12], WARM, 0.45, 0.55, 0.90, 1070, 1.05, 1.1, 0.5),
    (28, "Midnight Owl", "Florin Slate", Twin, [0.12, 0.10, 0.12], [0.94, 0.86, 0.62], ROSE, 0.40, 0.80, 0.70, 1060, 1.12, 0.95, 1.6),
    (29, "Green Titan", "Hedda Grim", Ring, [0.34, 0.44, 0.24], [0.90, 0.80, 0.58], MINT, 0.90, 0.40, 0.50, 1980, 1.0, 1.2, 0.8),
    (30, "Final Omen", "Unbekannt", Trike, [0.72, 0.73, 0.76], [0.52, 0.06, 0.10], ROSE, 0.60, 0.80, 0.60, 1370, 1.08, 0.95, 1.3),
];

impl Craft {
    /// Antrieb bei Vollgas ohne Boost, Felder und Windschatten: Zieltempo in m/s und Beschleunigung.
    /// Tuning 0 zieht nach jedem Tempoverlust am schnellsten hoch, 1 hat das höchste Zieltempo.
    pub fn drive(&self, tune: f32) -> [f32; 2] {
        let mass = self.weight as f32 - 1300.0;
        [255.0 + 20.0 * tune - 0.002 * mass, 0.69 - 0.40 * tune - 0.00006 * mass]
    }
    pub fn grade(v: f32) -> &'static str {
        ["E", "D", "C", "B", "A"][((v * 5.0) as usize).min(4)]
    }
}

pub struct CraftMesh {
    pub mesh: Mesh,
    pub nozzles: Vec<(Vec3, f32)>,
}

/// Äußerste Punkte jedes Gleiters, in Scheiben von hinten nach vorn: (Mitte z, Punkte).
pub fn outlines() -> &'static [Vec<(f32, Vec<Vec3>)>] {
    static O: std::sync::OnceLock<Vec<Vec<(f32, Vec<Vec3>)>>> = std::sync::OnceLock::new();
    O.get_or_init(|| CRAFTS.iter().map(outline).collect())
}

fn outline(c: &Craft) -> Vec<(f32, Vec<Vec3>)> {
    const CUTS: usize = 12;
    const DIRS: usize = 32;
    let v: Vec<Vec3> = build(c).mesh.v.iter().map(|v| Vec3::from(v.p)).collect();
    let (lo, hi) = v.iter().fold((f32::MAX, f32::MIN), |(l, h), p| (l.min(p.z), h.max(p.z)));
    let w = (hi - lo) / CUTS as f32;
    (0..CUTS)
        .filter_map(|k| {
            let z = lo + w * k as f32;
            let cut: Vec<Vec3> = v.iter().copied().filter(|p| p.z >= z - 0.01 && p.z <= z + w + 0.01).collect();
            let mut far: Vec<Vec3> = vec![];
            for d in 0..DIRS {
                let (s, c) = (d as f32 / DIRS as f32 * TAU).sin_cos();
                let p = *cut.iter().max_by(|a, b| (a.x * c + a.y * s).total_cmp(&(b.x * c + b.y * s)))?;
                if !far.contains(&p) {
                    far.push(p);
                }
            }
            Some((z + w * 0.5, far))
        })
        .collect()
}

/// Startnummer flach auf einer Fläche mit Normale `n`, Oberkante Richtung `up`, von außen lesbar.
fn plate(m: &mut Mesh, no: u8, mid: Vec3, n: Vec3, up: Vec3, size: f32, col: Vec3) {
    let n = n.normalize();
    // Das Spiel setzt Modelle mit x nach rechts und z nach vorn ein, also gespiegelt. Hier schon ausgleichen.
    m.number(no, mid + n * 0.014, n.cross(up), up, size, col);
}

/// Startnummer auf einer gewölbten Oberseite: jede Ecke liegt knapp über der höchsten Fläche darunter.
fn drape(m: &mut Mesh, no: u8, mid: Vec3, size: f32, col: Vec3) {
    let (first, tris) = (m.v.len(), m.i.len());
    plate(m, no, mid, Vec3::Y, Vec3::Z, size, col);
    for k in first..m.v.len() {
        let p = Vec3::from(m.v[k].p);
        let top = m.i[..tris].chunks(3).filter_map(|t| {
            let [a, b, c] = [t[0], t[1], t[2]].map(|i| Vec3::from(m.v[i as usize].p));
            let d = (b.x - a.x) * (c.z - a.z) - (b.z - a.z) * (c.x - a.x);
            let u = ((p.x - a.x) * (c.z - a.z) - (p.z - a.z) * (c.x - a.x)) / d;
            let v = ((b.x - a.x) * (p.z - a.z) - (b.z - a.z) * (p.x - a.x)) / d;
            (d.abs() > 1e-9 && u >= -1e-4 && v >= -1e-4 && u + v <= 1.0001).then(|| a.y + (b.y - a.y) * u + (c.y - a.y) * v)
        });
        if let Some(y) = top.reduce(f32::max) {
            m.v[k].p[1] = y + 0.018;
        }
    }
}

/// Lokale Achsen: x rechts, y oben, z vorn. Länge rund 7 m.
/// Sechs Grundformen mal fünf Ausstattungen: Kein Gleiter ist nur eine Umfärbung eines anderen.
pub fn build(c: &Craft) -> CraftMesh {
    let mut m = Mesh::default();
    let (a, b): (Vec3, Vec3) = (c.a.into(), c.b.into());
    let glow = Vec3::from(c.glow) * 3.0;
    let dark = Vec3::splat(0.07);
    let steel = Vec3::splat(0.3);
    let (l, w, f) = (c.long, c.wide, c.fin);
    let kit = (c.no - 1) / 6;
    let mut noz: Vec<(Vec3, f32)> = vec![];
    // Startnummer hebt sich immer vom Untergrund ab
    let ink = |on: Vec3| if on.dot(Vec3::new(0.3, 0.6, 0.1)) > 0.28 { Vec3::splat(0.03) } else { Vec3::splat(0.92) };
    // Lackierung je Ausstattung, dunkler Bauch bei allen
    let paint = move |q: f32, up: f32, side: f32| {
        let band = |x: f32, y: f32| (x..y).contains(&q);
        let trim = match kit {
            0 => band(0.16, 0.24) || band(0.27, 0.295) || up > 0.93 && q > 0.35,
            1 => q > 0.7 || band(0.62, 0.66) || band(0.06, 0.12),
            2 => band(0.12, 0.66) && up > -0.1 && (q * 6.5 + side.abs() * 0.9).fract() < 0.34,
            3 => up < 0.3 && q > 0.06 || q > 0.9,
            _ => (0.15..0.6).contains(&side) && up > 0.0 || q < 0.12,
        };
        if up < -0.5 { dark } else if trim { b } else { a }
    };
    // Nebenrümpfe in umgekehrter Farbfolge
    let pod_paint = move |q: f32, up: f32, _: f32| if up < -0.5 { dark } else if q > 0.78 || (0.3..0.36).contains(&q) { a } else { b };
    const HULL: [f32; 4] = [0.13, 0.36, 0.58, 0.8];
    const POD: [f32; 2] = [0.25, 0.62];
    let v = |x: f32, y: f32, z: f32| Vec3::new(x * w, y, z * l);
    let canopy = |m: &mut Mesh, y: f32, z: f32, len: f32, wd: f32, h: f32| {
        let st = [
            [(z - len) * l, 0., y, 0.05, 0.05, 0.05],
            [(z - len * 0.4) * l, 0., y, wd * 0.9, h * 0.9, 0.05],
            [(z + len * 0.25) * l, 0., y, wd, h, 0.05],
            [(z + len) * l, 0., y - 0.06, 0.05, 0.04, 0.04],
        ];
        m.loft(&st, 2.0, 20, M_GLASS, &[], |_, _, _| Vec3::new(0.02, 0.03, 0.035));
        // Rahmen: umlaufender Sockel und zwei Bügel
        let base = st.map(|s| [s[0], 0., s[2] - 0.03, s[3] * 1.16 + 0.03, s[4] * 0.3 + 0.02, s[5]]);
        m.loft(&base, 2.4, 20, M_PAINT, &[], move |_, up, _| if up > 0.2 { b * 0.55 } else { dark });
        for s in [st[1], st[2]] {
            for k in 0..14 {
                let p = |k: usize, r: f32, dz: f32| {
                    let (y, x) = (k as f32 / 14.0 * TAU * 0.5).sin_cos();
                    Vec3::new(x * s[3] * r, s[2] + y * s[4] * r, s[0] + dz)
                };
                m.quad(p(k, 1.045, -0.035), p(k + 1, 1.045, -0.035), p(k + 1, 1.045, 0.035), p(k, 1.045, 0.035), steel, M_METAL);
            }
        }
    };
    // Schmale Heckflosse mit Startnummer auf beiden Seiten
    let fin = |m: &mut Mesh, rf: Vec3, rb: Vec3, tf: Vec3, tb: Vec3, thick: f32, col: Vec3, trim: Vec3| {
        m.wing(rf, rb, tf, tb, thick, col, trim, glow);
        let mid = rf.lerp(rb, 0.46).lerp(tf.lerp(tb, 0.46), 0.42);
        let up = (tf.lerp(tb, 0.5) - rf.lerp(rb, 0.5)).normalize();
        let n = (rb - rf).cross(tf - rf).normalize();
        let size = ((tf - rf).dot(Vec3::Y) * 0.5).clamp(0.16, 0.42);
        for s in [1.0f32, -1.0] {
            plate(m, c.no, mid + n * s * thick, n * s, (up - Vec3::Z * up.z).normalize_or(Vec3::Y), size, ink(col));
        }
    };
    // Ankerpunkte der Ausstattung: Bug (x, y, z) und Rücken (y, vorn, hinten)
    let (bow, back);
    match c.shape {
        Needle => {
            m.loft(&[[-2.9 * l, 0., 0.45, 0.62 * w, 0.42, 0.32], [-1.6 * l, 0., 0.5, 0.78 * w, 0.56, 0.36], [0.2 * l, 0., 0.45, 0.62 * w, 0.46, 0.3],
                [2.4 * l, 0., 0.34, 0.34 * w, 0.22, 0.18], [4.1 * l, 0., 0.26, 0.05, 0.04, 0.04]], 2.6, 28, M_PAINT, &HULL, paint);
            for s in [-1.0f32, 1.0] {
                m.loft(&[[-3.2 * l, s * 1.55 * w, 0.32, 0.36, 0.34, 0.26], [-1.4 * l, s * 1.6 * w, 0.32, 0.42, 0.4, 0.28],
                    [0.2 * l, s * 1.55 * w, 0.32, 0.38, 0.35, 0.26], [1.15 * l, s * 1.5 * w, 0.32, 0.3, 0.27, 0.22]], 2.8, 22, M_PAINT, &POD, pod_paint);
                m.mouth(Vec3::new(s * 1.5 * w, 0.345, 1.15 * l), 0.3, 0.245, 2.8, b, glow);
                m.wing(v(s * 0.4, 0.42, 0.9), v(s * 0.4, 0.45, -2.2), v(s * 1.6, 0.34, -0.5), v(s * 1.6, 0.34, -2.4), 0.09, a, b, glow * 0.5);
                fin(&mut m, v(s * 1.7, 0.55, -1.3), v(s * 1.7, 0.55, -3.0), v(s * 2.1, 0.6 + 0.85 * f, -2.6), v(s * 2.1, 0.6 + 0.85 * f, -3.4), 0.07, b, a);
                noz.push((v(s * 1.55, 0.34, -3.22), 0.29));
            }
            noz.push((v(0., 0.48, -2.92), 0.36));
            m.slats(v(0.0, 1.04, -1.75), Vec3::new(0.2, 0.05, 0.42), 5, steel);
            canopy(&mut m, 0.82, -0.1, 1.35, 0.36, 0.36);
            (bow, back) = ([0.3, 0.36, 2.5], [1.0, -1.1, -2.7]);
        }
        Manta => {
            m.loft(&[[-2.5 * l, 0., 0.42, 0.9 * w, 0.3, 0.24], [-0.9 * l, 0., 0.46, 1.25 * w, 0.46, 0.28], [1.2 * l, 0., 0.4, 0.95 * w, 0.36, 0.22],
                [2.7 * l, 0., 0.32, 0.5 * w, 0.18, 0.12], [3.2 * l, 0., 0.3, 0.1, 0.04, 0.04]], 2.2, 32, M_PAINT, &HULL, paint);
            for s in [-1.0f32, 1.0] {
                let (rf, rb, tf, tb) = (v(s * 0.7, 0.44, 2.0), v(s * 0.8, 0.46, -2.0), v(s * 2.0, 0.34, 0.5), v(s * 2.0, 0.36, -2.3));
                m.wing(rf, rb, tf, tb, 0.16, a, b, glow * 0.6);
                m.wing(v(s * 2.0, 0.34, 0.5), v(s * 2.0, 0.36, -2.3), v(s * 2.55, 0.05, -1.3), v(s * 2.55, 0.1, -3.0), 0.1, b, a, glow);
                drape(&mut m, c.no, v(s * 1.62, 0.5, -0.5), 0.5, ink(a));
                fin(&mut m, v(s * 0.95, 0.6, -1.2), v(s * 0.95, 0.6, -2.6), v(s * 1.25, 0.7 + 0.8 * f, -2.4), v(s * 1.25, 0.7 + 0.8 * f, -3.2), 0.07, b, a);
                m.wing(v(s * 0.3, 0.34, 2.75), v(s * 0.45, 0.34, 2.1), v(s * 1.05, 0.2, 3.5), v(s * 1.05, 0.2, 3.0), 0.06, b, a, glow * 0.4);
                // Einlässe in der Flügelwurzel
                m.loft(&[[-1.6 * l, s * 0.95 * w, 0.6, 0.12, 0.05, 0.12], [-0.2 * l, s * 1.0 * w, 0.6, 0.24, 0.17, 0.2], [0.75 * l, s * 0.98 * w, 0.58, 0.24, 0.15, 0.17]],
                    3.4, 18, M_PAINT, &[0.5], move |q, _, _| if q > 0.8 { b } else { a });
                m.mouth(Vec3::new(s * 0.98 * w, 0.57, 0.75 * l), 0.24, 0.16, 3.4, b, glow);
                noz.push((v(s * 0.52, 0.44, -2.55), 0.33));
            }
            m.slats(v(0.0, 0.93, -1.2), Vec3::new(0.3, 0.05, 0.4), 5, steel);
            canopy(&mut m, 0.76, 0.5, 1.3, 0.46, 0.34);
            (bow, back) = ([0.45, 0.33, 2.55], [0.86, -0.75, -2.3]);
        }
        Twin => {
            for s in [-1.0f32, 1.0] {
                m.loft(&[[-3.0 * l, s * 1.25 * w, 0.42, 0.46, 0.42, 0.32], [-1.4 * l, s * 1.3 * w, 0.44, 0.56, 0.5, 0.36],
                    [1.0 * l, s * 1.2 * w, 0.38, 0.42, 0.36, 0.26], [3.5 * l, s * 1.05 * w, 0.26, 0.05, 0.05, 0.05]], 3.2, 26, M_PAINT, &HULL, paint);
                m.wing(v(s * 1.6, 0.4, -0.2), v(s * 1.6, 0.4, -2.4), v(s * 2.4, 0.22, -1.6), v(s * 2.4, 0.22, -3.0), 0.09, b, a, glow);
                fin(&mut m, v(s * 1.25, 0.8, -1.5), v(s * 1.25, 0.8, -2.8), v(s * 1.05, 0.9 + 0.8 * f, -2.5), v(s * 1.05, 0.9 + 0.8 * f, -3.2), 0.07, b, a);
                m.wing(v(s * 0.4, 0.5, 0.7), v(s * 0.4, 0.5, -1.2), v(s * 1.1, 0.46, 0.2), v(s * 1.1, 0.46, -1.7), 0.09, a * 0.7, b, glow * 0.3);
                m.slats(v(s * 1.28, 0.95, -0.7), Vec3::new(0.16, 0.05, 0.5), 6, steel);
                noz.push((v(s * 1.25, 0.44, -3.04), 0.39));
            }
            m.wing(v(-1.05, 0.9 + 0.8 * f, -2.5), v(-1.05, 0.9 + 0.8 * f, -3.2), v(1.05, 0.9 + 0.8 * f, -2.5), v(1.05, 0.9 + 0.8 * f, -3.2), 0.07, a, b, glow);
            m.loft(&[[-2.0 * l, 0., 0.5, 0.5 * w, 0.3, 0.25], [-0.6 * l, 0., 0.52, 0.9 * w, 0.4, 0.28], [0.9 * l, 0., 0.46, 0.66 * w, 0.3, 0.2],
                [2.0 * l, 0., 0.38, 0.1, 0.05, 0.05]], 2.4, 24, M_PAINT, &POD, move |q, up, _| if up < -0.4 { dark } else if (0.3..0.36).contains(&q) || q > 0.86 { a } else { b });
            canopy(&mut m, 0.8, -0.1, 1.1, 0.4, 0.36);
            (bow, back) = ([0.3, 0.42, 1.3], [0.84, -0.9, -1.9]);
        }
        Wedge => {
            m.loft(&[[-2.6 * l, 0., 0.5, 1.35 * w, 0.62, 0.36], [-1.0 * l, 0., 0.5, 1.5 * w, 0.66, 0.38], [0.9 * l, 0., 0.42, 1.25 * w, 0.42, 0.3],
                [2.6 * l, 0., 0.32, 1.35 * w, 0.18, 0.18], [3.1 * l, 0., 0.28, 1.3 * w, 0.07, 0.08]], 5.0, 32, M_PAINT, &HULL, paint);
            drape(&mut m, c.no, v(0.0, 0.7, 1.62), 0.95, ink(if matches!(kit, 0 | 1) { b } else { a }));
            for s in [-1.0f32, 1.0] {
                // Vordere Schwebekufen, geformt statt gekantet, mit Lichtleiste
                m.loft(&[[1.05 * l, s * 1.72 * w, 0.36, 0.16, 0.14, 0.12], [1.6 * l, s * 1.77 * w, 0.4, 0.33, 0.3, 0.24], [2.4 * l, s * 1.78 * w, 0.38, 0.33, 0.27, 0.24],
                    [3.0 * l, s * 1.74 * w, 0.32, 0.24, 0.12, 0.14]], 3.6, 22, M_PAINT, &[0.36, 0.66], move |q, up, _| if up < -0.5 { dark } else if (0.36..0.66).contains(&q) { a } else { b });
                m.boxed(v(s * 1.74, 0.33, 3.0), v(0.18, 0.035, 0.03), glow, M_GLOW);
                m.wing(v(s * 1.1, 0.42, 2.3), v(s * 1.1, 0.42, 1.3), v(s * 1.6, 0.4, 2.35), v(s * 1.6, 0.4, 1.5), 0.08, dark * 2.0, b, glow * 0.2);
                // Seitenkästen mit Einlass
                m.loft(&[[-2.64 * l, s * 1.72 * w, 0.46, 0.3 * w, 0.32, 0.32], [-1.6 * l, s * 1.76 * w, 0.46, 0.4 * w, 0.42, 0.34], [-0.4 * l, s * 1.74 * w, 0.46, 0.38 * w, 0.38, 0.33],
                    [0.15 * l, s * 1.7 * w, 0.46, 0.34 * w, 0.32, 0.3]], 4.2, 24, M_PAINT, &POD, move |q, up, _| if up < -0.6 { dark } else if q > 0.86 || up > 0.9 && q < 0.7 { b } else { a * 0.72 });
                m.mouth(Vec3::new(s * 1.7 * w, 0.47, 0.15 * l), 0.34 * w, 0.31, 4.2, b, glow);
                m.boxed(v(s * 1.76, 0.875, -1.5), v(0.05, 0.015, 0.75), glow * 0.5, M_GLOW);
                m.slats(v(s * 0.72, 1.17, -1.45), Vec3::new(0.3, 0.06, 0.5), 6, steel);
                fin(&mut m, v(s * 1.1, 1.0, -1.3), v(s * 1.1, 1.0, -2.6), v(s * 1.3, 1.1 + 0.6 * f, -2.1), v(s * 1.3, 1.1 + 0.6 * f, -3.0), 0.1, b, a);
                noz.push((v(s * 0.72, 0.55, -2.66), 0.46));
                noz.push((v(s * 1.72, 0.45, -2.68), 0.27));
            }
            canopy(&mut m, 0.98, -0.4, 1.0, 0.5, 0.3);
            (bow, back) = ([1.05, 0.44, 2.7], [1.14, -1.2, -2.5]);
        }
        Ring => {
            m.loft(&[[-2.6 * l, 0., 0.62, 0.6 * w, 0.5, 0.42], [-1.0 * l, 0., 0.62, 0.72 * w, 0.52, 0.42], [1.2 * l, 0., 0.5, 0.52 * w, 0.36, 0.3],
                [3.5 * l, 0., 0.32, 0.06, 0.05, 0.05]], 2.2, 28, M_PAINT, &HULL, paint);
            // Ringflügel am Heck mit profiliertem Querschnitt und Fugen
            let (seg, rx, ry) = (60, 1.95 * w, 0.95 + 0.25 * f);
            const CUT: [(f32, f32); 7] = [(0.94, -1.02), (1.0, -1.12), (1.045, -1.5), (1.035, -2.1), (1.03, -2.13), (1.02, -2.6), (0.95, -2.62)];
            for j in 0..seg {
                let p = |k: usize, r: f32, z: f32| {
                    let t = k as f32 / seg as f32 * TAU;
                    Vec3::new(t.cos() * rx * r, 0.72 + t.sin() * ry * r - if t.sin() < 0.0 { t.sin() * ry * 0.54 } else { 0.0 }, z * l)
                };
                let block = j * 10 / seg;
                let col = match kit { 0 => j % 15 < 3, 1 => block % 2 == 0, 2 => (j + 2) % 6 < 2, 3 => !(8..22).contains(&j), _ => (12..18).contains(&j) || j > 48 };
                let col = if col { b } else { a };
                for k in 0..CUT.len() - 1 {
                    let c = match k { 0 => b, 3 => dark * 0.4, 4 => col * 0.8, _ if j % 15 == 0 => col * 0.3, _ => col };
                    m.quad(p(j, CUT[k].0, CUT[k].1), p(j + 1, CUT[k].0, CUT[k].1), p(j + 1, CUT[k + 1].0, CUT[k + 1].1), p(j, CUT[k + 1].0, CUT[k + 1].1), c, M_PAINT);
                }
                m.quad(p(j, 0.94, -1.02), p(j + 1, 0.94, -1.02), p(j + 1, 0.92, -2.62), p(j, 0.92, -2.62), dark, M_METAL);
                m.quad(p(j, 0.95, -2.62), p(j, 0.92, -2.62), p(j + 1, 0.92, -2.62), p(j + 1, 0.95, -2.62), glow, M_GLOW);
            }
            for s in [-1.0f32, 1.0] {
                m.wing(v(s * 0.5, 0.6, -0.4), v(s * 0.5, 0.6, -2.3), v(s * 1.85, 0.7, -1.3), v(s * 1.85, 0.7, -2.4), 0.1, b, a, glow * 0.4);
                m.wing(v(s * 0.25, 0.4, 2.6), v(s * 0.4, 0.42, 1.6), v(s * 1.3, 0.28, 2.0), v(s * 1.3, 0.28, 1.5), 0.06, b, a, glow * 0.4);
                plate(&mut m, c.no, Vec3::new(s * rx * 1.045, 0.86, -1.62 * l), Vec3::X * s, Vec3::Y, 0.46, ink(if matches!(kit, 0 | 1 | 3) { b } else { a }));
                m.loft(&[[-0.9 * l, s * 0.7 * w, 0.62, 0.1, 0.12, 0.12], [0.1 * l, s * 0.66 * w, 0.58, 0.19, 0.2, 0.18], [0.75 * l, s * 0.6 * w, 0.55, 0.17, 0.17, 0.16]],
                    3.0, 18, M_PAINT, &[0.5], move |q, _, _| if q > 0.8 { a } else { b });
                m.mouth(Vec3::new(s * 0.6 * w, 0.555, 0.75 * l), 0.17, 0.165, 3.0, b, glow);
            }
            noz.push((v(0., 0.64, -2.65), 0.5));
            canopy(&mut m, 0.92, 0.3, 1.25, 0.38, 0.34);
            (bow, back) = ([0.2, 0.4, 2.7], [1.1, -0.6, -1.9]);
        }
        Trike => {
            m.loft(&[[-1.9 * l, 0., 0.55, 0.7 * w, 0.42, 0.32], [-0.5 * l, 0., 0.55, 0.85 * w, 0.48, 0.34], [1.3 * l, 0., 0.42, 0.5 * w, 0.3, 0.24],
                [3.3 * l, 0., 0.28, 0.24 * w, 0.14, 0.12], [3.8 * l, 0., 0.26, 0.04, 0.03, 0.03]], 2.8, 28, M_PAINT, &HULL, paint);
            for s in [-1.0f32, 1.0] {
                m.wing(v(s * 0.5, 0.6, 0.2), v(s * 0.6, 0.6, -1.5), v(s * 1.75, 0.45, -1.4), v(s * 1.75, 0.45, -2.5), 0.12, a, b, glow * 0.4);
                m.loft(&[[-3.1 * l, s * 1.85 * w, 0.42, 0.42, 0.44, 0.3], [-2.0 * l, s * 1.9 * w, 0.42, 0.52, 0.52, 0.34],
                    [-0.9 * l, s * 1.88 * w, 0.4, 0.42, 0.42, 0.29], [-0.25 * l, s * 1.85 * w, 0.38, 0.33, 0.32, 0.24]], 2.6, 24, M_PAINT, &POD, pod_paint);
                m.mouth(Vec3::new(s * 1.85 * w, 0.42, -0.25 * l), 0.33, 0.28, 2.6, b, glow);
                fin(&mut m, v(s * 1.9, 0.75, -1.8), v(s * 1.9, 0.8, -2.8), v(s * 2.05, 0.85 + 0.7 * f, -2.6), v(s * 2.05, 0.85 + 0.7 * f, -3.3), 0.07, b, a);
                noz.push((v(s * 1.85, 0.44, -3.14), 0.36));
            }
            m.wing(v(0.0, 0.9, -0.9), v(0.0, 0.9, -1.9), v(0.02, 1.0 + 0.6 * f, -1.8), v(0.02, 1.0 + 0.6 * f, -2.5), 0.07, b, a, glow);
            m.slats(v(0.0, 0.78, 1.25), Vec3::new(0.2, 0.05, 0.3), 4, steel);
            noz.push((v(0., 0.56, -1.95), 0.32));
            canopy(&mut m, 0.92, 0.1, 1.15, 0.42, 0.32);
            (bow, back) = ([0.28, 0.32, 2.6], [0.98, -0.55, -1.6]);
        }
    }
    let [bx, by, bz] = bow;
    let [ry, r0, r1] = back;
    match kit {
        // Antennen
        0 => {
            for s in [-1.0f32, 1.0] {
                m.wing(v(s * 0.16, ry - 0.06, r0 - 0.5), v(s * 0.16, ry - 0.06, r0 - 0.62), v(s * 0.24, ry + 0.5, r0 - 1.1), v(s * 0.24, ry + 0.5, r0 - 1.14), 0.015, steel, steel, glow * 0.6);
            }
        }
        // Entenflügel am Bug
        1 => {
            for s in [-1.0f32, 1.0] {
                m.wing(v(s * bx * 0.7, by, bz), v(s * bx * 0.9, by, bz - 0.75), v(s * (bx + 0.85), by + 0.16, bz - 0.55), v(s * (bx + 0.85), by + 0.16, bz - 1.0), 0.06, b, a, glow * 0.5);
                m.wing(v(s * (bx + 0.85), by + 0.16, bz - 0.55), v(s * (bx + 0.85), by + 0.16, bz - 1.0), v(s * (bx + 0.95), by + 0.42, bz - 0.8), v(s * (bx + 0.95), by + 0.42, bz - 1.15), 0.04, a, b, glow * 0.5);
            }
        }
        // Rückensegel
        2 => m.wing(v(0.0, ry - 0.1, r0), v(0.0, ry - 0.1, r1), v(0.02, ry + 0.62, r1 + 0.42), v(0.02, ry + 0.5, r1 - 0.35), 0.09, a, b, glow),
        // Hutze mit Einlass und Seitenschweller
        3 => {
            m.loft(&[[r1 * l, 0., ry - 0.1, 0.1, 0.06, 0.1], [(r0 + r1) * 0.5 * l, 0., ry, 0.26, 0.2, 0.2], [(r0 + 0.1) * l, 0., ry + 0.06, 0.27, 0.19, 0.2]], 3.2, 20, M_PAINT, &[0.5],
                move |q, _, _| if q > 0.75 { b } else { a });
            m.mouth(Vec3::new(0.0, ry + 0.055, (r0 + 0.1) * l), 0.27, 0.195, 3.2, b, glow);
            for s in [-1.0f32, 1.0] {
                m.wing(v(s * bx * 0.8, by - 0.05, bz - 0.4), v(s * bx, by - 0.02, bz - 2.0), v(s * (bx + 0.3), by - 0.1, bz - 1.1), v(s * (bx + 0.34), by - 0.08, bz - 2.1), 0.04, b, b, glow * 0.6);
            }
        }
        // Doppelspitze und Querruder im Heck
        _ => {
            for s in [-1.0f32, 1.0] {
                m.loft(&[[(bz - 1.4) * l, s * bx * w, by, 0.07, 0.06, 0.06], [(bz - 0.4) * l, s * (bx + 0.14) * w, by + 0.02, 0.12, 0.1, 0.09], [(bz + 0.75) * l, s * (bx + 0.1) * w, by - 0.04, 0.02, 0.02, 0.02]],
                    2.4, 14, M_PAINT, &[0.4], move |q, _, _| if q > 0.55 { b } else { a });
                m.wing(v(0.0, ry + 0.42, r1 + 0.25), v(0.0, ry + 0.42, r1 - 0.25), v(s * 0.75, ry + 0.34, r1 + 0.05), v(s * 0.75, ry + 0.34, r1 - 0.35), 0.05, a, b, glow);
            }
            m.wing(v(0.0, ry - 0.1, r1 + 0.55), v(0.0, ry - 0.1, r1), v(0.02, ry + 0.42, r1 + 0.22), v(0.02, ry + 0.42, r1 - 0.2), 0.07, b, a, glow * 0.4);
        }
    }
    for &(p, r) in &noz {
        m.nozzle(p, r, 0.7, glow);
    }
    // Schwebefeld: Leuchtstreifen und vier Hubteller unter dem Rumpf
    for s in [-1.0f32, 1.0] {
        m.quad(v(s * 0.5 - 0.06, 0.09, -1.6), v(s * 0.5 + 0.06, 0.09, -1.6), v(s * 0.5 + 0.06, 0.09, 1.4), v(s * 0.5 - 0.06, 0.09, 1.4), glow * 0.35, M_GLOW);
        for z in [-1.7f32, 0.2] {
            for k in 0..16 {
                let p = |k: usize, r: f32, y: f32| {
                    let (sn, cs) = (k as f32 / 16.0 * TAU).sin_cos();
                    v(s * 0.5, y, z) + Vec3::new(cs * r, 0.0, sn * r)
                };
                m.quad(p(k, 0.27, 0.2), p(k + 1, 0.27, 0.2), p(k + 1, 0.23, 0.085), p(k, 0.23, 0.085), steel, M_METAL);
                m.quad(p(k, 0.23, 0.085), p(k + 1, 0.23, 0.085), p(k + 1, 0.0, 0.12), p(k, 0.0, 0.12), glow * 0.6, M_GLOW);
            }
        }
    }
    CraftMesh { mesh: m, nozzles: noz }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Jeder Gleiter schwebt frei, bleibt in den gewohnten Maßen und hat eine eigene Form.
    #[test]
    fn every_craft_is_sound_and_distinct() {
        let mut shapes = vec![];
        for c in &CRAFTS {
            let m = build(c).mesh;
            assert!(m.v.iter().all(|v| v.p.iter().chain(&v.n).chain(&v.c).all(|x| x.is_finite())), "{}", c.name);
            let (lo, hi) = m.v.iter().fold((Vec3::MAX, Vec3::MIN), |a, v| (a.0.min(v.p.into()), a.1.max(v.p.into())));
            assert!(lo.y > 0.0 && hi.y < 2.6 && hi.x < 3.3 && hi.z < 4.8 && lo.z > -4.1, "{} {lo} {hi}", c.name);
            assert!((lo.x + hi.x).abs() < 0.1, "{} steht schief", c.name);
            assert!(m.i.len() / 3 < 13_000, "{} hat {} Dreiecke", c.name, m.i.len() / 3);
            shapes.push((c.shape as u8, m.i.len()));
        }
        // Innerhalb einer Grundform unterscheiden sich die Ausstattungen
        shapes.sort_unstable();
        shapes.dedup();
        assert_eq!(shapes.len(), CRAFTS.len());
    }
}
