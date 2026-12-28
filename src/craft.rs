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
    /// `sq` = Exponent des Querschnitts (2 rund, größer = kantiger).
    fn loft(&mut self, st: &[[f32; 6]], sq: f32, seg: usize, m: f32, col: impl Fn(f32, f32) -> Vec3) {
        let base = self.v.len() as u32;
        let ring = |s: &[f32; 6], j: usize| {
            let a = j as f32 / seg as f32 * TAU;
            let (sa, ca) = a.sin_cos();
            let e = 2.0 / sq;
            let x = ca.signum() * ca.abs().powf(e) * s[3];
            let y = sa.signum() * sa.abs().powf(e) * if sa > 0.0 { s[4] } else { s[5] };
            Vec3::new(s[1] + x, s[2] + y, s[0])
        };
        // Spanten weich verfeinern
        let mut fine = vec![];
        for i in 0..st.len() - 1 {
            let g = |k: i32| st[(i as i32 + k).clamp(0, st.len() as i32 - 1) as usize];
            let (a, b, c, d) = (g(-1), g(0), g(1), g(2));
            for q in 0..5 {
                let t = q as f32 / 5.0;
                let mut o = [0.0; 6];
                for k in 0..6 {
                    let (m0, m1) = ((c[k] - a[k]) * 0.4, (d[k] - b[k]) * 0.4);
                    let (t2, t3) = (t * t, t * t * t);
                    o[k] = (2.0 * t3 - 3.0 * t2 + 1.0) * b[k] + (t3 - 2.0 * t2 + t) * m0 + (3.0 * t2 - 2.0 * t3) * c[k] + (t3 - t2) * m1;
                }
                o[3] = o[3].max(0.01);
                o[4] = o[4].max(0.01);
                o[5] = o[5].max(0.01);
                fine.push(o);
            }
        }
        fine.push(st[st.len() - 1]);
        let n = fine.len();
        for i in 0..n {
            for j in 0..=seg {
                let p = ring(&fine[i], j);
                let du = ring(&fine[i], (j + 1) % seg) - ring(&fine[i], (j + seg - 1) % seg);
                let dv = ring(&fine[(i + 1).min(n - 1)], j) - ring(&fine[i.saturating_sub(1)], j);
                let mut nn = du.cross(dv).normalize_or_zero();
                let out = p - Vec3::new(fine[i][1], fine[i][2], p.z);
                if nn.dot(out) < 0.0 {
                    nn = -nn;
                }
                let up = (j as f32 / seg as f32 * TAU).sin();
                self.vert(p, nn, Vec2::new(j as f32 / seg as f32, i as f32 / n as f32), col(i as f32 / (n - 1) as f32, up), m);
            }
        }
        let w = seg as u32 + 1;
        for i in 0..n as u32 - 1 {
            for j in 0..seg as u32 {
                let a = base + i * w + j;
                self.i.extend([a, a + 1, a + w + 1, a, a + w + 1, a + w]);
            }
        }
        for (i, flip) in [(0, true), (n - 1, false)] {
            let nz = if flip { -Vec3::Z } else { Vec3::Z };
            let c = self.vert(Vec3::new(fine[i][1], fine[i][2], fine[i][0]), nz, Vec2::ZERO, col(i as f32 / n as f32, 0.0) * 0.4, m);
            let first = self.v.len() as u32;
            for j in 0..=seg {
                self.vert(ring(&fine[i], j), nz, Vec2::ZERO, col(i as f32 / n as f32, 0.0) * 0.4, m);
            }
            for j in 0..seg as u32 {
                self.i.extend([c, first + j, first + j + 1]);
            }
        }
    }
    /// Flügel als Platte mit Profil: Wurzel und Spitze jeweils (Vorderkante, Hinterkante).
    fn wing(&mut self, rf: Vec3, rb: Vec3, tf: Vec3, tb: Vec3, thick: f32, col: Vec3, edge: Vec3) {
        let up = (rb - rf).cross(tf - rf).normalize_or_zero();
        let up = if up.y.abs() > 0.2 { up * up.y.signum() } else { up * up.x.signum() };
        let (rm, tm) = (rf.lerp(rb, 0.4), tf.lerp(tb, 0.4));
        for s in [1.0f32, -1.0] {
            let h = up * thick * s;
            let c = if s > 0.0 { col } else { col * 0.35 };
            let quad = |m: &mut Mesh, a: Vec3, b: Vec3, cc: Vec3, d: Vec3, col: Vec3, mat: f32| {
                let n = (b - a).cross(d - a);
                if n.dot(up * s) > 0.0 { m.quad(a, b, cc, d, col, mat) } else { m.quad(d, cc, b, a, col, mat) }
            };
            quad(self, rf, tf, tm + h * 0.5, rm + h, c, M_PAINT);
            quad(self, rm + h, tm + h * 0.5, tb + h * 0.12, rb + h * 0.25, c, M_PAINT);
        }
        // Leuchtkante hinten
        let h = up * thick * 0.25;
        self.quad(rb - h, tb - h, tb + h, rb + h, edge, M_GLOW);
        self.quad(tb - h, rb - h, rb + h, tb + h, edge, M_GLOW);
    }
    fn nozzle(&mut self, c: Vec3, r: f32, len: f32, glow: Vec3) {
        let seg = 18;
        for j in 0..seg {
            let d = |k: usize| {
                let a = k as f32 / seg as f32 * TAU;
                Vec3::new(a.cos(), a.sin(), 0.0)
            };
            let (a, b) = (d(j), d(j + 1));
            let z = Vec3::Z * len;
            let metal = Vec3::splat(0.22);
            self.quad(c + b * r * 1.05, c + a * r * 1.05, c + a * r * 0.86 + z, c + b * r * 0.86 + z, metal, M_METAL);
            self.quad(c + a * r * 1.05, c + b * r * 1.05, c + b * r * 0.84, c + a * r * 0.84, metal * 1.8, M_METAL);
            let deep = Vec3::Z * r * 0.35;
            self.quad(c + a * r * 0.84, c + b * r * 0.84, c + deep + b * r * 0.7, c + deep + a * r * 0.7, glow * 0.8, M_GLOW);
            self.quad(c + deep + a * r * 0.7, c + deep + b * r * 0.7, c + deep, c + deep, glow * 1.6, M_GLOW);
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
    const CUTS: usize = 7;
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

/// Lokale Achsen: x rechts, y oben, z vorn. Länge rund 7 m.
pub fn build(c: &Craft) -> CraftMesh {
    let mut m = Mesh::default();
    let (a, b): (Vec3, Vec3) = (c.a.into(), c.b.into());
    let glow = Vec3::from(c.glow) * 3.0;
    let dark = Vec3::splat(0.07);
    let (l, w, f) = (c.long, c.wide, c.fin);
    let mut noz: Vec<(Vec3, f32)> = vec![];
    // Lackierung: Grundton mit Streifen und dunklem Bauch
    let paint = move |q: f32, up: f32| {
        if up < -0.45 {
            dark
        } else if (0.16..0.24).contains(&q) || (0.27..0.295).contains(&q) || up > 0.93 && q > 0.35 {
            b
        } else {
            a
        }
    };
    let v = |x: f32, y: f32, z: f32| Vec3::new(x * w, y, z * l);
    let canopy = |m: &mut Mesh, y: f32, z: f32, len: f32, wd: f32, h: f32| {
        let st = [
            [(z - len) * l, 0., y, 0.05, 0.05, 0.05],
            [(z - len * 0.4) * l, 0., y, wd * 0.9, h * 0.9, 0.05],
            [(z + len * 0.25) * l, 0., y, wd, h, 0.05],
            [(z + len) * l, 0., y - 0.06, 0.05, 0.04, 0.04],
        ];
        m.loft(&st, 2.0, 16, M_GLASS, |_, _| Vec3::new(0.02, 0.03, 0.035));
    };
    match c.shape {
        Needle => {
            m.loft(&[[-2.9 * l, 0., 0.45, 0.62 * w, 0.42, 0.32], [-1.6 * l, 0., 0.5, 0.78 * w, 0.56, 0.36], [0.2 * l, 0., 0.45, 0.62 * w, 0.46, 0.3],
                [2.4 * l, 0., 0.34, 0.34 * w, 0.22, 0.18], [4.1 * l, 0., 0.26, 0.05, 0.04, 0.04]], 2.6, 24, M_PAINT, paint);
            for s in [-1.0f32, 1.0] {
                m.loft(&[[-3.2 * l, s * 1.55 * w, 0.32, 0.36, 0.34, 0.26], [-1.4 * l, s * 1.6 * w, 0.32, 0.42, 0.4, 0.28],
                    [0.5 * l, s * 1.5 * w, 0.3, 0.26, 0.24, 0.18], [1.7 * l, s * 1.42 * w, 0.26, 0.04, 0.03, 0.03]], 2.8, 16, M_PAINT,
                    move |q, up| if up < -0.5 { dark } else if q > 0.72 { a } else { b });
                m.wing(v(s * 0.4, 0.42, 0.9), v(s * 0.4, 0.45, -2.2), v(s * 1.6, 0.34, -0.5), v(s * 1.6, 0.34, -2.4), 0.09, a, glow * 0.5);
                m.wing(v(s * 1.7, 0.4, -1.3), v(s * 1.7, 0.4, -3.0), v(s * 2.1, 0.45 + 0.9 * f, -2.7), v(s * 2.1, 0.45 + 0.9 * f, -3.4), 0.07, b, glow);
                noz.push((v(s * 1.55, 0.34, -3.22), 0.29));
            }
            noz.push((v(0., 0.48, -2.92), 0.36));
            canopy(&mut m, 0.82, -0.1, 1.35, 0.36, 0.36);
        }
        Manta => {
            m.loft(&[[-2.5 * l, 0., 0.42, 0.9 * w, 0.3, 0.24], [-0.9 * l, 0., 0.46, 1.25 * w, 0.46, 0.28], [1.2 * l, 0., 0.4, 0.95 * w, 0.36, 0.22],
                [2.7 * l, 0., 0.32, 0.5 * w, 0.18, 0.12], [3.2 * l, 0., 0.3, 0.1, 0.04, 0.04]], 2.2, 28, M_PAINT, paint);
            for s in [-1.0f32, 1.0] {
                m.wing(v(s * 0.7, 0.44, 2.0), v(s * 0.8, 0.46, -2.0), v(s * 2.0, 0.34, 0.5), v(s * 2.0, 0.36, -2.3), 0.16, a, glow * 0.6);
                m.wing(v(s * 2.0, 0.34, 0.5), v(s * 2.0, 0.36, -2.3), v(s * 2.55, 0.05, -1.3), v(s * 2.55, 0.1, -3.0), 0.1, b, glow);
                m.wing(v(s * 0.95, 0.6, -1.2), v(s * 0.95, 0.6, -2.6), v(s * 1.25, 0.7 + 0.8 * f, -2.4), v(s * 1.25, 0.7 + 0.8 * f, -3.2), 0.07, b, glow);
                m.wing(v(s * 0.3, 0.34, 2.75), v(s * 0.45, 0.34, 2.1), v(s * 1.05, 0.2, 3.5), v(s * 1.05, 0.2, 3.0), 0.06, b, glow * 0.4);
                noz.push((v(s * 0.52, 0.44, -2.55), 0.33));
            }
            canopy(&mut m, 0.76, 0.5, 1.3, 0.46, 0.34);
        }
        Twin => {
            for s in [-1.0f32, 1.0] {
                m.loft(&[[-3.0 * l, s * 1.25 * w, 0.42, 0.46, 0.42, 0.32], [-1.4 * l, s * 1.3 * w, 0.44, 0.56, 0.5, 0.36],
                    [1.0 * l, s * 1.2 * w, 0.38, 0.42, 0.36, 0.26], [3.5 * l, s * 1.05 * w, 0.26, 0.05, 0.05, 0.05]], 3.2, 22, M_PAINT, paint);
                m.wing(v(s * 1.6, 0.4, -0.2), v(s * 1.6, 0.4, -2.4), v(s * 2.4, 0.22, -1.6), v(s * 2.4, 0.22, -3.0), 0.09, b, glow);
                m.wing(v(s * 1.25, 0.8, -1.5), v(s * 1.25, 0.8, -2.8), v(s * 1.05, 0.9 + 0.8 * f, -2.5), v(s * 1.05, 0.9 + 0.8 * f, -3.2), 0.07, b, glow);
                noz.push((v(s * 1.25, 0.44, -3.04), 0.39));
            }
            m.wing(v(-1.05, 0.9 + 0.8 * f, -2.5), v(-1.05, 0.9 + 0.8 * f, -3.2), v(1.05, 0.9 + 0.8 * f, -2.5), v(1.05, 0.9 + 0.8 * f, -3.2), 0.07, a, glow);
            m.loft(&[[-2.0 * l, 0., 0.5, 0.5 * w, 0.3, 0.25], [-0.6 * l, 0., 0.52, 0.9 * w, 0.4, 0.28], [0.9 * l, 0., 0.46, 0.66 * w, 0.3, 0.2],
                [2.0 * l, 0., 0.38, 0.1, 0.05, 0.05]], 2.4, 20, M_PAINT, move |_, up| if up < -0.4 { dark } else { b });
            canopy(&mut m, 0.8, -0.1, 1.1, 0.4, 0.36);
        }
        Wedge => {
            m.loft(&[[-2.6 * l, 0., 0.5, 1.35 * w, 0.62, 0.36], [-1.0 * l, 0., 0.5, 1.5 * w, 0.66, 0.38], [0.9 * l, 0., 0.42, 1.25 * w, 0.42, 0.3],
                [2.6 * l, 0., 0.32, 1.35 * w, 0.18, 0.18], [3.1 * l, 0., 0.28, 1.3 * w, 0.07, 0.08]], 5.0, 28, M_PAINT, paint);
            for s in [-1.0f32, 1.0] {
                m.boxed(v(s * 1.75, 0.4, 2.1), v(0.32, 0.26, 0.75), b, M_PAINT);
                m.boxed(v(s * 1.75, 0.4, 2.88), v(0.24, 0.1, 0.05), glow, M_GLOW);
                m.boxed(v(s * 1.72, 0.45, -1.3), v(0.34, 0.36, 1.35), a * 0.6, M_PAINT);
                m.boxed(v(s * 1.72, 0.83, -1.3), v(0.2, 0.03, 1.1), glow * 0.5, M_GLOW);
                m.wing(v(s * 1.1, 1.0, -1.3), v(s * 1.1, 1.0, -2.6), v(s * 1.3, 1.1 + 0.6 * f, -2.1), v(s * 1.3, 1.1 + 0.6 * f, -3.0), 0.1, b, glow);
                noz.push((v(s * 0.72, 0.55, -2.66), 0.46));
                noz.push((v(s * 1.72, 0.45, -2.68), 0.27));
            }
            canopy(&mut m, 0.98, -0.4, 1.0, 0.5, 0.3);
        }
        Ring => {
            m.loft(&[[-2.6 * l, 0., 0.62, 0.6 * w, 0.5, 0.42], [-1.0 * l, 0., 0.62, 0.72 * w, 0.52, 0.42], [1.2 * l, 0., 0.5, 0.52 * w, 0.36, 0.3],
                [3.5 * l, 0., 0.32, 0.06, 0.05, 0.05]], 2.2, 24, M_PAINT, paint);
            // Ringflügel am Heck
            let (seg, rx, ry) = (40, 1.95 * w, 0.95 + 0.25 * f);
            for j in 0..seg {
                let p = |k: usize, r: f32, z: f32| {
                    let t = k as f32 / seg as f32 * TAU;
                    Vec3::new(t.cos() * rx * r, 0.72 + t.sin() * ry * r - if t.sin() < 0.0 { t.sin() * ry * 0.45 } else { 0.0 }, z * l)
                };
                let col = if j % 10 < 2 { b } else { a };
                m.quad(p(j + 1, 1.0, -1.1), p(j, 1.0, -1.1), p(j, 1.02, -2.6), p(j + 1, 1.02, -2.6), col, M_PAINT);
                m.quad(p(j, 0.9, -1.1), p(j + 1, 0.9, -1.1), p(j + 1, 0.94, -2.6), p(j, 0.94, -2.6), dark, M_METAL);
                m.quad(p(j, 0.9, -1.1), p(j, 1.0, -1.1), p(j + 1, 1.0, -1.1), p(j + 1, 0.9, -1.1), b, M_PAINT);
                m.quad(p(j, 1.02, -2.6), p(j, 0.94, -2.6), p(j + 1, 0.94, -2.6), p(j + 1, 1.02, -2.6), glow, M_GLOW);
            }
            for s in [-1.0f32, 1.0] {
                m.wing(v(s * 0.5, 0.6, -0.4), v(s * 0.5, 0.6, -2.3), v(s * 1.85, 0.7, -1.3), v(s * 1.85, 0.7, -2.4), 0.1, b, glow * 0.4);
                m.wing(v(s * 0.25, 0.4, 2.6), v(s * 0.4, 0.42, 1.6), v(s * 1.3, 0.28, 2.0), v(s * 1.3, 0.28, 1.5), 0.06, b, glow * 0.4);
            }
            noz.push((v(0., 0.64, -2.65), 0.5));
            canopy(&mut m, 0.92, 0.3, 1.25, 0.38, 0.34);
        }
        Trike => {
            m.loft(&[[-1.9 * l, 0., 0.55, 0.7 * w, 0.42, 0.32], [-0.5 * l, 0., 0.55, 0.85 * w, 0.48, 0.34], [1.3 * l, 0., 0.42, 0.5 * w, 0.3, 0.24],
                [3.3 * l, 0., 0.28, 0.24 * w, 0.14, 0.12], [3.8 * l, 0., 0.26, 0.04, 0.03, 0.03]], 2.8, 24, M_PAINT, paint);
            for s in [-1.0f32, 1.0] {
                m.wing(v(s * 0.5, 0.6, 0.2), v(s * 0.6, 0.6, -1.5), v(s * 1.75, 0.45, -1.4), v(s * 1.75, 0.45, -2.5), 0.12, a, glow * 0.4);
                m.loft(&[[-3.1 * l, s * 1.85 * w, 0.42, 0.42, 0.44, 0.3], [-2.0 * l, s * 1.9 * w, 0.42, 0.52, 0.52, 0.34],
                    [-0.4 * l, s * 1.85 * w, 0.36, 0.2, 0.18, 0.16], [0.4 * l, s * 1.8 * w, 0.32, 0.03, 0.03, 0.03]], 2.4, 18, M_PAINT,
                    move |q, up| if up < -0.5 { dark } else if q < 0.4 { b } else { a });
                m.wing(v(s * 1.9, 0.75, -1.8), v(s * 1.9, 0.8, -2.8), v(s * 2.05, 0.8 + 0.7 * f, -2.6), v(s * 2.05, 0.8 + 0.7 * f, -3.3), 0.07, b, glow);
                noz.push((v(s * 1.85, 0.44, -3.14), 0.36));
            }
            m.wing(v(0.0, 0.9, -0.9), v(0.0, 0.9, -1.9), v(0.02, 1.0 + 0.6 * f, -1.8), v(0.02, 1.0 + 0.6 * f, -2.5), 0.07, b, glow);
            noz.push((v(0., 0.56, -1.95), 0.32));
            canopy(&mut m, 0.92, 0.1, 1.15, 0.42, 0.32);
        }
    }
    for &(p, r) in &noz {
        m.nozzle(p, r, 0.7, glow);
    }
    // Schwebefeld unter dem Rumpf
    for s in [-1.0f32, 1.0] {
        m.quad(v(s * 0.5 - 0.12, 0.08, -1.6), v(s * 0.5 + 0.12, 0.08, -1.6), v(s * 0.5 + 0.12, 0.08, 1.4), v(s * 0.5 - 0.12, 0.08, 1.4), glow * 0.35, M_GLOW);
    }
    CraftMesh { mesh: m, nozzles: noz }
}
