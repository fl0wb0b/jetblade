//! Geräusche: aus Trommel-, Becken- und Gitarrenaufnahmen geschichtet, dazu Rauschen und Schwingungen.
use crate::band::{Bank, Hit};
use crate::dsp::*;
use std::f32::consts::TAU;

struct Fx<'a> {
    b: &'a Bank,
    o: St,
    r: Rng,
}

fn soft(x: f32) -> f32 {
    x / (1.0 + x.abs().powf(2.5)).powf(0.4)
}

impl Fx<'_> {
    fn hit(&mut self, c: char, i: usize, at: f32, rate: f32, g: f32) {
        let set: &Vec<Hit> = &self.b.dr[&c];
        let h = &set[i % set.len()];
        let a = (at * SR) as usize;
        for k in 0..self.o.len().saturating_sub(a) {
            let p = k as f32 * rate;
            if p as usize + 4 > h.l.len() {
                break;
            }
            self.o[a + k][0] += rd(&h.l, p) * g;
            self.o[a + k][1] += rd(&h.r, p) * g;
        }
    }
    /// Rauschen durch ein wanderndes Filter, links und rechts verschieden.
    fn noise(&mut self, at: f32, len: f32, g: f32, q: f32, mode: usize, f: impl Fn(f32) -> f32, e: impl Fn(f32) -> f32) {
        let mut s = [Svf::default(); 2];
        let a = (at * SR) as usize;
        for k in 0..(len * SR) as usize {
            if a + k >= self.o.len() {
                break;
            }
            let t = k as f32 / SR;
            for c in 0..2 {
                self.o[a + k][c] += s[c].run(self.r.n(), f(t), q)[mode] * g * e(t);
            }
        }
    }
    /// Schwingung mit wandernder Tonhöhe; `fm` macht sie metallisch.
    fn tone(&mut self, at: f32, len: f32, g: f32, fm: (f32, f32), f: impl Fn(f32) -> f32, e: impl Fn(f32) -> f32) {
        let a = (at * SR) as usize;
        let (mut p, mut m) = (0.0f32, 0.0f32);
        for k in 0..(len * SR) as usize {
            if a + k >= self.o.len() {
                break;
            }
            let t = k as f32 / SR;
            let h = f(t) / SR;
            p = (p + h).fract();
            m = (m + h * fm.0).fract();
            let v = (TAU * (p + fm.1 * e(t) * (TAU * m).sin())).sin() * g * e(t);
            self.o[a + k][0] += v;
            self.o[a + k][1] += v;
        }
    }
    /// Angeschlagene Stahlplatte: viele unharmonische Eigenschwingungen, hohe klingen kürzer.
    fn plate(&mut self, at: f32, len: f32, g: f32, size: f32, damp: f32) {
        for (k, m) in MODES.into_iter().enumerate() {
            let h = 1.0 + 0.02 * self.r.n();
            let (side, w) = (0.5 + 0.35 * self.r.n(), 0.32 / (1.0 + 0.16 * k as f32) * (0.6 + 0.8 * self.r.u()));
            let (f0, fall) = (m * size * h, damp * (1.0 + 0.32 * k as f32));
            let a = (at * SR) as usize;
            let mut p = self.r.u();
            for i in 0..(len * SR) as usize {
                if a + i >= self.o.len() {
                    break;
                }
                let t = i as f32 / SR;
                // verbogenes Blech verstimmt sich beim Ausklingen
                p = (p + f0 * (1.0 + 0.012 * d(t, 18.0)) / SR).fract();
                let y = (TAU * p).sin() * w * g * d(t, fall) * (t * 6000.0).min(1.0);
                self.o[a + i][0] += y * (1.0 - side);
                self.o[a + i][1] += y * side;
            }
        }
    }
    /// Kratzen: dichte Folge kleiner Brüche, `rate` je Sekunde, durch die Eigenschwingungen gefärbt.
    fn grit(&mut self, at: f32, len: f32, g: f32, rate: f32, e: impl Fn(f32) -> f32) {
        let n = (len * SR) as usize;
        let x = scrape(&mut self.r, n, rate, 1.0);
        let a = (at * SR) as usize;
        for (i, y) in x.iter().enumerate() {
            if a + i < self.o.len() {
                let v = e(i as f32 / SR) * g;
                self.o[a + i] = [self.o[a + i][0] + y[0] * v, self.o[a + i][1] + y[1] * v];
            }
        }
    }
    /// angeschlagener Gitarrenton (roh)
    fn strum(&self, notes: &[f32], len: f32, total: f32) -> Vec<f32> {
        let mut d = vec![0.0f32; (total * SR) as usize];
        for (j, &m) in notes.iter().enumerate() {
            let (s, r) = self.b.guitar(j % 2, false, m, j);
            for k in 0..(len * SR) as usize {
                let a = k + j * 260;
                if a < d.len() {
                    d[a] += rd(s, k as f32 * r) * 0.6 * ((len - k as f32 / SR) * 30.0).min(1.0);
                }
            }
        }
        d
    }
    fn sat(&mut self, g: f32) {
        for x in &mut self.o {
            *x = [soft(x[0] * g), soft(x[1] * g)];
        }
    }
    fn hall(&mut self, secs: f32, g: f32) {
        let h = reverb(&self.o, secs, 0.35, 0.008);
        mix(&mut self.o, &h, g);
    }
    fn end(mut self, peak: f32) -> St {
        let p = self.o.iter().fold(1e-6f32, |a, x| a.max(x[0].abs()).max(x[1].abs()));
        let n = self.o.len();
        for (i, x) in self.o.iter_mut().enumerate() {
            let f = ((n - i) as f32 / (0.08 * SR)).min(1.0) * peak / p;
            *x = [x[0] * f, x[1] * f];
        }
        self.o
    }
}

/// Eigenfrequenzen einer gespannten Stahlplatte in Hz.
const MODES: [f32; 11] = [212.0, 347.0, 511.0, 783.0, 1129.0, 1562.0, 2141.0, 2897.0, 3764.0, 5023.0, 6630.0];

/// Metall schleift auf Metall: Haften und Rutschen regt die Platte unregelmäßig an.
fn scrape(r: &mut Rng, n: usize, rate: f32, size: f32) -> St {
    let mut out: St = vec![[0.0; 2]; n];
    for c in 0..2 {
        let mut res: Vec<Bq> = MODES.iter().map(|m| Bq::bp(m * size * (1.0 + 0.03 * r.n()), 14.0)).collect();
        let (mut hp, mut lp) = (Bq::hp(900.0, 0.7), Bq::lp(7500.0, 0.7));
        let (mut grip, mut goal, mut left, mut push) = (0.5f32, 0.5f32, 0usize, 0.0f32);
        for y in out.iter_mut() {
            if left == 0 {
                goal = 0.15 + 0.85 * r.u() * r.u();
                left = (SR / rate * (0.3 + 2.2 * r.u())) as usize + 1;
                push += (0.4 + 0.6 * r.u()) * goal * if r.u() < 0.5 { -1.0 } else { 1.0 };
            }
            left -= 1;
            grip += (goal - grip) * 0.02;
            push *= 0.86;
            let x = push + 0.30 * r.n() * grip;
            let body: f32 = res.iter_mut().enumerate().map(|(k, b)| b.run(x) * (1.0 - 0.05 * k as f32)).sum();
            y[c] = soft(4.2 * body + 0.22 * lp.run(hp.run(r.n())) * grip * grip);
        }
    }
    out
}

fn d(t: f32, k: f32) -> f32 {
    (-t * k).exp()
}
/// weich an, weich aus
fn arc(t: f32, a: f32, len: f32) -> f32 {
    (t / a).min(1.0) * (1.0 - t / len).max(0.0).powf(1.5)
}

pub fn all(b: &Bank) -> Vec<(String, St)> {
    let mut v: Vec<(String, St)> = vec![];
    let fx = |len: f32, seed: u32| Fx { b, o: vec![[0.0; 2]; (len * SR) as usize], r: Rng(seed | 1) };

    // Startampel: tiefer, satter Ton mit Anschlag; beim Los eine Oktave höher mit Becken und Druckwelle
    let mut f = fx(0.7, 11);
    f.tone(0.0, 0.5, 0.7, (2.0, 0.22), |_| 392.0, |t| d(t, 6.0) * (t * 800.0).min(1.0));
    f.tone(0.0, 0.5, 0.35, (1.0, 0.1), |_| 196.0, |t| d(t, 7.0));
    f.hit('1', 0, 0.0, 1.0, 0.45);
    f.hall(0.8, 0.25);
    v.push(("beep".into(), f.end(0.75)));
    let mut f = fx(2.2, 12);
    for m in [392.0, 587.3, 784.0, 1174.7] {
        f.tone(0.0, 1.6, 0.28, (2.0, 0.25), move |_| m, |t| d(t, 2.6) * (t * 800.0).min(1.0));
    }
    f.hit('C', 1, 0.0, 1.0, 0.5);
    f.hit('K', 1, 0.0, 0.8, 0.9);
    f.noise(0.0, 1.2, 0.5, 0.8, 0, |t| 400.0 + 3500.0 * d(t, 3.0), |t| d(t, 3.5));
    f.hall(1.4, 0.3);
    v.push(("go".into(), f.end(0.9)));

    // Schub: Schlag, Zündung, dann langer Strahl mit fallender Tonhöhe
    let mut f = fx(2.4, 21);
    f.hit('K', 2, 0.0, 0.62, 1.3);
    f.hit('4', 2, 0.0, 0.55, 0.9);
    f.tone(0.0, 0.9, 1.1, (0.5, 0.05), |t| 38.0 + 120.0 * d(t, 9.0), |t| d(t, 3.6));
    f.noise(0.0, 2.2, 1.5, 0.9, 0, |t| 500.0 + 6500.0 * d(t, 2.6), |t| arc(t, 0.006, 2.2) * (0.35 + 0.65 * d(t, 3.0)));
    f.noise(0.0, 1.6, 0.9, 5.0, 1, |t| 700.0 + 2600.0 * d(t, 3.4), |t| arc(t, 0.03, 1.6));
    f.sat(1.7);
    f.tone(0.02, 1.3, 0.12, (1.5, 0.3), |t| 380.0 + 1300.0 * (1.0 - d(t, 3.0)), |t| arc(t, 0.08, 1.3));
    f.hall(1.2, 0.16);
    v.push(("boost".into(), f.end(0.92)));

    // Boostplatte: kurzer, heller Zug nach oben
    let mut f = fx(1.1, 31);
    f.noise(0.0, 0.9, 1.0, 3.0, 1, |t| 600.0 + 6000.0 * (t / 0.5).min(1.0).powi(2), |t| arc(t, 0.05, 0.9));
    for (i, m) in [330.0f32, 495.0, 660.0].into_iter().enumerate() {
        f.tone(0.0, 0.7, 0.26, (3.0, 0.12), move |t| m * (1.0 + 0.9 * (t / 0.3).min(1.0)), move |t| arc(t, 0.01 + 0.02 * i as f32, 0.7));
    }
    f.hit('K', 0, 0.0, 0.75, 0.8);
    f.sat(1.3);
    f.hall(0.9, 0.2);
    v.push(("pad".into(), f.end(0.8)));

    // Zusammenstoß: tiefer Schlag, verbogenes Blech, Splitter
    for i in 0..3usize {
        let mut f = fx(1.3, 41 + i as u32);
        f.hit('4', i, 0.0, 0.85 - 0.1 * i as f32, 1.0);
        f.hit('S', i, 0.0, 0.62 + 0.06 * i as f32, 0.7);
        f.hit('N', i, 0.0, 0.42 + 0.07 * i as f32, 0.55);
        for (k, m) in [1.0f32, 1.47, 2.09, 2.56, 3.33].into_iter().enumerate() {
            let b0 = 210.0 + 40.0 * i as f32;
            f.tone(0.0, 0.8, 0.16, (1.41, 0.3), move |_| b0 * m, move |t| d(t, 9.0 + 4.0 * k as f32));
        }
        f.noise(0.0, 0.25, 1.1, 0.7, 0, |t| 900.0 + 5000.0 * d(t, 40.0), |t| d(t, 24.0));
        f.sat(2.2);
        f.hall(0.7, 0.12);
        v.push((format!("hit{i}"), f.end(0.92)));
    }
    // Leitplanke, leichter Kontakt: Blech tickt an, kratzt kurz und schwingt nach
    for i in 0..3usize {
        let mut f = fx(1.0, 51 + i as u32);
        f.hit('N', i, 0.0, 0.9 + 0.12 * i as f32, 0.35);
        f.hit('K', i, 0.0, 1.05, 0.5);
        f.plate(0.0, 0.9, 0.55, 1.0 + 0.09 * i as f32, 7.0);
        f.grit(0.0, 0.42, 0.8, 420.0, |t| arc(t, 0.003, 0.42));
        f.sat(1.5);
        f.hall(0.5, 0.08);
        v.push((format!("rail{i}"), f.end(0.8)));
    }
    // Harter Einschlag in die Wand: Masse, reißendes Blech, dann Splitter
    for i in 0..3usize {
        let mut f = fx(2.2, 151 + i as u32);
        let low = 1.0 - 0.08 * i as f32;
        f.hit('K', i, 0.0, 0.50 * low, 1.5);
        f.hit('4', i + 1, 0.0, 0.44 * low, 1.2);
        f.hit('S', i, 0.004, 0.46 * low, 0.8);
        f.hit('N', i + 2, 0.012, 0.38, 0.5);
        f.tone(0.0, 0.5, 1.1, (0.5, 0.1), |t| 34.0 + 62.0 * d(t, 16.0), |t| d(t, 7.5));
        f.plate(0.0, 1.8, 1.0, 0.52 * low, 3.4);
        f.plate(0.05, 1.2, 0.5, 0.83, 5.5);
        f.grit(0.01, 0.55, 1.6, 900.0, |t| d(t, 6.0));
        f.noise(0.0, 0.3, 1.5, 0.7, 0, |t| 500.0 + 5200.0 * d(t, 26.0), |t| d(t, 15.0));
        for k in 0..14 {
            let (at, up, g) = (0.12 + f.r.u().powf(1.5) * 1.3, 1.7 + 2.6 * f.r.u(), 0.05 + 0.13 * f.r.u());
            f.plate(at, 0.35, g, up, 16.0);
            if k % 6 == 0 {
                f.hit('N', k, at, 1.1 + 0.02 * k as f32, 0.08);
            }
        }
        f.sat(2.1);
        f.hall(0.9, 0.12);
        v.push((format!("crash{i}"), f.end(0.95)));
    }
    // Triebwerk zündet: dumpfes Wumm, die Flamme läuft an
    let mut f = fx(1.1, 161);
    f.hit('K', 2, 0.0, 0.48, 0.9);
    f.tone(0.0, 0.5, 0.9, (0.5, 0.05), |t| 42.0 + 50.0 * d(t, 14.0), |t| d(t, 8.0));
    f.noise(0.0, 1.0, 1.4, 0.8, 0, |t| 260.0 + 2600.0 * (t / 0.09).min(1.0) * d(t, 4.0), |t| arc(t, 0.03, 1.0));
    f.sat(1.6);
    v.push(("ignite".into(), f.end(0.8)));
    // Tunnelmund: Druckstoß auf die Ohren und Luft, die vorbeischlägt
    let mut f = fx(1.5, 171);
    f.tone(0.0, 0.7, 1.0, (0.5, 0.0), |t| 30.0 + 34.0 * d(t, 9.0), |t| arc(t, 0.02, 0.7));
    f.noise(0.0, 1.0, 1.3, 1.1, 1, |t| 240.0 + 900.0 * (-((t - 0.10) * 9.0).powi(2)).exp(), |t| (-((t - 0.13) * 6.5).powi(2)).exp());
    f.hall(1.6, 0.4);
    v.push(("portal".into(), f.end(0.7)));
    // Aufsetzen nach dem Sprung
    let mut f = fx(0.9, 61);
    f.hit('K', 3, 0.0, 0.55, 1.2);
    f.hit('4', 1, 0.0, 0.62, 0.8);
    f.noise(0.0, 0.6, 0.8, 0.8, 0, |t| 300.0 + 1800.0 * d(t, 14.0), |t| d(t, 7.0));
    f.sat(1.6);
    v.push(("land".into(), f.end(0.85)));

    // Explosion: Druckschlag, Feuerball, Trümmer
    let mut f = fx(4.2, 71);
    f.hit('K', 1, 0.0, 0.42, 1.4);
    f.hit('4', 3, 0.0, 0.34, 1.4);
    f.hit('S', 3, 0.0, 0.40, 0.8);
    f.hit('C', 2, 0.02, 0.36, 0.7);
    f.tone(0.0, 2.0, 1.3, (0.5, 0.2), |t| 27.0 + 75.0 * d(t, 5.0), |t| d(t, 1.9));
    f.noise(0.0, 3.6, 2.2, 0.7, 0, |t| 90.0 + 5200.0 * d(t, 4.2), |t| d(t, 1.35));
    f.noise(0.12, 2.6, 1.4, 0.8, 0, |t| 130.0 + 1500.0 * d(t, 2.2), |t| arc(t, 0.05, 2.6));
    for k in 0..26 {
        let (at, fq, g) = (0.18 + f.r.u().powf(1.6) * 2.4, 900.0 + f.r.u() * 4200.0, 0.5 * f.r.u() + 0.1);
        f.noise(at, 0.06, g, 6.0, 1, move |_| fq, |t| d(t, 70.0));
        if k % 5 == 0 {
            f.hit('N', k, at, 0.7 + 0.5 * (k as f32 / 26.0), 0.12);
        }
    }
    f.sat(2.0);
    f.hall(2.4, 0.22);
    v.push(("boom".into(), f.end(0.95)));

    // Seitenangriff: Luft wird durchschnitten
    let mut f = fx(0.8, 81);
    f.noise(0.0, 0.5, 1.6, 1.8, 1, |t| 350.0 + 2600.0 * (-((t - 0.12) * 14.0).powi(2)).exp(), |t| (-((t - 0.13) * 9.0).powi(2)).exp());
    f.tone(0.0, 0.4, 0.6, (0.5, 0.2), |t| 70.0 + 110.0 * d(t, 12.0), |t| d(t, 9.0));
    f.sat(1.5);
    f.hall(0.7, 0.15);
    v.push(("ram".into(), f.end(0.75)));
    // Gegner zieht vorbei
    let mut f = fx(1.3, 82);
    f.noise(0.0, 1.2, 1.3, 1.2, 1, |t| 420.0 + 900.0 / (1.0 + (8.0 * (t - 0.45)).exp()), |t| (-((t - 0.42) * 4.5).powi(2)).exp());
    f.tone(0.0, 1.2, 0.5, (2.01, 0.5), |t| 120.0 + 95.0 / (1.0 + (10.0 * (t - 0.45)).exp()), |t| (-((t - 0.42) * 5.0).powi(2)).exp());
    f.sat(1.6);
    v.push(("pass".into(), f.end(0.7)));

    // Rundenwechsel: gezupfte Gitarre im Raum; letzte Runde: Akkordschlag; Sieg: kurze Fanfare
    let lead = |g: f32| Tone { gain: g, tight: 160.0, mid: 0.5, air: 700.0, off: 1.0 };
    let play = |f: &mut Fx, ev: &[(f32, f32, &[f32])], total: f32, g: f32| {
        let mut m = vec![0.0f32; (total * SR) as usize];
        for (at, len, n) in ev {
            let s = f.strum(n, *len, total);
            let a = (at * SR) as usize;
            for k in 0..m.len() - a {
                m[a + k] += s[k];
            }
        }
        let l = amp(&m, &lead(g));
        let r = amp(&m, &Tone { off: 1.07, ..lead(g * 0.8) });
        for (k, x) in f.o.iter_mut().enumerate().take(l.len()) {
            // rechts minimal später: breit, aber mittig
            *x = [x[0] + l[k] * 0.55, x[1] + if k > 330 { r[k - 330] * 0.55 } else { 0.0 }];
        }
    };
    let mut f = fx(1.6, 91);
    f.tone(0.0, 0.5, 0.4, (3.0, 0.10), |_| 880.0, |t| d(t, 7.0) * (t * 900.0).min(1.0));
    f.tone(0.11, 1.2, 0.5, (3.0, 0.10), |_| 1318.5, |t| d(t, 3.6) * (t * 900.0).min(1.0));
    f.tone(0.11, 1.2, 0.2, (1.0, 0.0), |_| 659.3, |t| d(t, 3.6));
    f.hall(1.6, 0.35);
    v.push(("lap".into(), f.end(0.6)));
    let mut f = fx(2.4, 92);
    play(&mut f, &[(0.0, 0.16, &[52.0, 59.0, 64.0]), (0.18, 0.16, &[55.0, 62.0, 67.0]), (0.36, 1.5, &[57.0, 64.0, 69.0, 73.0])], 2.3, 9.0);
    f.hit('S', 1, 0.0, 1.0, 0.35);
    f.hit('S', 2, 0.18, 1.0, 0.35);
    f.hit('C', 1, 0.36, 1.0, 0.4);
    f.hit('K', 1, 0.36, 0.9, 0.7);
    f.hall(1.4, 0.2);
    v.push(("final".into(), f.end(0.75)));
    let mut f = fx(4.6, 93);
    play(
        &mut f,
        &[(0.0, 0.15, &[57.0, 64.0, 69.0]), (0.17, 0.15, &[57.0, 64.0, 69.0]), (0.34, 0.15, &[57.0, 64.0, 69.0]), (0.51, 0.5, &[62.0, 69.0, 74.0, 78.0]), (1.02, 0.33, &[60.0, 67.0, 72.0, 76.0]), (1.36, 0.33, &[64.0, 71.0, 76.0]), (1.70, 2.4, &[57.0, 64.0, 69.0, 73.0, 76.0])],
        4.4,
        8.0,
    );
    for (i, t) in [0.0f32, 0.17, 0.34].into_iter().enumerate() {
        f.hit('S', i, t, 1.0, 0.35);
    }
    for t in [0.51f32, 1.02, 1.36, 1.70] {
        f.hit('K', 1, t, 0.95, 0.6);
        f.hit(if t > 1.5 { 'C' } else { 'D' }, 1, t, 1.0, 0.35);
    }
    f.hall(1.8, 0.22);
    v.push(("win".into(), f.end(0.8)));

    // Menü: kurz und trocken
    let mut f = fx(0.12, 101);
    f.tone(0.0, 0.09, 0.8, (2.7, 0.35), |t| 520.0 + 500.0 * d(t, 160.0), |t| d(t, 55.0) * (t * 2500.0).min(1.0));
    f.noise(0.0, 0.02, 0.5, 1.5, 1, |_| 4200.0, |t| d(t, 260.0));
    v.push(("click".into(), f.end(0.4)));
    let mut f = fx(0.6, 102);
    f.tone(0.0, 0.14, 0.6, (2.0, 0.25), |_| 587.3, |t| d(t, 22.0) * (t * 2000.0).min(1.0));
    f.tone(0.055, 0.5, 0.7, (2.0, 0.22), |_| 880.0, |t| d(t, 9.0) * (t * 2000.0).min(1.0));
    f.hit('K', 0, 0.0, 1.2, 0.5);
    f.hall(0.7, 0.2);
    v.push(("pick".into(), f.end(0.55)));

    // Absturz: Wind und absinkendes Triebwerk
    let mut f = fx(2.4, 111);
    f.noise(0.0, 2.2, 1.4, 1.6, 1, |t| 1900.0 * d(t, 1.1) + 180.0, |t| arc(t, 0.15, 2.2));
    f.tone(0.0, 2.2, 0.6, (1.5, 0.6), |t| 420.0 * d(t, 1.25) + 40.0, |t| arc(t, 0.03, 2.2));
    f.tone(0.0, 2.2, 0.4, (0.5, 0.4), |t| 210.0 * d(t, 1.25) + 28.0, |t| arc(t, 0.03, 2.2));
    f.sat(1.5);
    f.hall(1.8, 0.25);
    v.push(("fall".into(), f.end(0.8)));
    // Energie knapp: doppelter, dumpfer Alarm
    let mut f = fx(0.42, 121);
    for t0 in [0.0f32, 0.15] {
        f.tone(t0, 0.11, 0.6, (1.0, 0.35), |_| 698.5, |t| (t * 400.0).min(1.0) * ((0.11 - t) * 90.0).clamp(0.0, 1.0));
        f.tone(t0, 0.11, 0.4, (1.0, 0.35), |_| 554.4, |t| (t * 400.0).min(1.0) * ((0.11 - t) * 90.0).clamp(0.0, 1.0));
    }
    f.hall(0.5, 0.12);
    v.push(("warn".into(), f.end(0.5)));

    // Lautheit je Geräusch nach Wichtigkeit
    for (n, s) in &mut v {
        let l = match n.trim_end_matches(char::is_numeric) {
            "boom" => -9.0,
            "boost" => -11.0,
            "hit" => -12.0,
            "crash" => -12.0,
            "ignite" => -18.0,
            "portal" => -16.0,
            "win" | "go" => -14.0,
            "final" | "pad" | "ram" | "fall" => -15.0,
            "beep" | "land" => -16.0,
            "rail" | "lap" => -17.5,
            "pass" | "pick" => -19.0,
            "warn" => -21.0,
            _ => -24.0,
        };
        *s = norm(std::mem::take(s), l);
    }
    // ==== Schleifen ====
    v.extend(loops());
    v
}

/// nahtlos machen: das Ende in einen Vorlauf überblenden
fn seam(mut x: St, n: usize) -> St {
    let l = x.len() - n;
    for i in 0..n {
        let k = i as f32 / n as f32;
        let (a, b) = ((k * TAU / 4.0).sin(), (k * TAU / 4.0).cos());
        for c in 0..2 {
            x[i][c] = x[i][c] * a + x[l + i][c] * b;
        }
    }
    x.truncate(l);
    x
}

fn norm(mut x: St, target: f32) -> St {
    level(&mut x, target);
    let p = x.iter().fold(0.0f32, |a, v| a.max(v[0].abs()).max(v[1].abs()));
    if p > 0.98 {
        limit(&mut x, 0.95);
    }
    x
}

/// Brenner: tiefes Grollen, fauchender Strahl und das Reißen überlauter Verbrennung.
fn burner() -> St {
    let x = (0.5 * SR) as usize;
    let n = (4.0 * SR) as usize + x;
    let mut r = Rng(8831);
    let mut o: St = vec![[0.0; 2]; n];
    // Grollen und Knistern kommen aus der Mitte, das Fauchen ist breit
    let (mut low, mut sub, mut slow, mut gust) = (Bq::lp(170.0, 0.9), Bq::hp(34.0, 0.7), 0.0f32, 0.5f32);
    let (mut tear, mut snap, mut wait) = (Bq::hp(650.0, 0.7), 0.0f32, 0usize);
    let mut body = [[Bq::bp(310.0, 0.8), Bq::bp(820.0, 0.7), Bq::bp(2100.0, 0.8)], [Bq::bp(335.0, 0.8), Bq::bp(870.0, 0.7), Bq::bp(2240.0, 0.8)]];
    for y in o.iter_mut() {
        slow += (r.n() - slow) * 0.0006;
        gust += ((0.5 + 22.0 * slow).clamp(0.0, 1.0) - gust) * 0.002;
        if wait == 0 {
            // wenige große, viele kleine Risse: steiler Anstieg, weicher Abfall
            snap += 0.25 + 1.9 * r.u().powi(5);
            wait = (SR / 170.0 * (0.1 + 2.4 * r.u() * r.u())) as usize + 1;
        }
        wait -= 1;
        snap *= 0.955;
        let core = 3.4 * sub.run(low.run(r.n())) * (0.75 + 0.5 * gust) + 0.75 * tear.run(snap) * (0.4 + 0.9 * gust);
        for c in 0..2 {
            let s = r.n();
            let b = &mut body[c];
            y[c] = soft(1.3 * (core + (1.5 * b[0].run(s) + 0.9 * b[1].run(s) + 0.42 * b[2].run(s)) * (0.7 + 0.6 * gust)));
        }
    }
    seam(o, x)
}

fn loops() -> Vec<(String, St)> {
    let mut v = vec![];
    v.push(("burner".into(), norm(burner(), -15.0)));
    let x = (0.5 * SR) as usize;
    let mut r = Rng(7717);
    v.push(("scrape".into(), norm(seam(scrape(&mut r, (4.0 * SR) as usize + x, 210.0, 0.8), x), -15.0)));
    // Kern: pulsierendes Grollen. Alle Frequenzen passen ganzzahlig in vier Sekunden.
    let n = (4.0 * SR) as usize;
    let mut r = Rng(5551);
    let mut core = [vec![0.0f32; n], vec![0.0f32; n]];
    for (c, out) in core.iter_mut().enumerate() {
        for h in 1..=36 {
            // Grundton 64 Hz mit halben Ordnungen wie bei ungleich zündenden Kammern
            for (half, w) in [(0.0f32, 1.0f32), (0.5, 0.38)] {
                let f0 = 64.0 * (h as f32 - half);
                if f0 < 20.0 {
                    continue;
                }
                for det in [-1.0f32, 0.0, 1.0] {
                    let f = ((f0 + det * (0.25 + 0.05 * h as f32)) * 4.0).round() / 4.0;
                    // zwei Resonanzen des Gehäuses
                    let res = 1.0 + 2.4 * (-((f - 190.0) / 80.0).powi(2)).exp() + 1.8 * (-((f - 610.0) / 170.0).powi(2)).exp() + 0.9 * (-((f - 1450.0) / 300.0).powi(2)).exp();
                    let g = w * res / (h as f32).powf(1.05) * (0.7 + 0.6 * r.u());
                    let p = r.u();
                    for (i, o) in out.iter_mut().enumerate() {
                        *o += (TAU * (f * i as f32 / SR + p).fract()).sin() * g;
                    }
                }
            }
        }
        for (i, o) in out.iter_mut().enumerate() {
            let t = i as f32 / SR;
            let am = 1.0 + 0.22 * (TAU * 16.0 * t + c as f32 * 0.7).sin() + 0.12 * (TAU * 9.5 * t).sin();
            *o *= 0.10 * am;
        }
    }
    let core: Vec<Vec<f32>> = core
        .iter()
        .map(|c| {
            // doppelt durchlaufen, damit auch die Filter eingeschwungen sind
            let mut d: Vec<f32> = c.iter().chain(c.iter()).copied().collect();
            d = drive(&d, |x| soft(x * 1.9));
            eq(&mut d, &[Bq::hp(38.0, 0.7), Bq::lp(4200.0, 0.7)]);
            d[n..].to_vec()
        })
        .collect();
    v.push(("engine".into(), norm(core[0].iter().zip(&core[1]).map(|(a, b)| [a * 0.8 + b * 0.2, b * 0.8 + a * 0.2]).collect(), -16.0)));

    // Turbine: enges Bündel hoher Töne, das leicht schwebt
    let mut t: St = vec![[0.0; 2]; n];
    for (k, f) in [880.0f32, 884.5, 1320.0, 1763.25, 2217.5, 2640.5, 3528.0, 4405.25].into_iter().enumerate() {
        let (p, g, w) = (r.u(), 1.0 / (1.0 + 0.55 * k as f32), (1.0 + (k % 3) as f32) * 0.5);
        for (i, o) in t.iter_mut().enumerate() {
            let s = i as f32 / SR;
            let v = (TAU * (f * s + p + 0.35 * (TAU * w * s).sin() / TAU * 3.0).fract()).sin() * g * (1.0 + 0.3 * (TAU * (w + 1.0) * s + p * 6.0).sin());
            let q = if k % 2 == 0 { 0.65 } else { 0.35 };
            o[0] += v * q;
            o[1] += v * (1.0 - q);
        }
    }
    v.push(("turbine".into(), norm(t, -20.0)));

    // Fahrtwind und Strahl: gefärbtes Rauschen
    let mut mk = |f: &dyn Fn(f32, f32) -> (f32, f32), add: f32, target: f32| -> St {
        let x = (0.5 * SR) as usize;
        let mut o: St = vec![[0.0; 2]; n + x];
        for c in 0..2 {
            let (mut a, mut b, mut low) = (Svf::default(), Svf::default(), 0.0f32);
            let mut w = 0.0f32;
            for (i, y) in o.iter_mut().enumerate() {
                let t = i as f32 / SR;
                w += (r.n() - w) * 0.0009;
                let (fq, q) = f(t, w * 30.0);
                let s = r.n();
                low += (s - low) * 0.02;
                y[c] = a.run(s, fq, q)[1] + 0.5 * b.run(s, fq * 2.7, q)[1] + low * add;
            }
        }
        norm(seam(o, x), target)
    };
    v.push(("wind".into(), mk(&|_, w| (700.0 * (1.0 + 0.35 * w.clamp(-1.0, 1.0)), 0.7), 1.0, -18.0)));
    let mut j = mk(&|_, w| (330.0 * (1.0 + 0.2 * w.clamp(-1.0, 1.0)), 0.8), 5.0, -14.0);
    for x in &mut j {
        *x = [soft(x[0] * 2.4), soft(x[1] * 2.4)];
    }
    v.push(("jet".into(), norm(j, -14.0)));
    // Ladezone: weicher Dreiklang mit Flimmern
    let mut c: St = vec![[0.0; 2]; n];
    for (k, f) in [220.0f32, 330.0, 440.0, 554.25, 880.0, 1108.5].into_iter().enumerate() {
        for (i, o) in c.iter_mut().enumerate() {
            let s = i as f32 / SR;
            let a = (0.6 + 0.4 * (TAU * (4.0 + k as f32) * s).sin()) / (1.0 + k as f32 * 0.5);
            o[0] += (TAU * (f * s).fract()).sin() * a;
            o[1] += (TAU * ((f + 0.5) * s).fract()).sin() * a;
        }
    }
    v.push(("charge".into(), norm(c, -20.0)));
    v
}
