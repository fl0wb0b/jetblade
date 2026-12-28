//! Kulisse neben der Bahn: Wahrzeichen, Bauten und Bewuchs je Landschaft, Tore und Masten.
//! Reine Darstellung aus festen Startwerten. Nichts davon kennt die Simulation.
use super::*;

const WHITE: Vec3 = Vec3::new(0.9, 0.91, 0.92);
const STEEL: Vec3 = Vec3::new(0.30, 0.33, 0.35);
const RED: Vec3 = Vec3::new(0.78, 0.13, 0.08);
const LAMP: Vec3 = Vec3::new(5.0, 3.4, 1.4);
/// Leuchtet in der Akzentfarbe der Strecke.
const ACCENT: Vec3 = Vec3::new(-1.1, -1.1, -1.1);

fn polar(a: f32) -> Vec3 {
    Vec3::new(a.cos(), 0.0, a.sin())
}

/// Vierkantstab zwischen zwei Punkten.
fn beam(m: &mut Mesh, a: Vec3, b: Vec3, w: f32, col: Vec3, mat: f32) {
    let d = (b - a) * 0.5;
    let x = d.any_orthogonal_vector().normalize_or(Vec3::X);
    m.oriented_box((a + b) * 0.5, x * w, d, x.cross(d).normalize_or(Vec3::Z) * w, col, mat);
}

/// Drehkörper um die Hochachse von `q`: Profil aus (Radius, Höhe), Farbe je Ring und Segment.
fn lathe(m: &mut Mesh, b: Vec3, q: Quat, pr: &[(f32, f32)], seg: usize, mat: f32, col: impl Fn(usize, usize) -> Vec3) {
    for k in 0..pr.len() - 1 {
        let ((r0, y0), (r1, y1)) = (pr[k], pr[k + 1]);
        let slope = Vec2::new(y1 - y0, r0 - r1).normalize_or(Vec2::X);
        for j in 0..seg {
            let c = col(k, j);
            let v = [(j, r0, y0), (j + 1, r0, y0), (j + 1, r1, y1), (j, r1, y1)].map(|(j, r, y)| {
                let d = polar(j as f32 / seg as f32 * TAU);
                m.vert(b + q * (d * r + Vec3::Y * y), q * (d * slope.x + Vec3::Y * slope.y), Vec2::ZERO, c, mat)
            });
            m.i.extend([v[0], v[1], v[2], v[0], v[2], v[3]]);
        }
    }
}

/// Ring in der Ebene aus `x` und `y` mit rechteckigem Querschnitt.
fn hoop(m: &mut Mesh, c: Vec3, x: Vec3, y: Vec3, r: f32, w: f32, depth: f32, seg: usize, col: impl Fn(usize) -> (Vec3, f32)) {
    let z = x.cross(y).normalize() * depth;
    let p = |j: usize, r: f32| {
        let (s, o) = (j as f32 / seg as f32 * TAU).sin_cos();
        c + (x * o + y * s) * r
    };
    for j in 0..seg {
        let (a, b, d, e) = (p(j, r - w), p(j + 1, r - w), p(j + 1, r + w), p(j, r + w));
        let (cl, mat) = col(j);
        m.quad(a + z, b + z, d + z, e + z, cl, mat);
        m.quad(e - z, d - z, b - z, a - z, cl, mat);
        m.quad(e + z, d + z, d - z, e - z, cl, mat);
        m.quad(a - z, b - z, b + z, a + z, cl, mat);
    }
}

/// Sechskantkristall mit Spitze entlang `d`.
fn crystal(m: &mut Mesh, b: Vec3, d: Vec3, r: f32, h: f32, col: Vec3, mat: f32) {
    let x = d.any_orthonormal_vector();
    let z = x.cross(d);
    let p = |j: usize, q: f32, y: f32| {
        let (s, c) = (j as f32 / 6.0 * TAU).sin_cos();
        b + (x * c + z * s) * (r * q) + d * (h * y)
    };
    for j in 0..6 {
        let c = col * if j % 2 == 0 { 1.0 } else { 0.78 };
        m.quad(p(j, 0.82, -0.1), p(j + 1, 0.82, -0.1), p(j + 1, 1.0, 0.72), p(j, 1.0, 0.72), c, mat);
        m.quad(p(j, 1.0, 0.72), p(j + 1, 1.0, 0.72), p(j + 1, 0.05, 1.0), p(j, 0.05, 1.0), c * 1.15, mat);
    }
}

pub fn cluster(m: &mut Mesh, b: Vec3, r: f32, h: f32, n: usize, rng: &mut Rng, col: Vec3) {
    crystal(m, b, Vec3::new(rng.range(-0.12, 0.12), 1.0, rng.range(-0.12, 0.12)).normalize(), r * 0.42, h, col, M_ROCK);
    for k in 0..n {
        let a = (k as f32 + rng.range(0.0, 0.6)) / n as f32 * TAU;
        let lean = rng.range(0.25, 0.75);
        crystal(m, b + polar(a) * r * 0.45, (Vec3::Y + polar(a) * lean).normalize(), r * rng.range(0.14, 0.3), h * rng.range(0.35, 0.7), col * rng.range(0.85, 1.1), M_ROCK);
    }
}

fn palm(m: &mut Mesh, b: Vec3, h: f32, rng: &mut Rng) {
    let lean = polar(rng.range(0.0, TAU)) * h * 0.16;
    let mut p = b - Vec3::Y * 2.0;
    for k in 1..=4 {
        let t = k as f32 / 4.0;
        let q = b + Vec3::Y * h * t + lean * t * t;
        beam(m, p, q, h * 0.035 * (1.3 - 0.5 * t), Vec3::new(0.36, 0.25, 0.15), M_PAINT);
        p = q;
    }
    for k in 0..8 {
        let d = polar(k as f32 / 8.0 * TAU + rng.range(-0.2, 0.2));
        let s = d.cross(Vec3::Y) * h * 0.07;
        let (a, e) = (p + d * h * 0.24 + Vec3::Y * h * 0.09, p + d * h * 0.46 - Vec3::Y * h * 0.08);
        let c = Vec3::new(0.10, 0.36, 0.13) * rng.range(0.8, 1.25);
        m.quad(p - s * 0.3, p + s * 0.3, a + s, a - s, c, M_PAINT);
        m.quad(a - s, a + s, e + s * 0.1, e - s * 0.1, c * 0.85, M_PAINT);
    }
}

fn pine(m: &mut Mesh, b: Vec3, h: f32, col: Vec3) {
    beam(m, b - Vec3::Y * h * 0.1, b + Vec3::Y * h * 0.3, h * 0.035, Vec3::new(0.3, 0.2, 0.12), M_PAINT);
    lathe(m, b, Quat::IDENTITY, &[(h * 0.24, h * 0.18), (h * 0.09, h * 0.5), (h * 0.18, h * 0.46), (h * 0.05, h * 0.78), (h * 0.11, h * 0.74), (0.0, h)], 7, M_PAINT, |k, j| col * (0.75 + 0.1 * k as f32) * if j % 2 == 0 { 1.0 } else { 0.86 });
}

fn turbine(m: &mut Mesh, b: Vec3, h: f32, rng: &mut Rng) {
    let q = Quat::from_rotation_y(rng.range(0.0, TAU));
    lathe(m, b, Quat::IDENTITY, &[(h * 0.05, -12.0), (h * 0.035, h * 0.08), (h * 0.014, h)], 12, M_PAINT, |k, _| if k == 0 { Vec3::new(0.8, 0.6, 0.08) } else { WHITE });
    let hub = b + Vec3::Y * h + q * Vec3::Z * h * 0.045;
    m.oriented_box(hub - q * Vec3::Z * h * 0.04, q * Vec3::X * h * 0.02, Vec3::Y * h * 0.02, q * Vec3::Z * h * 0.055, WHITE, M_PAINT);
    m.boxed(hub + Vec3::Y * h * 0.035, Vec3::splat(h * 0.008), Vec3::new(6.0, 0.5, 0.2), M_GLOW);
    let off = rng.range(0.0, TAU);
    for k in 0..3 {
        let (s, c) = (off + k as f32 / 3.0 * TAU).sin_cos();
        let (d, e) = (q * Vec3::new(c, s, 0.0), q * Vec3::new(-s, c, 0.35));
        let p = |t: f32, w: f32| (hub + d * h * t - e * h * w * 0.3, hub + d * h * t + e * h * w);
        for (a, b, c) in [((0.0, 0.012), (0.13, 0.05), WHITE), ((0.13, 0.05), (0.46, 0.022), WHITE), ((0.46, 0.022), (0.56, 0.006), RED)] {
            let ((a0, a1), (b0, b1)) = (p(a.0, a.1), p(b.0, b.1));
            m.quad(a0, a1, b1, b0, c, M_PAINT);
            m.quad(b0, b1, a1, a0, c, M_PAINT);
        }
    }
}

/// Pfahlhaus mit Steg und Dach.
fn stilt_house(m: &mut Mesh, b: Vec3, w: f32, rng: &mut Rng) {
    let q = Quat::from_rotation_y(rng.range(0.0, TAU));
    let (x, z) = (q * Vec3::X, q * Vec3::Z);
    let wood = Vec3::new(0.42, 0.28, 0.17);
    m.oriented_box(b + Vec3::Y * w * 0.5, x * w * 1.4, Vec3::Y * w * 0.05, z * w * 1.1, wood, M_PAINT);
    for (i, j) in [(-1.2, -0.9), (1.2, -0.9), (-1.2, 0.9), (1.2, 0.9)] {
        let p = b + x * i * w + z * j * w;
        beam(m, p - Vec3::Y * 12.0, p + Vec3::Y * w * 0.5, w * 0.06, wood * 0.7, M_PAINT);
    }
    m.oriented_box(b + Vec3::Y * w * 0.95, x * w * 0.85, Vec3::Y * w * 0.42, z * w * 0.65, WHITE * 0.95, M_PAINT);
    m.oriented_box(b + Vec3::Y * w * 0.98, x * w * 0.6, Vec3::Y * w * 0.16, z * w * 0.66, LAMP * 0.4, M_GLOW);
    let roof = [Vec3::new(0.85, 0.32, 0.12), Vec3::new(0.06, 0.38, 0.55), Vec3::new(0.9, 0.68, 0.18)][(rng.next() * 2.99) as usize];
    let (e, t) = (b + Vec3::Y * w * 1.32, b + Vec3::Y * w * 2.0);
    for s in [-1.0f32, 1.0] {
        let (o, u) = (e + z * s * w * 0.95, x * w * 1.1);
        m.quad(o - u, o + u, t + u * 0.7, t - u * 0.7, roof, M_PAINT);
        m.quad(e + x * s * w * 1.1 - z * w * 0.95, e + x * s * w * 1.1 + z * w * 0.95, t + x * s * w * 0.77, t + x * s * w * 0.77, roof * 0.8, M_PAINT);
    }
}

fn boat(m: &mut Mesh, b: Vec3, l: f32, rng: &mut Rng, col: Vec3) {
    let q = Quat::from_rotation_y(rng.range(0.0, TAU));
    // Rumpf als Spantenzug: Lage längs, halbe Breite
    let sp = [(-1.0, 0.18), (-0.5, 0.22), (0.2, 0.2), (0.7, 0.1), (1.0, 0.01)];
    let p = |k: usize, s: f32, y: f32| b + q * Vec3::new(sp[k].1 * s * l * if y < 0.0 { 0.6 } else { 1.0 }, y + if k > 2 && y > 0.0 { l * 0.03 * (k as f32 - 2.0) } else { 0.0 }, sp[k].0 * l);
    let h = l * 0.13;
    for k in 0..4 {
        for s in [-1.0f32, 1.0] {
            m.quad(p(k, s, -h), p(k + 1, s, -h), p(k + 1, s, h), p(k, s, h), col, M_PAINT);
        }
        m.quad(p(k, -1.0, h), p(k, 1.0, h), p(k + 1, 1.0, h), p(k + 1, -1.0, h), WHITE * 0.8, M_PAINT);
    }
    m.quad(p(0, -1.0, -h), p(0, 1.0, -h), p(0, 1.0, h), p(0, -1.0, h), col * 0.8, M_PAINT);
    let (x, z) = (q * Vec3::X, q * Vec3::Z);
    m.oriented_box(b - z * l * 0.45 + Vec3::Y * h * 2.1, x * l * 0.13, Vec3::Y * h * 1.2, z * l * 0.2, WHITE, M_PAINT);
    m.oriented_box(b - z * l * 0.44 + Vec3::Y * h * 2.6, x * l * 0.135, Vec3::Y * h * 0.25, z * l * 0.205, LAMP * 0.35, M_GLOW);
}

/// Frachter mit Containerstapeln.
fn freighter(m: &mut Mesh, b: Vec3, l: f32, rng: &mut Rng) {
    let q = Quat::from_rotation_y(rng.range(0.0, TAU));
    let (x, z) = (q * Vec3::X, q * Vec3::Z);
    let w = l * 0.13;
    m.oriented_box(b + Vec3::Y * w * 0.3, x * w, Vec3::Y * w * 0.7, z * l * 0.42, Vec3::new(0.32, 0.07, 0.05), M_PAINT);
    for s in [-1.0f32, 1.0] {
        let (a, e) = (b + z * l * 0.42 + x * s * w, b + z * l * 0.56);
        m.quad(a - Vec3::Y * w * 0.4, e - Vec3::Y * w * 0.4, e + Vec3::Y * w * 1.2, a + Vec3::Y * w, Vec3::new(0.32, 0.07, 0.05), M_PAINT);
    }
    containers(m, b + Vec3::Y * w + z * l * 0.08, x, z, l * 0.062, [2, 5], rng);
    let house = b - z * l * 0.34 + Vec3::Y * w * 2.0;
    m.oriented_box(house, x * w * 0.9, Vec3::Y * w * 1.1, z * w * 0.4, WHITE * 0.7, M_PAINT);
    for k in 0..3 {
        m.oriented_box(house + Vec3::Y * w * (0.7 - 0.5 * k as f32), x * w * 0.8, Vec3::Y * w * 0.08, z * w * 0.42, LAMP * 0.6, M_GLOW);
    }
    m.oriented_box(house + Vec3::Y * w * 1.6 - z * w * 0.2, x * w * 0.2, Vec3::Y * w * 0.6, z * w * 0.2, RED, M_PAINT);
}

fn containers(m: &mut Mesh, b: Vec3, x: Vec3, z: Vec3, s: f32, n: [i32; 2], rng: &mut Rng) {
    let pal = [Vec3::new(0.62, 0.16, 0.06), Vec3::new(0.05, 0.28, 0.42), Vec3::new(0.7, 0.5, 0.08), Vec3::new(0.1, 0.36, 0.24), Vec3::splat(0.45)];
    for i in -n[0]..=n[0] {
        for k in -n[1]..=n[1] {
            for y in 0..(rng.next() * 4.5) as i32 {
                let c = pal[(rng.next() * 4.99) as usize];
                m.oriented_box(b + x * i as f32 * s * 0.9 + z * k as f32 * s * 1.12 + Vec3::Y * (y as f32 + 0.5) * s * 0.9, x * s * 0.42, Vec3::Y * s * 0.43, z * s * 0.54, c, M_PAINT);
            }
        }
    }
}

/// Tafelberg: Steilwand mit Bändern, Absatz, flache Kappe und Schuttfuß.
pub fn mesa(m: &mut Mesh, b: Vec3, r: f32, h: f32, rng: &mut Rng, col: Vec3) {
    let (ox, oy) = (rng.range(0.0, 900.0), rng.range(0.0, 900.0));
    let pr = [(1.5, -0.25), (1.12, 0.16), (1.0, 0.2), (0.97, 0.52), (0.86, 0.55), (0.83, 0.93), (0.76, 1.0), (0.0, 1.03)];
    const S: usize = 26;
    let p = |k: usize, j: usize| {
        let d = polar((j % S) as f32 / S as f32 * TAU);
        let w = 0.62 + 0.75 * fbm(Vec2::new(d.x, d.z) * 1.5 + Vec2::new(ox, oy), 4) + 0.10 * noise(Vec2::new(d.x, d.z) * 7.0 + Vec2::splat(oy + k as f32 * 0.35));
        b + d * r * pr[k].0 * w + Vec3::Y * h * pr[k].1
    };
    for k in 0..pr.len() - 1 {
        for j in 0..S {
            m.quad(p(k, j), p(k, j + 1), p(k + 1, j + 1), p(k + 1, j), col * if k % 2 == 1 { 0.82 } else { 1.08 }, M_ROCK);
        }
    }
}

/// Felsbogen: ungleichmäßig dicke Röhre über zwei Füßen.
fn arch(m: &mut Mesh, b: Vec3, yaw: f32, r: f32, h: f32, rng: &mut Rng, col: Vec3) {
    let x = polar(yaw);
    let z = x.cross(Vec3::Y);
    let o = rng.range(0.0, 500.0);
    let (n, s) = (22usize, 12usize);
    let p = |i: usize, j: usize| {
        let t = i as f32 / n as f32 * PI;
        let e = x * t.cos() + Vec3::Y * t.sin();
        let foot = 1.0 + 0.9 * (1.0 - t.sin()).powi(2);
        let (sa, ca) = ((j % s) as f32 / s as f32 * TAU).sin_cos();
        let th = r * 0.24 * foot * (0.7 + 0.7 * fbm(Vec2::new(i as f32 * 0.35 + o, (sa + ca * 0.7) * 0.9 + o), 3));
        b - Vec3::Y * h * 0.12 + x * t.cos() * r + Vec3::Y * t.sin() * h + (e * ca + z * sa) * th
    };
    for i in 0..n {
        for j in 0..s {
            m.quad(p(i, j), p(i, j + 1), p(i + 1, j + 1), p(i + 1, j), col, M_ROCK);
        }
    }
}

fn cactus(m: &mut Mesh, b: Vec3, h: f32, rng: &mut Rng) {
    let c = Vec3::new(0.2, 0.36, 0.16);
    beam(m, b - Vec3::Y * 2.0, b + Vec3::Y * h, h * 0.07, c, M_PAINT);
    let d = polar(rng.range(0.0, TAU));
    for (s, y, l) in [(1.0f32, 0.4, 0.42), (-1.0, 0.55, 0.3)] {
        let (a, e) = (b + Vec3::Y * h * y, b + Vec3::Y * h * y + d * s * h * 0.24);
        beam(m, a, e, h * 0.05, c, M_PAINT);
        beam(m, e, e + Vec3::Y * h * l, h * 0.05, c, M_PAINT);
    }
}

/// Basalt: Bündel sechseckiger Säulen, innen am höchsten.
pub fn basalt(m: &mut Mesh, b: Vec3, r: f32, h: f32, rng: &mut Rng) {
    for k in 0..16 {
        let q = (k as f32 / 16.0).sqrt();
        crystal(m, b + polar(k as f32 * 2.4) * r * q * 0.8, Vec3::Y, r * 0.2, h * (1.1 - q * 0.7) * rng.range(0.75, 1.05), Vec3::new(0.2, 0.25, 0.27) * rng.range(0.8, 1.2), M_ROCK);
    }
}

/// Gittermast mit umlaufenden Streben.
fn lattice(m: &mut Mesh, b: Vec3, w: f32, h: f32, n: usize, col: Vec3) {
    let p = |j: usize, k: usize| {
        let t = k as f32 / n as f32;
        b + polar((j % 4) as f32 / 4.0 * TAU + 0.785) * w * (1.0 - 0.72 * t) + Vec3::Y * h * t
    };
    for k in 0..n {
        for j in 0..4 {
            beam(m, p(j, k), p(j, k + 1), w * 0.07, col, M_METAL);
            beam(m, p(j, k + 1), p(j + 1, k + 1), w * 0.05, col, M_METAL);
            beam(m, p(j + k % 2, k), p(j + 1 - k % 2, k + 1), w * 0.04, col, M_METAL);
        }
    }
}

/// Blitzfänger: Gittermast mit Isolatorscheiben und leuchtendem Kopf.
fn coil(m: &mut Mesh, b: Vec3, w: f32, h: f32) {
    lattice(m, b, w, h, 6, Vec3::splat(0.34));
    let top = b + Vec3::Y * h;
    lathe(m, top, Quat::IDENTITY, &[(w * 0.18, 0.0), (w * 0.75, h * 0.03), (w * 0.2, h * 0.05), (w * 0.6, h * 0.08), (w * 0.18, h * 0.1), (w * 0.46, h * 0.13), (w * 0.12, h * 0.15), (w * 0.05, h * 0.3)], 14, M_METAL,
        |k, _| if k % 2 == 0 { Vec3::new(0.42, 0.25, 0.14) } else { Vec3::splat(0.5) });
    for k in 0..3 {
        hoop(m, top + Vec3::Y * h * (0.035 + 0.05 * k as f32), Vec3::X, Vec3::Z, w * (0.82 - 0.15 * k as f32), w * 0.035, w * 0.035, 18, |_| (ACCENT, M_GLOW));
    }
    m.boxed(top + Vec3::Y * h * 0.3, Vec3::splat(w * 0.12), Vec3::new(4.5, 6.0, 6.5), M_GLOW);
}

/// Schwebende Insel mit Bewuchs, manchmal mit Tempel.
pub fn island(m: &mut Mesh, c: Vec3, r: f32, temple: bool, rng: &mut Rng) {
    let col = Vec3::new(0.62, 0.46, 0.34) * rng.range(0.75, 1.1);
    let h = r * rng.range(1.1, 1.7);
    rock(m, c, Vec3::new(r, h, r), rng, col, 0.8);
    // Oberseite liegt bei rund einem Viertel der Höhe
    let top = c + Vec3::Y * h * 0.2;
    if temple {
        let stone = Vec3::new(0.86, 0.74, 0.55);
        let s = r * 0.42;
        lathe(m, top, Quat::IDENTITY, &[(s * 1.25, -s * 0.2), (s * 1.25, s * 0.1), (s * 1.1, s * 0.1), (s * 1.1, s * 0.2), (0.0, s * 0.2)], 20, M_PAINT, |_, _| stone);
        for k in 0..10 {
            let p = top + polar(k as f32 / 10.0 * TAU) * s * 0.9;
            lathe(m, p, Quat::IDENTITY, &[(s * 0.09, s * 0.2), (s * 0.07, s * 1.1)], 8, M_PAINT, |_, _| stone * 1.05);
        }
        lathe(m, top + Vec3::Y * s * 1.1, Quat::IDENTITY, &[(s * 1.08, 0.0), (s * 1.08, s * 0.14), (s * 0.95, s * 0.16), (s * 0.82, s * 0.5), (s * 0.5, s * 0.8), (s * 0.12, s * 0.93), (s * 0.05, s * 1.5)], 20, M_PAINT,
            |k, _| if k < 2 { stone } else { Vec3::new(0.72, 0.3, 0.09) });
        lathe(m, top, Quat::IDENTITY, &[(s * 0.3, s * 0.2), (s * 0.22, s * 0.9), (0.0, s * 0.95)], 10, M_GLOW, |_, _| ACCENT);
    }
    for _ in 0..if temple { 7 } else { 5 } {
        let a = rng.range(0.0, TAU);
        let q = if temple { rng.range(0.6, 0.7) } else { rng.range(0.1, 0.55) };
        let c = [Vec3::new(0.34, 0.4, 0.13), Vec3::new(0.62, 0.32, 0.08), Vec3::new(0.24, 0.34, 0.14)][(rng.next() * 2.99) as usize];
        pine(m, top + polar(a) * r * q - Vec3::Y * h * 0.03, r * rng.range(0.35, 0.65), c);
    }
}

fn airship(m: &mut Mesh, c: Vec3, l: f32, rng: &mut Rng) {
    let yaw = Quat::from_rotation_y(rng.range(0.0, TAU));
    let q = yaw * Quat::from_rotation_x(PI * 0.5);
    let hull = [Vec3::new(0.8, 0.26, 0.1), Vec3::new(0.16, 0.42, 0.44)][(rng.next() * 1.99) as usize];
    let pr = [(0.0, -1.0), (0.1, -0.92), (0.2, -0.6), (0.25, -0.1), (0.24, 0.3), (0.17, 0.7), (0.07, 0.94), (0.0, 1.0)].map(|(r, y)| (r * l, y * l));
    lathe(m, c, q, &pr, 18, M_PAINT, |k, j| if j % 6 == 0 || k == 3 { Vec3::new(0.9, 0.78, 0.5) } else { hull });
    let (x, z) = (yaw * Vec3::X, yaw * Vec3::Z);
    m.oriented_box(c - Vec3::Y * l * 0.29, x * l * 0.06, Vec3::Y * l * 0.045, z * l * 0.24, STEEL, M_METAL);
    m.oriented_box(c - Vec3::Y * l * 0.285, x * l * 0.063, Vec3::Y * l * 0.014, z * l * 0.22, LAMP * 0.6, M_GLOW);
    for d in [x, -x, Vec3::Y, -Vec3::Y] {
        let (a, e) = (c - z * l * 0.62 + d * l * 0.12, c - z * l * 0.95 + d * l * 0.04);
        let t = d * l * 0.24;
        for f in [false, true] {
            let v = [a, a + t - z * l * 0.16, e + t - z * l * 0.1, e];
            if f { m.quad(v[3], v[2], v[1], v[0], hull * 0.8, M_PAINT) } else { m.quad(v[0], v[1], v[2], v[3], hull * 0.8, M_PAINT) }
        }
    }
}

/// Forschungskuppel mit Fensterband und Antenne.
fn dome(m: &mut Mesh, b: Vec3, r: f32) {
    let pr = [(1.05, -0.4), (1.05, 0.16), (1.0, 0.17), (0.98, 0.3), (0.9, 0.5), (0.7, 0.75), (0.4, 0.93), (0.0, 1.0)].map(|(a, y)| (a * r, y * r));
    lathe(m, b, Quat::IDENTITY, &pr, 20, M_PAINT, |k, j| if k < 2 { Vec3::new(0.8, 0.26, 0.08) } else if j % 5 == 0 { STEEL } else { WHITE });
    lathe(m, b, Quat::IDENTITY, &[(r * 1.02, r * 0.19), (r * 1.0, r * 0.3)], 20, M_GLOW, |_, j| if j % 5 == 0 { Vec3::splat(0.05) } else { LAMP * 0.6 });
    beam(m, b + Vec3::Y * r, b + Vec3::Y * r * 1.7, r * 0.02, STEEL, M_METAL);
    m.boxed(b + Vec3::Y * r * 1.72, Vec3::splat(r * 0.045), Vec3::new(6.0, 0.6, 0.3), M_GLOW);
}

/// Hochhaus in runder, gestufter oder verdrehter Form, ergänzt die eckigen Türme.
pub fn highrise(m: &mut Mesh, b: Vec3, w: f32, h: f32, night: bool, rng: &mut Rng, col: Vec3) {
    let deep = Vec3::Y * 60.0;
    let green = Vec3::new(0.12, 0.36, 0.14);
    match (rng.next() * 3.0) as usize {
        0 => {
            // Rundturm mit Kranz und Spitze
            let pr = [(0.8, -60.0 / h), (0.8, 0.62), (0.95, 0.65), (0.95, 0.72), (0.7, 0.74), (0.62, 0.92), (0.3, 1.0), (0.04, 1.03), (0.02, 1.25)].map(|(r, y)| (r * w, y * h));
            for (k, s) in pr.windows(2).enumerate() {
                let mat = if matches!(k, 0 | 4) { M_FACADE } else { M_PAINT };
                lathe(m, b, Quat::IDENTITY, s, 18, mat, |_, _| if k == 2 { STEEL } else { col });
            }
            hoop(m, b + Vec3::Y * h * 0.685, Vec3::X, Vec3::Z, w * 0.98, w * 0.02, h * 0.008, 18, |_| (ACCENT, M_GLOW));
        }
        1 => {
            // Terrassen mit Gärten
            let yaw = rng.range(0.0, TAU);
            for k in 0..5 {
                let t = k as f32 / 5.0;
                let (x, z) = (polar(yaw), polar(yaw + PI * 0.5));
                let c = b + x * w * 0.13 * k as f32;
                let r = w * (0.95 - 0.13 * k as f32);
                let (lo, hi) = (if k == 0 { b - deep } else { b + Vec3::Y * h * t }, b + Vec3::Y * h * (t + 0.2));
                let mid = Vec3::new(c.x, (lo.y + hi.y) * 0.5, c.z);
                m.oriented_box(mid, x * r, Vec3::Y * (hi.y - lo.y) * 0.5, z * w * 0.7, col, M_FACADE);
                m.oriented_box(Vec3::new(c.x, hi.y, c.z), x * r * 1.06, Vec3::Y * 0.9, z * w * 0.75, WHITE * 0.8 * if night { 0.3 } else { 1.0 }, M_PAINT);
                m.oriented_box(Vec3::new(c.x, hi.y + 1.6, c.z), x * r * 0.98, Vec3::Y * 1.0, z * w * 0.68, if night { ACCENT * 0.5 } else { green }, if night { M_GLOW } else { M_PAINT });
            }
        }
        _ => {
            // Geschosse drehen sich nach oben
            let n = 14;
            let yaw = rng.range(0.0, TAU);
            for k in 0..n {
                let (t, e) = (k as f32 / n as f32, (k + 1) as f32 / n as f32);
                let a = yaw + t * 1.3;
                let r = w * (0.86 - 0.3 * t * t);
                let (lo, hi) = (if k == 0 { b.y - 60.0 } else { b.y + h * t }, b.y + h * e);
                let c = Vec3::new(b.x, (lo + hi) * 0.5, b.z);
                m.oriented_box(c, polar(a) * r, Vec3::Y * (hi - lo) * 0.5, polar(a + PI * 0.5) * r * 0.8, col, M_FACADE);
                m.oriented_box(Vec3::new(b.x, hi, b.z), polar(a) * r * 1.07, Vec3::Y * 0.7, polar(a + PI * 0.5) * r * 0.87, WHITE * if night { 0.25 } else { 0.85 }, M_PAINT);
            }
            beam(m, b + Vec3::Y * h, b + Vec3::Y * h * 1.18, w * 0.03, STEEL, M_METAL);
        }
    }
    if night {
        // Leuchtreklame an der Fassade
        let d = polar(rng.range(0.0, TAU));
        let c = b + d * w * 1.04 + Vec3::Y * h * 0.4;
        let neon = [Vec3::new(4.0, 0.4, 1.6), Vec3::new(0.3, 2.8, 4.0), Vec3::new(4.2, 1.9, 0.2)][(rng.next() * 2.99) as usize];
        let s = d.cross(Vec3::Y);
        m.oriented_box(c, s * w * 0.2, Vec3::Y * h * 0.12, d * 0.8, Vec3::splat(0.04), M_METAL);
        for k in 0..4 {
            let q = c + Vec3::Y * h * (0.085 - 0.057 * k as f32) + d * 0.9;
            m.oriented_box(q, s * w * if k % 2 == 0 { 0.14 } else { 0.09 }, Vec3::Y * h * 0.015, d * 0.2, neon, M_GLOW);
        }
    }
}

/// Ein einzelnes Stück Kulisse. `gy` ist die Bodenhöhe, `r` der freie Radius.
pub fn prop(m: &mut Mesh, env: Env, p: Vec2, gy: f32, r: f32, rng: &mut Rng) {
    let at = |y: f32| Vec3::new(p.x, y, p.y);
    let pick = rng.next();
    match env {
        Env::Azure if gy > 1.0 => {
            for _ in 0..5 {
                palm(m, at(gy) + polar(rng.range(0.0, TAU)) * r * rng.range(0.1, 0.8), rng.range(9.0, 17.0), rng);
            }
        }
        Env::Azure if pick < 0.36 => {
            for _ in 0..3 {
                stilt_house(m, at(0.0) + polar(rng.range(0.0, TAU)) * r * 0.55, r * 0.2, rng);
            }
        }
        Env::Azure if pick < 0.6 => turbine(m, at(0.0), r * 3.4, rng),
        Env::Azure | Env::Coral if pick < 0.86 || gy <= 1.0 => {
            let c = [WHITE, Vec3::new(0.05, 0.3, 0.5), RED][(rng.next() * 2.99) as usize];
            boat(m, at(1.2), r * 0.7, rng, c);
        }
        Env::Azure | Env::Coral => {
            for _ in 0..4 {
                palm(m, at(gy.max(0.0)) + polar(rng.range(0.0, TAU)) * r * 0.6, rng.range(9.0, 15.0), rng);
            }
        }
        Env::Ice if pick < 0.22 => {
            dome(m, at(gy), r * 0.42);
            dome(m, at(gy) + polar(rng.range(0.0, TAU)) * r * 0.75, r * 0.22);
        }
        Env::Ice => cluster(m, at(gy - 2.0), r, r * rng.range(1.4, 3.2), 7, rng, Vec3::new(0.42, 0.74, 0.95)),
        Env::Rust if pick < 0.5 => {
            for _ in 0..4 {
                cactus(m, at(gy) + polar(rng.range(0.0, TAU)) * r * rng.range(0.1, 0.9), rng.range(6.0, 12.0), rng);
            }
        }
        Env::Rust if pick < 0.75 => arch(m, at(gy), rng.range(0.0, TAU), r * 0.75, r * rng.range(0.9, 1.3), rng, Vec3::new(0.74, 0.37, 0.2)),
        Env::Rust => {
            // Bohrturm mit Flamme
            lattice(m, at(gy - 3.0), r * 0.32, r * 2.0, 5, Vec3::new(0.36, 0.2, 0.12));
            lathe(m, at(gy) + Vec3::X * r * 0.6, Quat::IDENTITY, &[(r * 0.24, -4.0), (r * 0.24, r * 0.4), (r * 0.2, r * 0.46), (0.0, r * 0.5)], 14, M_PAINT, |k, _| if k == 1 { RED } else { WHITE * 0.7 });
            m.boxed(at(gy + r * 2.0), Vec3::new(1.2, 2.4, 1.2), Vec3::new(6.0, 2.4, 0.5), M_GLOW);
        }
        Env::Night if pick < 0.4 => {
            m.boxed(at(1.0), Vec3::new(r, 3.0, r), Vec3::splat(0.14), M_METAL);
            containers(m, at(4.0), Vec3::X, Vec3::Z, r * 0.18, [3, 3], rng);
            for d in [Vec3::X, -Vec3::X] {
                beam(m, at(4.0) + d * r * 0.9, at(4.0 + r) + d * r * 0.9, 0.35, STEEL, M_METAL);
                m.boxed(at(4.0 + r) + d * r * 0.9, Vec3::new(2.2, 0.5, 1.2), LAMP * 1.4, M_GLOW);
            }
        }
        Env::Night if pick < 0.7 => freighter(m, at(0.0), r * 1.5, rng),
        Env::Night => {
            // Gastanks
            for k in 0..3 {
                let c = at(r * 0.42) + polar(k as f32 / 3.0 * TAU) * r * 0.55;
                let q = r * 0.32;
                let pr: [(f32, f32); 9] = std::array::from_fn(|i| { let a = i as f32 / 8.0 * PI; (a.sin() * q, -a.cos() * q) });
                lathe(m, c, Quat::IDENTITY, &pr, 16, M_PAINT, |k, _| if k == 4 { Vec3::new(0.75, 0.3, 0.05) } else { WHITE * 0.55 });
                hoop(m, c, Vec3::X, Vec3::Z, q * 1.05, q * 0.03, q * 0.03, 20, |j| (if j % 4 == 0 { LAMP } else { STEEL }, if j % 4 == 0 { M_GLOW } else { M_METAL }));
                for j in 0..4 {
                    let d = polar(j as f32 / 4.0 * TAU) * q * 0.8;
                    beam(m, Vec3::new(c.x, -8.0, c.z) + d, c + d - Vec3::Y * q * 0.4, q * 0.06, STEEL, M_METAL);
                }
            }
        }
        Env::Amber if pick < 0.3 => airship(m, at(rng.range(90.0, 300.0)), r * 0.95, rng),
        Env::Amber => island(m, at(rng.range(30.0, 280.0)), r * 0.62, pick > 0.72, rng),
        Env::Storm if pick < 0.5 => coil(m, at(-30.0), r * 0.4, rng.range(120.0, 210.0)),
        Env::Storm => {
            basalt(m, at(-120.0), r, 120.0 + r * 4.0, rng);
        }
    }
}

/// Halber Platzbedarf eines Wahrzeichens.
pub const REACH: f32 = 78.0;

/// Freier Platz, auf den möglichst viele Bahnabschnitte zulaufen, und die Richtung von dort zur Bahn.
pub fn vista(tr: &Track, near: &Near) -> Option<(Vec2, Vec2)> {
    let r = REACH;
    let n = tr.samples.len();
    let flat = |v: Vec3| Vec2::new(v.x, v.z);
    let mut best = (0.0, None);
    for i in (0..n).step_by(20) {
        let s = &tr.samples[i];
        for ahead in [220.0, 380.0, 560.0] {
            let p = flat(s.pos) + flat(s.t).normalize_or(Vec2::X) * (ahead + r);
            if near.query(p).0 < r + 46.0 {
                continue;
            }
            let score: f32 = tr.samples.iter().step_by(6).map(|q| {
                let d = p - flat(q.pos);
                let l = d.length();
                if q.tunnel || l < r || l > 1100.0 { 0.0 } else { ((d / l).dot(flat(q.t).normalize_or(Vec2::X)) - 0.9).max(0.0) * (1.0 - l / 1300.0) }
            }).sum();
            if score > best.0 {
                best = (score, Some((p, (flat(s.pos) - p).normalize())));
            }
        }
    }
    best.1
}

/// Großes Wahrzeichen, für jede der zwölf Strecken ein eigenes. Zufallsstrecken nehmen eines ihrer Landschaft.
pub fn landmark(m: &mut Mesh, tr: &Track, near: &Near, p: Vec2, face: Vec2, rng: &mut Rng) {
    let env = tr.env;
    let r = REACH;
    let (d, low) = near.query(p);
    let sea = matches!(env, Env::Azure | Env::Coral | Env::Night);
    let mean = tr.samples.iter().map(|s| s.pos.y).sum::<f32>() / tr.samples.len() as f32;
    let gy = if sea { 0.0 } else if matches!(env, Env::Amber | Env::Storm) { mean } else { ground_height(env, p, d, low) };
    let mut b = Vec3::new(p.x, gy, p.y);
    let flat = |s: &crate::track::Sample| Vec2::new(s.pos.x, s.pos.z).distance_squared(p);
    let road = tr.samples.iter().min_by(|a, c| flat(a).total_cmp(&flat(c))).map_or(gy, |s| s.pos.y);
    if matches!(env, Env::Ice | Env::Rust) {
        // Felssockel, wenn die Bahn hoch über dem Boden liegt, sonst verschwindet alles hinter der Bande
        let lift = road - 22.0 - gy;
        if lift > 4.0 {
            let col = if env == Env::Ice { Vec3::new(0.5, 0.66, 0.8) } else { Vec3::new(0.7, 0.35, 0.19) };
            let wob: [f32; 32] = std::array::from_fn(|_| rng.range(0.9, 1.0));
            let at = |j: usize, q: f32, y: f32| b + polar(j as f32 / 32.0 * TAU) * r * q * wob[j % 32] + Vec3::Y * y;
            for (q0, y0, q1, y1) in [(1.0, -30.0, 0.98, lift * 0.55), (0.98, lift * 0.55, 0.93, lift * 0.6), (0.93, lift * 0.6, 0.9, lift), (0.9, lift, 0.0, lift + 1.0)] {
                for j in 0..32 {
                    m.quad(at(j, q0, y0), at(j + 1, q0, y0), at(j + 1, q1, y1), at(j, q1, y1), col, M_ROCK);
                }
            }
            b.y += lift;
        }
    }
    // z zeigt zur Bahn, x quer dazu
    let z = Vec3::new(face.x, 0.0, face.y);
    let x = Vec3::Y.cross(z);
    let y = Vec3::Y;
    let rust = Vec3::new(0.74, 0.37, 0.2);
    match (tr.name.as_ref(), env) {
        ("Tiefenrausch", _) => {
            // Windpark mit drei Riesen
            for (k, h) in [(-0.7f32, 170.0), (0.05, 215.0), (0.75, 150.0)] {
                turbine(m, b + x * k * r + z * (k * 30.0), h * 0.72, rng);
            }
        }
        (_, Env::Azure) => {
            // Leuchtturm auf Felssockel
            rock(m, b - y * 6.0, Vec3::new(52.0, 30.0, 46.0), rng, Vec3::new(0.8, 0.78, 0.72), -0.3);
            let pr = [(19.0, 10.0), (15.5, 45.0), (13.4, 75.0), (11.8, 105.0), (10.6, 132.0), (16.0, 136.0), (16.0, 140.0), (9.0, 140.0)];
            lathe(m, b, Quat::IDENTITY, &pr, 28, M_PAINT, |k, _| if k > 3 { STEEL } else if k % 2 == 0 { WHITE } else { RED });
            lathe(m, b + y * 140.0, Quat::IDENTITY, &[(8.0, 0.0), (8.0, 14.0)], 20, M_GLOW, |_, j| if j % 5 == 0 { Vec3::splat(0.05) } else { LAMP * 1.4 });
            lathe(m, b + y * 154.0, Quat::IDENTITY, &[(11.0, 0.0), (9.0, 5.0), (2.0, 13.0), (0.4, 26.0)], 20, M_PAINT, |_, _| RED);
            for k in 0..4 {
                stilt_house(m, b + polar(k as f32 * 1.4) * 62.0, 8.0, rng);
            }
        }
        (_, Env::Coral) => {
            // Riesenrad auf Pfeilern
            let c = b + y * 92.0;
            for s in [-1.0f32, 1.0] {
                let o = z * s * 7.0;
                hoop(m, c + o, x, y, 74.0, 1.5, 1.0, 72, |j| if j % 3 == 0 { (ACCENT * 1.3, M_GLOW) } else { (WHITE, M_PAINT) });
                hoop(m, c + o, x, y, 58.0, 0.8, 0.6, 48, |_| (WHITE, M_PAINT));
                for k in 0..18 {
                    let (sn, cs) = (k as f32 / 18.0 * TAU).sin_cos();
                    beam(m, c + o, c + o + (x * cs + y * sn) * 73.0, 0.45, WHITE * 0.85, M_PAINT);
                }
                for q in [-1.0f32, 1.0] {
                    beam(m, b + x * q * 44.0 + o * 3.4 - y * 12.0, c + o * 1.5, 2.6, WHITE, M_PAINT);
                }
            }
            for k in 0..18 {
                let (sn, cs) = (k as f32 / 18.0 * TAU).sin_cos();
                let e = c + (x * cs + y * sn) * 74.0;
                let col = [Vec3::new(0.92, 0.35, 0.25), Vec3::new(0.95, 0.72, 0.2), Vec3::new(0.12, 0.6, 0.62)][k % 3];
                m.oriented_box(e - y * 4.6, x * 3.2, y * 3.0, z * 5.0, col, M_PAINT);
                m.oriented_box(e - y * 4.2, x * 3.3, y * 1.1, z * 4.4, LAMP * 0.4, M_GLOW);
            }
            m.oriented_box(c, x * 4.0, y * 4.0, z * 11.0, RED, M_PAINT);
            lathe(m, b, Quat::IDENTITY, &[(64.0, -12.0), (64.0, 4.0), (60.0, 6.0), (0.0, 6.0)], 36, M_PAINT, |_, _| Vec3::new(0.85, 0.76, 0.64));
            for k in 0..14 {
                palm(m, b + polar(k as f32 / 14.0 * TAU) * 56.0 + y * 6.0, 13.0, rng);
            }
        }
        ("Mesasprung", _) => {
            // Schaufelradbagger vor einem Tafelberg
            mesa(m, b - z * 24.0, 46.0, 120.0, rng, rust);
            let c = b + z * 44.0 + x * 26.0 + y * 40.0;
            let paint = Vec3::new(0.82, 0.5, 0.08);
            hoop(m, c, z, y, 27.0, 2.4, 2.6, 36, |j| (if j % 4 == 0 { STEEL } else { paint }, M_PAINT));
            for k in 0..12 {
                let (sn, cs) = (k as f32 / 12.0 * TAU).sin_cos();
                let e = z * cs + y * sn;
                beam(m, c, c + e * 26.0, 0.9, STEEL, M_METAL);
                m.oriented_box(c + e * 31.5, (z * -sn + y * cs) * 3.0, e * 2.6, x * 4.0, STEEL * 0.8, M_METAL);
            }
            let cab = c - x * 62.0 - y * 8.0;
            for s in [-1.0f32, 1.0] {
                beam(m, c + z * s * 4.0 - x * 3.0, cab + z * s * 6.0, 1.6, paint, M_PAINT);
                beam(m, cab + y * 34.0 + z * s * 5.0, c - x * 14.0 + z * s * 4.0, 0.6, paint, M_PAINT);
                m.oriented_box(cab - y * 27.0 + z * s * 13.0, x * 22.0, y * 5.0, z * 4.5, STEEL * 0.6, M_METAL);
            }
            m.oriented_box(cab - y * 4.0, x * 14.0, y * 18.0, z * 9.0, paint, M_PAINT);
            m.oriented_box(cab + y * 8.0, x * 14.2, y * 2.0, z * 9.2, LAMP * 0.5, M_GLOW);
            beam(m, cab, cab + y * 36.0, 1.8, paint, M_PAINT);
        }
        (_, Env::Rust) => {
            // Steinernes Tor, dahinter Tafelberge
            arch(m, b, face.y.atan2(face.x) + PI * 0.5, 56.0, 118.0, rng, rust);
            mesa(m, b - z * 40.0 - x * 40.0, 24.0, 74.0, rng, rust * 0.9);
            mesa(m, b - z * 34.0 + x * 44.0, 20.0, 98.0, rng, rust * 1.05);
        }
        ("Kranballett", _) => {
            // Drei Kräne tragen gemeinsam einen Schiffsbug
            let c = b + y * 96.0;
            for k in 0..3 {
                let d = polar(k as f32 / 3.0 * TAU + 0.5);
                let (f, t) = (b + d * 66.0, b + d * 60.0 + y * 170.0);
                lattice(m, f - y * 6.0, 11.0, 176.0, 7, Vec3::new(0.6, 0.2, 0.05));
                beam(m, t + d * 16.0, b + y * 170.0, 3.0, Vec3::new(0.6, 0.2, 0.05), M_PAINT);
                beam(m, t + y * 3.4, b + y * 173.4, 0.4, LAMP, M_GLOW);
                beam(m, b + d * 12.0 + y * 168.0, c + d * 12.0, 0.4, STEEL, M_METAL);
                m.boxed(t + y * 12.0, Vec3::splat(2.0), Vec3::new(7.0, 0.5, 0.2), M_GLOW);
                for h in [0.3f32, 0.62, 0.92] {
                    lathe(m, f + y * 170.0 * h, Quat::IDENTITY, &[(13.0 - 8.0 * h, 0.0), (13.0 - 8.0 * h, 2.2)], 8, M_GLOW, |_, _| ACCENT);
                }
            }
            boat(m, c - y * 4.0, 46.0, rng, Vec3::new(0.85, 0.14, 0.07));
            hoop(m, c - y * 13.0, Vec3::X, Vec3::Z, 14.0, 0.5, 0.5, 24, |_| (LAMP, M_GLOW));
        }
        (_, Env::Night) => {
            // Werft: Spanten eines Riesenschiffs unter Flutlicht
            let hull = Vec3::new(0.85, 0.3, 0.1);
            let deck = (road - 8.0).max(14.0);
            let b = b + y * deck;
            for k in 0..13 {
                let t = k as f32 / 12.0 * 2.0 - 1.0;
                let w = 34.0 * (1.0 - t.abs().powi(3) * 0.9);
                let o = b + x * t * 72.0;
                let q = |a: f32| o + z * a.sin() * w + y * (58.0 - 50.0 * a.cos().max(0.0).powf(0.6));
                for j in 0..12 {
                    let a = |j: i32| j as f32 / 12.0 * PI - PI * 0.5;
                    beam(m, q(a(j)), q(a(j + 1)), 1.3, hull, M_PAINT);
                }
                // Lichtkante auf jeder zweiten Spante, damit der Rumpf nachts lesbar ist
                if k % 2 == 0 {
                    for j in 0..12 {
                        let a = |j: i32| j as f32 / 12.0 * PI - PI * 0.5;
                        let out = |a: f32| q(a) + z * a.sin() * 1.8 - y * a.cos() * 1.8;
                        beam(m, out(a(j)), out(a(j + 1)), 0.35, ACCENT * 0.9, M_GLOW);
                    }
                }
                if k % 3 == 0 {
                    for s in [-1.0f32, 1.0] {
                        beam(m, o + z * s * 50.0, o + z * s * 50.0 + y * 88.0, 1.1, STEEL, M_METAL);
                        m.oriented_box(o + z * s * 49.0 + y * 88.0, x * 6.0, y * 1.6, z * 1.2, LAMP * 1.5, M_GLOW);
                    }
                }
            }
            beam(m, b - x * 72.0 + y * 8.0, b + x * 72.0 + y * 8.0, 3.0, hull, M_PAINT);
            for (s, h) in [(-1.0f32, 30.0), (1.0, 30.0), (-1.0, 57.0), (1.0, 57.0)] {
                beam(m, b - x * 50.0 + y * h + z * s * 32.0, b + x * 50.0 + y * h + z * s * 32.0, 1.2, hull, M_PAINT);
            }
            m.oriented_box(b - y * 2.0, x * 82.0, y * 4.0, z * 56.0, Vec3::splat(0.13), M_METAL);
            m.oriented_box(b - y * (deck * 0.5 + 10.0), x * 74.0, y * (deck * 0.5 + 5.0), z * 48.0, Vec3::new(0.12, 0.14, 0.17), M_FACADE);
            for s in [-1.0f32, 1.0] {
                beam(m, b - x * 82.0 + y * 2.4 + z * s * 56.0, b + x * 82.0 + y * 2.4 + z * s * 56.0, 0.5, LAMP, M_GLOW);
            }
        }
        (_, Env::Amber) => {
            // Tempelinsel im Ring aus Trümmern
            island(m, b + y * 20.0, 64.0, true, rng);
            let tilt = (x + y * 0.28).normalize();
            hoop(m, b + y * 62.0, tilt, z, 76.0, 1.6, 1.0, 72, |j| if j % 6 < 4 { (ACCENT * 1.3, M_GLOW) } else { (Vec3::new(0.86, 0.74, 0.55), M_PAINT) });
        }
        ("Nadelöhr", _) => {
            // Eisnadel mit Öhr
            let ice = Vec3::new(0.42, 0.74, 0.95);
            let c = b + y * 118.0;
            for s in [-1.0f32, 1.0] {
                let mut p = c - y * 62.0;
                for k in 1..=10 {
                    let a = k as f32 / 10.0 * PI;
                    let q = c + x * s * a.sin() * 30.0 - y * a.cos() * 62.0;
                    crystal(m, p, (q - p).normalize(), 11.0 - 0.5 * k as f32, (q - p).length() * 1.5, ice, M_ROCK);
                    p = q;
                }
            }
            crystal(m, c + y * 50.0, y, 13.0, 74.0, ice, M_ROCK);
            for s in [-1.0f32, 1.0] {
                crystal(m, c + y * 54.0 + x * s * 7.0, (y + x * s * 0.3).normalize(), 7.0, 40.0, ice, M_ROCK);
            }
            crystal(m, b - y * 14.0, y, 17.0, 92.0, ice, M_ROCK);
            hoop(m, c, x, y, 17.0, 0.9, 0.9, 40, |_| (ACCENT * 1.4, M_GLOW));
            cluster(m, b - y * 4.0, 58.0, 48.0, 11, rng, ice);
        }
        (_, Env::Ice) => {
            // Krone aus Kristallen um eine Station
            for k in 0..13 {
                let a = k as f32 / 13.0 * TAU;
                let h = if k % 2 == 0 { 128.0 } else { 82.0 };
                crystal(m, b + polar(a) * 54.0 - y * 8.0, (y + polar(a) * 0.24).normalize(), if k % 2 == 0 { 11.0 } else { 7.5 }, h, Vec3::new(0.42, 0.74, 0.95), M_ROCK);
            }
            hoop(m, b + y * 34.0, Vec3::X, Vec3::Z, 49.0, 1.2, 1.2, 60, |_| (ACCENT * 1.3, M_GLOW));
            dome(m, b, 26.0);
        }
        ("Sturmauge", _) => {
            // Auge: drei Ringe um einen leuchtenden Kern auf Pylonen
            let c = b + y * 80.0;
            hoop(m, c, x, y, 70.0, 4.5, 5.0, 72, |j| if j % 9 == 0 { (ACCENT * 1.4, M_GLOW) } else { (Vec3::splat(0.3), M_METAL) });
            hoop(m, c, (x + z * 0.5).normalize(), y, 50.0, 2.0, 2.4, 60, |j| if j % 5 == 0 { (LAMP, M_GLOW) } else { (Vec3::splat(0.4), M_METAL) });
            hoop(m, c, x, (y + z * 0.7).normalize(), 34.0, 1.2, 1.4, 48, |_| (ACCENT * 1.2, M_GLOW));
            let pr: [(f32, f32); 11] = std::array::from_fn(|i| { let a = i as f32 / 10.0 * PI; (a.sin() * 13.0, -a.cos() * 13.0) });
            lathe(m, c, Quat::IDENTITY, &pr, 20, M_GLOW, |_, _| Vec3::new(1.6, 4.4, 4.2));
            for s in [-1.0f32, 1.0] {
                lattice(m, b + x * s * 62.0 - y * 170.0, 18.0, 230.0, 7, Vec3::splat(0.32));
            }
        }
        (_, Env::Storm) => {
            // Hauptblitzableiter mit vier Trabanten und Leitungen
            let base = b - y * 90.0;
            coil(m, base, 30.0, 220.0);
            for k in 0..4 {
                let d = polar(k as f32 / 4.0 * TAU + 0.4) * 62.0;
                coil(m, base + d, 10.0, 150.0);
                beam(m, base + d + y * 168.0, base + y * 226.0, 0.5, STEEL, M_METAL);
            }
        }
    }
}

/// Alles direkt an der Bahn: Lichtmasten, Fahnen, Unterbau und Bandenstützen.
pub fn trackside(m: &mut Mesh, tr: &Track) {
    let n = tr.samples.len();
    let plain = |i: usize| {
        let s = &tr.samples[i % n];
        s.k == 0.0 && !s.gap && !s.tunnel
    };
    // Steht der Platz neben Abschnitt `i` frei von anderen Bahnteilen?
    let free = |i: usize, p: Vec3| {
        tr.samples.iter().enumerate().step_by(2).all(|(j, o)| {
            let apart = i.abs_diff(j).min(n - i.abs_diff(j));
            apart < 24 || (o.pos.y - p.y).abs() > 26.0 || Vec2::new(o.pos.x - p.x, o.pos.z - p.z).length() > o.half + 9.0
        })
    };
    let step = |d: f32| ((d / tr.step) as usize).max(1);
    // Unterbau: Kiel, Querträger und Stützen außen an der Bande
    for i in (0..n).step_by(step(12.0)) {
        let (s, e) = (&tr.samples[i], &tr.samples[(i + step(12.0)) % n]);
        if !(0..=step(12.0)).all(|d| plain(i + d)) {
            continue;
        }
        for side in [-0.42f32, 0.42] {
            beam(m, s.pos + s.r * side * s.half - s.u * 2.0, e.pos + e.r * side * e.half - e.u * 2.0, 0.7, STEEL * 0.8, M_METAL);
        }
        m.oriented_box(s.pos - s.u * 1.75, s.r * (s.half + 0.6), s.u * 0.4, s.t * 0.45, STEEL * 0.65, M_METAL);
        if s.rail {
            for side in [-1.0f32, 1.0] {
                m.oriented_box(s.pos + s.r * side * (s.half + 0.62) - s.u * 0.2, s.r * 0.16, s.u * 1.5, s.t * 0.4, STEEL, M_METAL);
            }
        }
    }
    // Lichtmasten abwechselnd links und rechts, dazwischen Fahnen
    let mut side = 1.0;
    for (k, i) in (step(120.0)..n - step(60.0)).step_by(step(64.0)).enumerate() {
        let s = &tr.samples[i];
        side = -side;
        let turn = s.kv.length();
        let foot = s.pos + s.r * side * (s.half + 1.9);
        if !(0..4).all(|d| plain(i + d)) || s.isle > 0.0 || s.u.y < 0.8 || turn > 1.0 / 430.0 || !free(i, foot) {
            continue;
        }
        if k % 4 == 3 {
            for d in 0..4 {
                let c = [Vec3::new(0.92, 0.3, 0.08), WHITE, Vec3::new(0.05, 0.45, 0.6), Vec3::new(0.95, 0.75, 0.12)][d];
                let p = foot + s.t * (d as f32 * 5.0 - 7.5) + s.r * side * 0.8;
                beam(m, p - s.u * 1.5, p + s.u * 8.2, 0.1, STEEL, M_METAL);
                let (a, b) = (p + s.u * 8.0, p + s.u * 3.2);
                let w = s.t * 1.9;
                m.quad(b, b + w, a + w * 0.72, a, c, M_PAINT);
                m.quad(a, a + w * 0.72, b + w, b, c, M_PAINT);
            }
            continue;
        }
        let mut p = foot - s.u * 1.6;
        for (x, y) in [(0.3f32, 4.0f32), (0.1, 8.0), (-1.0, 10.6), (-3.2, 11.6)] {
            let q = foot + s.r * side * x + s.u * y;
            beam(m, p, q, 0.2, STEEL, M_METAL);
            p = q;
        }
        m.oriented_box(p - s.r * side * 0.8, s.r * 1.3, s.u * 0.16, s.t * 0.55, STEEL, M_METAL);
        m.oriented_box(p - s.r * side * 0.8 - s.u * 0.2, s.r * 1.1, s.u * 0.06, s.t * 0.42, LAMP, M_GLOW);
    }
}

/// Gehäuse der Startampel. Das Licht darin zeichnet das Spiel.
pub fn lamp_boards(m: &mut Mesh, tr: &Track) {
    for (k, b) in start_lamps(tr).iter().enumerate() {
        let z = b.right.cross(b.up);
        let (w, h) = (b.size * 7.4, b.size * 1.55);
        // `z` zeigt zum Feld oder davon weg, je nach Händigkeit der Bahn: Blende auf beiden Seiten
        m.oriented_box(b.at, b.right * w, b.up * h, z * b.size * 0.35, Vec3::splat(0.035), M_METAL);
        for (o, x, y) in [(b.up * h, b.right * w, b.up * 0.07), (-b.up * h, b.right * w, b.up * 0.07), (b.right * w, b.right * 0.07, b.up * h), (-b.right * w, b.right * 0.07, b.up * h)] {
            m.oriented_box(b.at + o, x, y, z * b.size * 0.42, STEEL, M_METAL);
        }
        for j in 0..5 {
            let c = b.at + b.right * (b.size * 2.7 * (j as f32 - 2.0));
            for s in [-1.0f32, 1.0] {
                hoop(m, c + z * s * b.size * 0.4, b.right, b.up, b.size, b.size * 0.09, b.size * 0.12, 20, |_| (STEEL * 1.3, M_METAL));
            }
        }
        if k == 0 {
            for s in [-0.7f32, 0.7] {
                beam(m, b.at + b.right * w * s + b.up * h, b.at + b.right * w * s + b.up * (h + 2.4), 0.16, STEEL, M_METAL);
            }
        } else {
            beam(m, b.at - b.up * 11.0, b.at - b.up * h, 0.24, STEEL, M_METAL);
        }
    }
}

/// Tor über der Bahn: Doppelpfeiler, geschwungener Träger, Anzeigeband. Durchfahrt bleibt bei 9,98 m mal `big`.
pub fn gate(m: &mut Mesh, s: &crate::track::Sample, big: f32) -> Vec3 {
    let (w, h) = (s.half + 2.6, 11.0 * big);
    let deep = 1.0 + big * 0.5;
    let top = s.pos + s.u * h;
    for side in [-1.0f32, 1.0] {
        let out = s.r * side;
        for e in [-1.0f32, 1.0] {
            let t = s.t * e * deep;
            beam(m, s.pos + out * (w + 1.6) + t * 2.6 - s.u * 4.0, top + out * (w - 0.1) + t * 0.6, 0.55 * big, STEEL, M_METAL);
        }
        for k in 0..4 {
            let q = 0.16 + k as f32 * 0.22;
            let c = s.pos + out * (w + 1.0 - q) + s.u * h * q;
            m.oriented_box(c, s.r * 0.25, s.u * 0.25, s.t * deep * (2.2 - 1.6 * q), STEEL * 0.8, M_METAL);
        }
        m.oriented_box(s.pos + out * (w - 0.35) + s.u * h * 0.5, s.r * 0.07, s.u * h * 0.4, s.t * 0.3, Vec3::splat(-1.4), M_GLOW);
        // Flügel über dem Pfeiler
        beam(m, top + out * (w - 0.6) + s.u * 0.4 * big, top + out * (w + 3.4) + s.u * 3.0 * big, 0.5 * big, STEEL, M_METAL);
        beam(m, top + out * (w + 0.4) + s.u * 1.9 * big, top + out * (w + 3.4) + s.u * 3.7 * big, 0.1, Vec3::splat(-1.4), M_GLOW);
    }
    // Oberkante leicht gewölbt aus Teilstücken, Unterkante gerade
    const N: usize = 10;
    for k in 0..N {
        let q = |k: usize| (k as f32 / N as f32 * 2.0 - 1.0) * (w + 0.6);
        let (a, b) = (q(k), q(k + 1));
        let hi = |x: f32| (0.7 + 1.3 * (1.0 - (x / (w + 0.6)).powi(2))) * big;
        let c = (hi(a) + hi(b)) * 0.5;
        m.oriented_box(top + s.r * (a + b) * 0.5 + s.u * (c - 0.9 * big) * 0.5, s.r * (b - a) * 0.5, s.u * (c + 0.9 * big) * 0.5, s.t * deep * 1.1, if k % 2 == 0 { STEEL } else { STEEL * 0.85 }, M_METAL);
    }
    m.oriented_box(top - s.u * 0.95 * big, s.r * w * 0.9, s.u * 0.07, s.t * deep * 0.3, Vec3::splat(-1.4), M_GLOW);
    if big < 1.2 {
        // Leuchtfelder auf der Anfahrseite, zur Mitte hin breiter
        for k in -3i32..=3 {
            let c = top + s.r * (k as f32 * w * 0.17) + s.u * 0.45 - s.t * (deep * 1.1 + 0.05);
            m.oriented_box(c, s.r * w * (0.066 - 0.01 * k.abs() as f32), s.u * 0.34, s.t * 0.04, ACCENT * 0.8, M_GLOW);
        }
    }
    top
}
