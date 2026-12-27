//! Die Band: lädt die Aufnahmen und spielt eine Komposition ein.
use crate::dsp::*;
use crate::songs::*;
use std::collections::HashMap;
use std::f32::consts::{PI, TAU};
use std::path::Path;

pub fn load(p: &Path) -> Option<Vec<f32>> {
    if p.extension()? == "flac" {
        let mut r = claxon::FlacReader::open(p).ok()?;
        let k = 1.0 / (1i64 << (r.streaminfo().bits_per_sample - 1)) as f32;
        Some(r.samples().map(|s| s.unwrap_or(0) as f32 * k).collect())
    } else {
        let mut r = hound::WavReader::open(p).ok()?;
        let sp = r.spec();
        let ch = sp.channels as usize;
        let v: Vec<f32> = match sp.sample_format {
            hound::SampleFormat::Float => r.samples::<f32>().map(|s| s.unwrap_or(0.0)).collect(),
            _ => {
                let k = 1.0 / (1i64 << (sp.bits_per_sample - 1)) as f32;
                r.samples::<i32>().map(|s| s.unwrap_or(0) as f32 * k).collect()
            }
        };
        Some(v.chunks(ch).map(|c| c[0]).collect())
    }
}

fn onset(b: &[f32], rel: f32) -> usize {
    let p = b.iter().fold(0.0f32, |a, x| a.max(x.abs()));
    b.iter().position(|x| x.abs() > p * rel).unwrap_or(0)
}

/// Mehrere Mikrofone zu einem Schlag gemischt.
#[derive(Clone)]
pub struct Hit {
    pub l: Vec<f32>,
    pub r: Vec<f32>,
}

pub struct Bank {
    pub dr: HashMap<char, Vec<Hit>>,
    /// (Farbe, kurz?, Ton, Variante)
    gt: Vec<(usize, bool, f32, Vec<Vec<f32>>)>,
    bs: Vec<(f32, Vec<Vec<f32>>)>,
}

impl Bank {
    pub fn open(dir: &Path) -> Bank {
        let mut b = Bank { dr: HashMap::new(), gt: vec![], bs: vec![] };
        for (ci, col) in ["black", "green"].into_iter().enumerate() {
            for (short, k) in [(false, "o"), (true, "s")] {
                for m in 36..90 {
                    let v: Vec<Vec<f32>> = (1..3).filter_map(|r| load(&dir.join(format!("gt/{col}_{k}_{m}_{r}.wav")))).map(|s| trim(s, 5.0)).collect();
                    if !v.is_empty() {
                        b.gt.push((ci, short, tuned(&v[0], m, !short), v));
                    }
                }
            }
        }
        for m in 24..56 {
            let v: Vec<Vec<f32>> = (1..3).filter_map(|r| load(&dir.join(format!("bs/{m}_{r}.wav")))).map(|s| trim(s, 3.0)).collect();
            if !v.is_empty() {
                b.bs.push((tuned(&v[0], m, true), v));
            }
        }
        let room = |b: &[Bq]| b.to_vec();
        let oh = room(&[Bq::hp(220.0, 0.7), Bq::hs(8000.0, 2.0)]);
        let am = room(&[Bq::hp(110.0, 0.7), Bq::pk(420.0, 1.0, -4.0)]);
        let cym = room(&[Bq::hp(320.0, 0.7), Bq::pk(3200.0, 1.0, -2.0), Bq::hs(9000.0, 2.5)]);
        // (Zeichen, Trommel, Nummern, Nahmikrofone mit Pegel und Klang, Raum oben, Raum hinten, Länge)
        type Mic = (&'static str, f32, f32, Vec<Bq>);
        let kick = |n: &'static str| -> Vec<Mic> {
            vec![
                (n, 1.0, 0.0, vec![Bq::hp(32.0, 0.8), Bq::pk(62.0, 1.1, 5.0), Bq::pk(330.0, 0.8, -9.0), Bq::pk(4200.0, 0.9, 9.0), Bq::hs(9000.0, 3.0)]),
                ("Trigger", 0.0, 0.0, vec![]),
            ]
        };
        let sn: Vec<Mic> = vec![
            ("Snare_top", 1.0, 0.0, vec![Bq::hp(110.0, 0.7), Bq::pk(205.0, 1.3, 4.0), Bq::pk(700.0, 1.0, -4.0), Bq::pk(4800.0, 0.8, 5.0), Bq::hs(9000.0, 3.0)]),
            ("Snare_bottom", 0.55, 0.0, vec![Bq::hp(400.0, 0.7), Bq::hs(6000.0, 4.0)]),
        ];
        let tom = |n: &'static str, p: f32, f: f32| -> Vec<Mic> { vec![(n, 1.0, p, vec![Bq::hp(55.0, 0.7), Bq::pk(f, 1.2, 5.0), Bq::pk(480.0, 0.9, -7.0), Bq::pk(4200.0, 0.9, 6.0)])] };
        let hat: Vec<Mic> = vec![("Hihat", 1.0, -0.35, vec![Bq::hp(420.0, 0.7), Bq::pk(3000.0, 1.0, -2.0), Bq::hs(9000.0, 3.0)])];
        let ride: Vec<Mic> = vec![("RideR", 1.0, 0.4, vec![Bq::hp(420.0, 0.7), Bq::hs(8000.0, 2.0)])];
        let set: Vec<(char, &str, Vec<usize>, Vec<Mic>, f32, f32, f32)> = vec![
            ('K', "KdrumR", vec![22, 23, 24, 26, 27], kick("KdrumR"), 0.10, 0.35, 0.55),
            ('k', "KdrumL", vec![21, 22, 23, 24, 25], kick("KdrumL"), 0.10, 0.35, 0.55),
            ('S', "Snare", vec![50, 51, 52, 53, 54, 55, 56], sn.clone(), 0.55, 0.9, 1.2),
            ('s', "Snare", vec![12, 14], sn, 0.5, 0.6, 0.7),
            ('H', "HihatClosed", vec![16, 18, 19, 20, 21, 22], hat.clone(), 0.6, 0.0, 0.4),
            ('O', "HihatOpen", vec![14, 15, 16, 17], hat, 0.7, 0.0, 1.0),
            ('C', "CrashL", vec![7, 8, 9], vec![], 1.0, 0.7, 4.0),
            ('D', "CrashR", vec![8, 9, 10], vec![], 1.0, 0.7, 4.0),
            ('N', "China", vec![8, 9, 10], vec![], 1.0, 0.6, 2.5),
            ('R', "RideR", vec![5, 6, 7, 8], ride.clone(), 0.6, 0.0, 1.6),
            ('B', "RideRBell", vec![5, 6, 7], ride, 0.6, 0.0, 1.8),
            ('1', "Tom1", vec![6, 7, 8, 9], tom("Tom1", -0.55, 150.0), 0.4, 0.7, 1.3),
            ('2', "Tom2", vec![6, 7, 8, 9], tom("Tom2", -0.15, 120.0), 0.4, 0.7, 1.4),
            ('3', "Tom3", vec![6, 7, 8, 9], tom("Tom3", 0.3, 95.0), 0.4, 0.7, 1.5),
            ('4', "Tom4", vec![6, 7, 8, 9], tom("Tom4", 0.65, 75.0), 0.4, 0.7, 1.7),
        ];
        for (c, name, nums, mics, go, ga, len) in set {
            let n = (len * SR) as usize;
            let mut hits = vec![];
            for i in nums {
                let get = |m: &str| load(&dir.join(format!("dr/{name}_{i}_{m}.flac")));
                let (Some(ol), Some(or)) = (get("OHL"), get("OHR")) else { continue };
                let main = mics.first().and_then(|m| get(m.0)).unwrap_or_else(|| ol.clone());
                let at = onset(&main, 0.08).saturating_sub(40);
                let cut = |v: Vec<f32>, e: &[Bq]| -> Vec<f32> {
                    let mut v: Vec<f32> = v.into_iter().skip(at).take(n).collect();
                    v.resize(n, 0.0);
                    eq(&mut v, e);
                    v
                };
                let mut h = Hit { l: vec![0.0; n], r: vec![0.0; n] };
                let mut add = |v: &[f32], g: f32, p: f32| {
                    let a = (p + 1.0) * PI / 4.0;
                    // gegen Auslöschung: Mikrofone, die gegenphasig stehen, umdrehen
                    let w = 700.min(n);
                    let dot: f32 = (0..w).map(|k| (h.l[k] + h.r[k]) * v[k]).sum();
                    let g = if dot < 0.0 && p.abs() < 0.9 { -g } else { g };
                    for k in 0..n {
                        h.l[k] += v[k] * g * a.cos() * 1.414;
                        h.r[k] += v[k] * g * a.sin() * 1.414;
                    }
                };
                for (m, g, p, e) in &mics {
                    if *g > 0.0 {
                        if let Some(v) = get(m) {
                            add(&cut(v, e), *g, *p);
                        }
                    }
                }
                let cy = mics.is_empty();
                let e = if cy { &cym } else { &oh };
                add(&cut(ol, e), go, -0.95);
                add(&cut(or, e), go, 0.95);
                if ga > 0.0 {
                    if let (Some(a), Some(b)) = (get("AmbL"), get("AmbR")) {
                        add(&cut(a, &am), ga, -0.95);
                        add(&cut(b, &am), ga, 0.95);
                    }
                }
                let pk = h.l.iter().chain(&h.r).fold(1e-6f32, |a, x| a.max(x.abs()));
                let fade = (0.12 * SR) as usize;
                for k in 0..n {
                    let e = ((n - k) as f32 / fade.min(n / 3) as f32).min(1.0) / pk;
                    h.l[k] *= e;
                    h.r[k] *= e;
                }
                hits.push(h);
            }
            assert!(!hits.is_empty(), "keine Aufnahme für {name}");
            b.dr.insert(c, hits);
        }
        b
    }

    pub fn guitar(&self, col: usize, short: bool, m: f32, v: usize) -> (&[f32], f32) {
        let g = self.gt.iter().filter(|g| g.0 == col && g.1 == short).min_by_key(|g| ((g.2 - m).abs() * 100.0) as i32).unwrap();
        (&g.3[v % g.3.len()], ((m - g.2) / 12.0).exp2())
    }
    pub fn bass(&self, m: f32, v: usize) -> (&[f32], f32) {
        let g = self.bs.iter().min_by_key(|g| ((g.0 - m).abs() * 100.0) as i32).unwrap();
        (&g.1[v % g.1.len()], ((m - g.0) / 12.0).exp2())
    }

    /// Gemessene Stimmung aller Aufnahmen ausgeben.
    pub fn check(&self) {
        let l: Vec<String> = self.gt.iter().map(|g| format!("{:.2}", g.2)).collect();
        println!("Gitarren: {}", l.join(" "));
        println!("Bass: {}", self.bs.iter().map(|g| format!("{:.2}", g.0)).collect::<Vec<_>>().join(" "));
    }
}

/// Der wirkliche Ton einer Aufnahme rund um ihren Sollton.
fn tuned(s: &[f32], m: i32, long: bool) -> f32 {
    let m = m as f32;
    let (a, z) = if long { (0.2, 0.62) } else { (0.012, 0.10) };
    let (a, z) = ((a * SR) as usize, (z * SR) as usize);
    if s.len() < z {
        return m;
    }
    let a = &s[a..z];
    let mut best = (f32::MIN, 0.0f32);
    for c in -30..=30 {
        let o = c as f32 * 0.02;
        let d = if long { 2.0 } else { 1.0 } * SR / hz(m + o);
        let (mut x, mut e) = (0.0, 1e-9);
        for i in 1..a.len().saturating_sub(d as usize + 4) {
            let y = rd(a, i as f32 + d);
            x += a[i] * y;
            e += a[i] * a[i] + y * y;
        }
        if x / e > best.0 {
            best = (x / e, o);
        }
    }
    m + best.1
}

fn trim(s: Vec<f32>, max: f32) -> Vec<f32> {
    let p = s.iter().fold(1e-6f32, |a, x| a.max(x.abs()));
    let a = onset(&s, 0.04).saturating_sub(60);
    let mut v: Vec<f32> = s[a..].iter().take((max * SR) as usize).map(|x| x / p).collect();
    let n = v.len();
    for k in 0..2000.min(n) {
        v[n - 1 - k] *= k as f32 / 2000.0;
    }
    v
}

pub struct Take {
    pub mix: St,
    /// Sprungziel und Ende der Schleife in Abtastwerten
    pub from: usize,
    pub to: usize,
    pub stems: Vec<(&'static str, f32)>,
}

/// Ein Ton aus einer Aufnahme: `rate(t)` ist die Abspielgeschwindigkeit, `env(t)` die Hüllkurve.
fn lay(out: &mut [f32], at: f32, s: &[f32], skip: f32, len: f32, mut rate: impl FnMut(f32) -> f32, mut env: impl FnMut(f32) -> f32) {
    let a = (at * SR).max(0.0) as usize;
    let mut p = skip * SR;
    for i in 0..(len * SR) as usize {
        if a + i >= out.len() || p as usize + 4 >= s.len() {
            break;
        }
        let t = i as f32 / SR;
        out[a + i] += rd(s, p) * env(t);
        p += rate(t);
    }
}

pub fn perform(b: &Bank, so: &Song, id: usize) -> Take {
    let step = 60.0 / so.bpm / 4.0;
    // Einmal ganz, dann noch einmal zwei Takte des Wiederholungsteils: so nimmt die Schleife alle Nachklänge mit.
    let mut order: Vec<(usize, usize)> = so.secs.iter().enumerate().map(|(i, s)| (i, s.bars)).collect();
    order.push((so.back, 3));
    let bars: usize = order.iter().map(|o| o.1).sum();
    let total = (bars as f32 * 16.0 * step * SR) as usize;
    let mut rng = Rng(0x9E37_79B9 ^ (id as u32 + 1).wrapping_mul(7_368_787));
    let menu = id == 0;

    let mut dr: HashMap<&str, St> = ["kick", "snare", "tom", "cym"].into_iter().map(|k| (k, vec![[0.0; 2]; total])).collect();
    let mut gt = [vec![0.0f32; total], vec![0.0f32; total]];
    let mut ld = [vec![0.0f32; total], vec![0.0f32; total]];
    let mut bs = vec![0.0f32; total];
    let mut pads: St = vec![[0.0; 2]; total];
    let mut plucks: St = vec![[0.0; 2]; total];
    let mut synth: St = vec![[0.0; 2]; total];
    let mut clean = [vec![0.0f32; total], vec![0.0f32; total]];

    let mut rr = 0usize;
    let mut bar0 = 0usize;
    for (oi, &(si, nb)) in order.iter().enumerate() {
        let sec = &so.secs[si];
        for bar in 0..nb {
            let t0 = (bar0 + bar) as f32 * 16.0 * step;
            let ch = sec.chords[bar % sec.chords.len()];
            // tief halten: der Grundton wandert höchstens eine Quinte nach oben
            let base = so.root + if ch > 7 { ch - 12 } else { ch };
            let root = if base < 36 { base + 12 } else { base };

            // ---- Schlagzeug
            let last = bar + 1 == sec.bars && nb == sec.bars;
            let pat = drums(if last { sec.fill } else { sec.drums[bar % sec.drums.len()] });
            let mut feet = 0;
            let mut hit = |c: char, k: usize, acc: char, rng: &mut Rng| {
                let bus = match c {
                    'K' => "kick",
                    'S' => "snare",
                    '1'..='4' => "tom",
                    _ => "cym",
                };
                let ghost = c == 'S' && acc == 'o';
                let set = &b.dr[&if ghost { 's' } else if c == 'K' && feet % 2 == 1 { 'k' } else { c }];
                feet += (c == 'K') as usize;
                let h = &set[(rng.u() * set.len() as f32) as usize % set.len()];
                let g = match (c, acc) {
                    (_, 'o') => 0.35,
                    ('H' | 'R', 'X') => 0.62,
                    ('H' | 'R', _) => 0.40,
                    ('O', _) => 0.50,
                    ('B', _) => 0.55,
                    ('N', _) => 0.50,
                    ('D', _) if sec.drums.len() < 9 && acc == 'x' => 0.50,
                    ('C', _) => 0.85,
                    (_, 'X') => 1.0,
                    _ => 0.88,
                } * (0.95 + 0.1 * rng.u());
                let a = ((t0 + k as f32 * step + rng.n() * 0.0012).max(0.0) * SR) as usize;
                let o = dr.get_mut(bus).unwrap();
                for i in 0..h.l.len().min(total.saturating_sub(a)) {
                    o[a + i][0] += h.l[i] * g;
                    o[a + i][1] += h.r[i] * g;
                }
            };
            for (c, steps) in pat {
                for (k, x) in steps.chars().enumerate().filter(|x| x.1 != '.') {
                    hit(*c, k, x, &mut rng);
                }
            }
            if bar == 0 && sec.drums[0] != "still" || bar == 4 && sec.bars == 8 && !menu {
                hit(if bar == 0 { 'C' } else { 'D' }, 0, 'X', &mut rng);
            }

            // ---- Begleitgitarren und Bass
            let line: Vec<char> = sec.riff[bar % sec.riff.len()].chars().collect();
            let mut k = 0;
            while k < 16 {
                let c = line[k];
                if c == '-' || c == '.' {
                    k += 1;
                    continue;
                }
                let l = 1 + line[k + 1..].iter().take_while(|&&x| x == '.').count();
                let at = t0 + k as f32 * step;
                let (iv, kind) = match c {
                    'x' => (0, 0),
                    '0'..='9' => (c as i32 - 48, 2),
                    'a'..='h' => (c as i32 - 87, 2),
                    'A'..='T' => (c as i32 - 65, 1),
                    _ => panic!("unbekannt {c}"),
                };
                rr += 1;
                for side in 0..2 {
                    let late = rng.u() * 0.009 + side as f32 * 0.002;
                    let vel = 0.9 + rng.u() * 0.15;
                    let g = &mut gt[side];
                    match kind {
                        0 => {
                            // Handballen auf den Saiten: kurz, dumpf, druckvoll
                            for (iv, q) in [(0.0, 1.0), (7.0, 0.45)] {
                                let (s, r) = b.guitar(side, true, root as f32 + iv, rr);
                                lay(g, at + late, s, 0.0, step * 1.6, |_| r, |t| vel * q * 1.1 * (-t * 17.0).exp() * ((step * 1.6 - t) * 150.0).min(1.0));
                                let (s, r) = b.guitar(side, false, root as f32 + iv, rr);
                                lay(g, at + late, s, 0.0, step * 0.95, |_| r, |t| vel * q * 0.75 * (-t * 21.0).exp() * ((step * 0.95 - t) * 250.0).clamp(0.0, 1.0));
                            }
                        }
                        1 => {
                            let (s, r) = b.guitar(side, false, (root + iv) as f32, rr);
                            let n = l as f32 * step * 0.97;
                            lay(g, at + late, s, 0.0, n, |_| r, |t| vel * 1.15 * ((n - t) * 200.0).clamp(0.0, 1.0));
                        }
                        _ => {
                            let n = l as f32 * step * if l == 1 { 0.72 } else { 0.96 };
                            let m = (root + iv) as f32;
                            for (j, (iv, q)) in [(0.0, 1.0), (7.0, 0.85), (12.0, 0.6)].into_iter().enumerate() {
                                let (s, r) = b.guitar(side, false, m + iv, rr + j);
                                let r = r * (1.0 + rng.n() * 0.0012);
                                lay(g, at + late + j as f32 * 0.0045, s, 0.0, n, |_| r, |t| vel * q * 0.8 * ((n - t) * 110.0).clamp(0.0, 1.0));
                            }
                        }
                    }
                }
                let bm = (root + iv - 12) as f32;
                let bm = if bm < 25.0 { bm + 12.0 } else { bm };
                let (s, r) = b.bass(bm, rr);
                let n = if kind == 0 { step * 0.9 } else { l as f32 * step * 0.95 };
                lay(&mut bs, at + 0.002, s, 0.0, n, |_| r, |t| 0.95 * ((n - t) * 90.0).clamp(0.0, 1.0));
                k += l;
            }
            // ruhige Teile: Bass allein
            if line.iter().all(|&c| c == '-') && !(sec.keys == Keys::Clean && oi == 0) {
                for (k, l) in [(0usize, 6usize), (6, 4), (10, 6)] {
                    let (s, r) = b.bass(if root - 12 < 28 { root } else { root - 12 } as f32, k);
                    let n = l as f32 * step * 0.93;
                    lay(&mut bs, t0 + k as f32 * step, s, 0.0, n, |_| r, |t| 0.85 * ((n - t) * 60.0).clamp(0.0, 1.0));
                }
            }

            // ---- Tasten
            let deg = so.scale.iter().position(|&x| x == ch.rem_euclid(12));
            let third = match deg {
                Some(d) => (so.scale[(d + 2) % 7] - so.scale[d]).rem_euclid(12),
                _ => 4,
            };
            let third = if ch % 12 == 7 && so.scale == [0, 2, 3, 5, 7, 8, 10] { 4 } else { third };
            let mid = (so.root + ch).rem_euclid(12) + 60;
            let mid = if mid > 66 { mid - 12 } else { mid } as f32;
            let len = 16.0 * step;
            match sec.keys {
                Keys::None => {}
                Keys::Pad | Keys::Organ => {
                    for (j, iv) in [-12.0, 0.0, third as f32, 7.0, 12.0].into_iter().enumerate() {
                        let f = hz(mid + iv);
                        let a = (t0 * SR) as usize;
                        let mut ph: Vec<f32> = (0..6).map(|_| rng.u()).collect();
                        let (mut fl, mut fr) = (Svf::default(), Svf::default());
                        let organ = sec.keys == Keys::Organ;
                        for i in 0..((len + 0.25) * SR) as usize {
                            if a + i >= total {
                                break;
                            }
                            let t = i as f32 / SR;
                            let env = (t * if organ { 60.0 } else { 7.0 }).min(1.0) * ((len + 0.25 - t) * 4.0).clamp(0.0, 1.0);
                            let (mut l, mut r);
                            if organ {
                                // Zugriegel 8', 5 1/3', 4', 2' und schneller Lautsprecher
                                let w = (TAU * 6.7 * (t + t0)).sin();
                                (l, r) = (0.0, 0.0);
                                for (h, g) in [(1.0, 1.0), (1.5, 0.6), (2.0, 0.7), (4.0, 0.35), (6.0, 0.16)] {
                                    let v = (TAU * (f * h * (t + t0) + 0.10 * w * h)).sin() * g;
                                    l += v * (1.0 + 0.25 * w);
                                    r += v * (1.0 - 0.25 * w);
                                }
                                l *= 0.05;
                                r *= 0.05;
                            } else {
                                (l, r) = (0.0, 0.0);
                                for (n, p) in ph.iter_mut().enumerate() {
                                    let d = [0.9935, 0.9968, 0.9992, 1.0011, 1.0037, 1.0068][n];
                                    *p = (*p + f * d / SR).fract();
                                    let v = 2.0 * *p - 1.0;
                                    if n % 2 == 0 { l += v } else { r += v }
                                }
                                let cut = 900.0 + 1500.0 * (0.5 - 0.5 * (TAU * t / (len * 2.0)).cos()) + 300.0 * j as f32;
                                l = fl.run(l * 0.055, cut, 0.8)[0];
                                r = fr.run(r * 0.055, cut, 0.8)[0];
                            }
                            pads[a + i][0] += l * env;
                            pads[a + i][1] += r * env;
                        }
                    }
                }
                Keys::Arp => {
                    let seq = [0.0, 12.0, 7.0, 12.0 + third as f32, 0.0, 19.0, 12.0, 7.0, 24.0, 12.0, 7.0, 12.0 + third as f32, 0.0, 19.0, 12.0 + third as f32, 7.0];
                    for (k, iv) in seq.into_iter().enumerate() {
                        let f = hz(mid + iv);
                        let a = ((t0 + k as f32 * step) * SR) as usize;
                        let mut fl = Svf::default();
                        let open = 0.5 - 0.5 * (TAU * (bar as f32 + k as f32 / 16.0) / 8.0).cos();
                        let p = ((k % 4) as f32 - 1.5) * 0.35;
                        for i in 0..(0.34 * SR) as usize {
                            if a + i >= total {
                                break;
                            }
                            let t = i as f32 / SR;
                            let s = (2.0 * (f * t).fract() - 1.0) + (2.0 * (f * 1.006 * t + 0.3).fract() - 1.0) + if (f * 0.5 * t).fract() < 0.5 { 0.6 } else { -0.6 };
                            let v = fl.run(s, 350.0 + (900.0 + 4200.0 * open) * (-t * 13.0).exp(), 2.2)[0] * 0.16 * (t * 700.0).min(1.0) * (-t * 9.0).exp();
                            plucks[a + i][0] += v * (1.0 - p);
                            plucks[a + i][1] += v * (1.0 + p);
                        }
                    }
                }
                Keys::Clean => {
                    let seq = [0.0, 7.0, 12.0, 12.0 + third as f32, 19.0, 12.0 + third as f32, 12.0, 7.0];
                    for (k, iv) in seq.into_iter().enumerate() {
                        for side in 0..2 {
                            let m = if mid - 12.0 + iv < 40.0 { mid + iv } else { mid - 12.0 + iv };
                            let (s, r) = b.guitar(side, false, m, k);
                            let n = (4.0 * step).max(0.5);
                            lay(&mut clean[side], t0 + k as f32 * 2.0 * step + rng.u() * 0.007, s, 0.0, n, |_| r, |t| (0.55 + 0.2 * ((k % 4 == 0) as i32 as f32)) * ((n - t) * 8.0).clamp(0.0, 1.0));
                        }
                    }
                }
            }
        }

        // ---- Melodie
        let notes = melody(sec.lead, sec.bars);
        let snap = |m: i32, d: i32| -> i32 {
            // Tonleiterstufen verschieben; leiterfremde Töne an die nächste Stufe anlehnen
            let r = m - so.root;
            let (o, p) = (r.div_euclid(12), r.rem_euclid(12));
            let i = (0..7).min_by_key(|&i| (so.scale[i] - p).abs()).unwrap() as i32 + d;
            so.root + 12 * (o + i.div_euclid(7)) + so.scale[i.rem_euclid(7) as usize]
        };
        for v in 0..if sec.harm != 0 { 2 } else { 1 } {
            let mut prev = 0.0f32;
            for (ni, n) in notes.iter().enumerate() {
                if n.at / 16 >= nb {
                    break;
                }
                let m0 = n.midi + sec.oct;
                let m = if v == 1 { snap(m0, sec.harm) } else { m0 } as f32;
                let at = (bar0 * 16 + n.at) as f32 * step + rng.u() * 0.006 + v as f32 * 0.003;
                let held = notes.get(ni + 1).is_some_and(|x| x.tie && x.at == n.at + n.len);
                let len = n.len as f32 * step * if held { 1.0 } else if n.len > 2 { 0.97 } else { 0.92 } + if held { 0.012 } else { 0.0 };
                let from = if n.tie { prev - m } else if n.bend { -2.0 } else { 0.0 };
                let (gl, long) = (if n.tie { 60.0 } else { 26.0 }, n.len >= 4);
                let ph = rng.u() * 0.6;
                let glide = move |t: f32| {
                    let b = from * (-t * gl).exp() + if n.bend && t < 0.05 { 0.0 } else { 0.0 };
                    let vib = if long { 0.28 * (TAU * 5.7 * t + ph).sin() * ((t - 0.16) * 5.0).clamp(0.0, 1.0) } else { 0.0 };
                    ((b + vib) / 12.0).exp2()
                };
                let skip = if n.tie { 0.07 } else { 0.0 };
                if so.synth_lead {
                    // zwei leicht verstimmte Sägezähne mit Oberoktave, singend gefiltert
                    let a = (at * SR) as usize;
                    let (mut p, mut q) = (rng.u(), rng.u());
                    let (mut fl, mut fr) = (Svf::default(), Svf::default());
                    for i in 0..((len + 0.06) * SR) as usize {
                        if a + i >= total {
                            break;
                        }
                        let t = i as f32 / SR;
                        let f = hz(m) * glide(t) / SR;
                        p = (p + f * 0.9975).fract();
                        q = (q + f * 1.0025).fract();
                        let e = (t * 250.0).min(1.0) * ((len + 0.06 - t) * 25.0).clamp(0.0, 1.0) * (0.75 + 0.25 * (-t * 7.0).exp());
                        let c = 1500.0 + 3300.0 * (-t * 6.0).exp();
                        let sq = |p: f32| if p < 0.5 { 0.5f32 } else { -0.5 };
                        let g = if v == 0 { 0.22 } else { 0.15 };
                        synth[a + i][0] += fl.run(2.0 * p - 1.0 + sq(q), c, 1.1)[0] * e * g;
                        synth[a + i][1] += fr.run(2.0 * q - 1.0 + sq(p), c, 1.1)[0] * e * g;
                    }
                }
                let (s, r) = b.guitar(v, false, m, ni);
                lay(&mut ld[v], at, s, skip, len, |t| r * glide(t), |t| (t * if n.tie { 160.0 } else { 900.0 }).min(1.0) * ((len - t) * 130.0).clamp(0.0, 1.0) * (1.0 + 0.6 * t.min(1.2)));
                prev = m;
            }
        }
        bar0 += nb;
    }

    // ==== Mischung ====
    let mut stems = vec![];
    let mut out: St = vec![[0.0; 2]; total];

    // Schlagzeug: jeder Bus eigener Klang, dann gemeinsam verdichtet
    let (mut kick, mut snare, tom, cym) = (dr.remove("kick").unwrap(), dr.remove("snare").unwrap(), dr.remove("tom").unwrap(), dr.remove("cym").unwrap());
    comp(&mut kick, -10.0, 4.0, 0.004, 0.06);
    comp(&mut snare, -12.0, 4.0, 0.005, 0.09);
    let mut drum: St = vec![[0.0; 2]; total];
    mix(&mut drum, &kick, 1.0);
    mix(&mut drum, &snare, 1.05);
    mix(&mut drum, &tom, 0.95);
    let mut send = snare.clone();
    mix(&mut send, &tom, 0.6);
    let plate = reverb(&send, if menu { 1.8 } else { 1.1 }, 0.35, 0.012);
    mix(&mut drum, &plate, if menu { 0.28 } else { 0.20 });
    let mut crush = drum.clone();
    comp(&mut crush, -28.0, 8.0, 0.002, 0.11);
    mix(&mut drum, &crush, 0.9);
    mix(&mut drum, &cym, 0.55);
    eq2(&mut drum, &[Bq::hs(9000.0, 1.0)]);
    level(&mut drum, if menu { -19.0 } else { -14.5 });

    // Begleitgitarren links und rechts, zwei verschiedene Gitarren und Boxen
    let heavy = gt[0].iter().any(|x| x.abs() > 0.01);
    if heavy {
        let g = std::thread::scope(|sc| {
            let h: Vec<_> = (0..2)
                .map(|i| {
                    let t = Tone { gain: if i == 0 { 15.0 } else { 13.0 }, tight: 125.0, mid: -1.5, air: 300.0 * i as f32, off: 1.0 + 0.06 * i as f32 };
                    let d = &gt[i];
                    sc.spawn(move || amp(d, &t))
                })
                .collect();
            h.into_iter().map(|x| x.join().unwrap()).collect::<Vec<_>>()
        });
        let mut r: St = pan(&g[0], -0.92);
        mix(&mut r, &pan(&g[1], 0.92), 1.0);
        eq2(&mut r, &[Bq::hp(85.0, 0.7), Bq::pk(3100.0, 0.9, -1.5)]);
        // Melodie macht sich Platz
        let mut e = 0.0f32;
        for i in 0..total {
            let x = ld[0][i].abs();
            e += (x - e) * if x > e { 0.004 } else { 0.00006 };
            let k = 1.0 - 0.22 * (e * 6.0).min(1.0);
            r[i] = [r[i][0] * k, r[i][1] * k];
        }
        level(&mut r, if menu { -21.5 } else { -16.8 });
        stems.push(("Gitarren", lufs(&r)));
        mix(&mut out, &r, 1.0);
        mix(&mut out, &reverb(&r, 0.7, 0.5, 0.004), 0.05);
    }

    // Bass: sauber unten, angezerrt darüber
    {
        let mut lo = bs.clone();
        eq(&mut lo, &[Bq::hp(34.0, 0.8), Bq::pk(85.0, 1.0, 3.0), Bq::lp(260.0, 0.7)]);
        let mut hi = bs.clone();
        eq(&mut hi, &[Bq::hp(230.0, 0.7), Bq::pk(900.0, 0.8, 4.0)]);
        let mut hi = drive(&hi, |x| (x * 9.0).tanh());
        eq(&mut hi, &[Bq::lp(3400.0, 0.7), Bq::pk(700.0, 1.0, -2.0)]);
        let mut st: St = lo.iter().zip(&hi).map(|(a, b)| [a + b * 0.20; 2]).collect();
        comp(&mut st, -16.0, 5.0, 0.006, 0.10);
        // unter der Fußtrommel kurz nachgeben
        let mut e = 0.0f32;
        for i in 0..total {
            let k = kick[i][0].abs();
            e += (k - e) * if k > e { 0.02 } else { 0.0004 };
            let g = 1.0 - 0.45 * (e * 1.6).min(1.0);
            st[i] = [st[i][0] * g, st[i][1] * g];
        }
        level(&mut st, if menu { -20.5 } else { -18.5 });
        stems.push(("Bass", lufs(&st)));
        mix(&mut out, &st, 1.0);
    }

    stems.push(("Schlagzeug", lufs(&drum)));
    mix(&mut out, &drum, 1.0);

    // Melodie
    {
        let l: Vec<Vec<f32>> = std::thread::scope(|sc| {
            let h: Vec<_> = (0..2)
                .map(|i| {
                    let t = Tone { gain: if menu { 9.0 } else { 17.0 }, tight: 190.0, mid: 2.5, air: 500.0, off: 0.97 + 0.06 * i as f32 };
                    let d = &ld[i];
                    sc.spawn(move || if d.iter().any(|x| x.abs() > 0.001) { amp(d, &t) } else { vec![0.0; d.len()] })
                })
                .collect();
            h.into_iter().map(|x| x.join().unwrap()).collect()
        });
        let twin = l[1].iter().any(|x| x.abs() > 0.001);
        let mut st = pan(&l[0], if twin { -0.22 } else { -0.04 });
        mix(&mut st, &pan(&l[1], 0.34), 0.8);
        if so.synth_lead {
            level(&mut st, -24.0);
            level(&mut synth, -18.0);
            mix(&mut st, &synth, 1.0);
        }
        eq2(&mut st, &[Bq::hp(200.0, 0.7), Bq::pk(3000.0, 1.0, 1.0)]);
        let mut wet = echo(&st, step * 3.0, 0.42);
        let hall = reverb(&st, if menu { 2.6 } else { 1.9 }, 0.35, 0.03);
        mix(&mut wet, &hall, 0.62);
        mix(&mut st, &wet, if menu { 0.42 } else { 0.30 });
        level(&mut st, if menu { -17.5 } else { -15.8 });
        stems.push(("Melodie", lufs(&st)));
        mix(&mut out, &st, 1.0);
    }

    // Tasten und klare Gitarre
    if pads.iter().any(|x| x[0] != 0.0) {
        let h = reverb(&pads, 2.4, 0.3, 0.02);
        mix(&mut pads, &h, 0.5);
        eq2(&mut pads, &[Bq::hp(210.0, 0.7), Bq::pk(2600.0, 0.8, -2.0)]);
        level(&mut pads, if menu { -23.0 } else if so.secs[1].keys == Keys::Organ { -22.0 } else { -24.0 });
        stems.push(("Fläche", lufs(&pads)));
        mix(&mut out, &pads, 1.0);
    }
    if plucks.iter().any(|x| x[0] != 0.0) {
        let e = echo(&plucks, step * 3.0, 0.5);
        mix(&mut plucks, &e, 0.4);
        eq2(&mut plucks, &[Bq::hp(180.0, 0.7)]);
        level(&mut plucks, -21.0);
        stems.push(("Sequenz", lufs(&plucks)));
        mix(&mut out, &plucks, 1.0);
    }
    if clean[0].iter().any(|x| *x != 0.0) {
        let mut st: St = vec![[0.0; 2]; total];
        for (i, c) in clean.iter_mut().enumerate() {
            eq(c, &[Bq::hp(120.0, 0.7), Bq::pk(420.0, 0.9, -3.0), Bq::hs(3500.0, 3.0)]);
            // leichter Chorus
            let s = c.clone();
            for n in 1200..total {
                let d = 560.0 + 190.0 * (TAU * 0.6 * n as f32 / SR + i as f32 * 1.6).sin();
                c[n] = s[n] + 0.6 * rd(&s, n as f32 - d);
            }
            mix(&mut st, &pan(c, if i == 0 { -0.75 } else { 0.75 }), 1.0);
        }
        comp(&mut st, -20.0, 3.0, 0.01, 0.15);
        let mut wet = echo(&st, step * 3.0, 0.4);
        mix(&mut wet, &reverb(&st, 2.4, 0.3, 0.02), 0.7);
        mix(&mut st, &wet, 0.4);
        level(&mut st, -20.0);
        stems.push(("Klare Gitarre", lufs(&st)));
        mix(&mut out, &st, 1.0);
    }

    // ==== Abschluss ====
    eq2(&mut out, &[Bq::hp(30.0, 0.7), Bq::hs(7000.0, 1.5)]);
    comp(&mut out, -12.0, 2.0, 0.02, 0.18);
    level(&mut out, if menu { -15.0 } else { -11.8 });
    limit(&mut out, 0.89);

    let head: usize = so.secs[..so.back].iter().map(|s| s.bars).sum::<usize>() + 2;
    let body: usize = so.secs[so.back..].iter().map(|s| s.bars).sum();
    let at = |bars: usize| (bars as f32 * 16.0 * step * SR) as usize;
    let (from, to) = (at(head), at(head + body));
    // die letzten 60 ms in das überblenden, was vor dem Sprungziel liegt
    let x = 2646;
    for i in 0..x {
        let k = i as f32 / x as f32;
        for c in 0..2 {
            out[to - x + i][c] = out[to - x + i][c] * (1.0 - k) + out[from - x + i][c] * k;
        }
    }
    out.truncate(to);
    Take { mix: out, from, to, stems }
}
