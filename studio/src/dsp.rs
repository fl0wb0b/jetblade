//! Werkzeuge: Filter, Verstärker, Hall, Dynamik, Lautheit.
use std::f32::consts::PI;

pub const SR: f32 = 44_100.0;
pub type St = Vec<[f32; 2]>;

pub struct Rng(pub u32);
impl Rng {
    pub fn u(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / 16_777_216.0
    }
    pub fn n(&mut self) -> f32 {
        self.u() * 2.0 - 1.0
    }
}

pub fn db(x: f32) -> f32 {
    10f32.powf(x / 20.0)
}
pub fn hz(m: f32) -> f32 {
    440.0 * ((m - 69.0) / 12.0).exp2()
}

#[derive(Clone, Copy)]
pub struct Bq {
    b: [f32; 3],
    a: [f32; 2],
    z: [f32; 2],
}
impl Bq {
    fn mk(b0: f32, b1: f32, b2: f32, a0: f32, a1: f32, a2: f32) -> Bq {
        Bq { b: [b0 / a0, b1 / a0, b2 / a0], a: [a1 / a0, a2 / a0], z: [0.0; 2] }
    }
    fn w(f: f32, q: f32) -> (f32, f32) {
        let w = 2.0 * PI * (f / SR).min(0.49);
        (w.cos(), w.sin() / (2.0 * q))
    }
    pub fn lp(f: f32, q: f32) -> Bq {
        let (c, a) = Bq::w(f, q);
        Bq::mk((1.0 - c) / 2.0, 1.0 - c, (1.0 - c) / 2.0, 1.0 + a, -2.0 * c, 1.0 - a)
    }
    pub fn hp(f: f32, q: f32) -> Bq {
        let (c, a) = Bq::w(f, q);
        Bq::mk((1.0 + c) / 2.0, -1.0 - c, (1.0 + c) / 2.0, 1.0 + a, -2.0 * c, 1.0 - a)
    }
    pub fn bp(f: f32, q: f32) -> Bq {
        let (c, a) = Bq::w(f, q);
        Bq::mk(a, 0.0, -a, 1.0 + a, -2.0 * c, 1.0 - a)
    }
    pub fn pk(f: f32, q: f32, g: f32) -> Bq {
        let (c, a) = Bq::w(f, q);
        let k = 10f32.powf(g / 40.0);
        Bq::mk(1.0 + a * k, -2.0 * c, 1.0 - a * k, 1.0 + a / k, -2.0 * c, 1.0 - a / k)
    }
    pub fn hs(f: f32, g: f32) -> Bq {
        let (c, a) = Bq::w(f, 0.707);
        let k = 10f32.powf(g / 40.0);
        let s = 2.0 * k.sqrt() * a;
        Bq::mk(
            k * ((k + 1.0) + (k - 1.0) * c + s),
            -2.0 * k * ((k - 1.0) + (k + 1.0) * c),
            k * ((k + 1.0) + (k - 1.0) * c - s),
            (k + 1.0) - (k - 1.0) * c + s,
            2.0 * ((k - 1.0) - (k + 1.0) * c),
            (k + 1.0) - (k - 1.0) * c - s,
        )
    }
    #[allow(dead_code)]
    pub fn ls(f: f32, g: f32) -> Bq {
        let (c, a) = Bq::w(f, 0.707);
        let k = 10f32.powf(g / 40.0);
        let s = 2.0 * k.sqrt() * a;
        Bq::mk(
            k * ((k + 1.0) - (k - 1.0) * c + s),
            2.0 * k * ((k - 1.0) - (k + 1.0) * c),
            k * ((k + 1.0) - (k - 1.0) * c - s),
            (k + 1.0) + (k - 1.0) * c + s,
            -2.0 * ((k - 1.0) + (k + 1.0) * c),
            (k + 1.0) + (k - 1.0) * c - s,
        )
    }
    #[inline]
    pub fn run(&mut self, x: f32) -> f32 {
        let y = self.b[0] * x + self.z[0];
        self.z[0] = self.b[1] * x - self.a[0] * y + self.z[1];
        self.z[1] = self.b[2] * x - self.a[1] * y;
        y
    }
}

pub fn eq(b: &mut [f32], st: &[Bq]) {
    let mut st = st.to_vec();
    for x in b.iter_mut() {
        for s in &mut st {
            *x = s.run(*x);
        }
    }
}
pub fn eq2(b: &mut [[f32; 2]], st: &[Bq]) {
    let (mut l, mut r) = (st.to_vec(), st.to_vec());
    for x in b.iter_mut() {
        for s in &mut l {
            x[0] = s.run(x[0]);
        }
        for s in &mut r {
            x[1] = s.run(x[1]);
        }
    }
}

/// Zustandsfilter, dessen Frequenz sich laufend ändern darf: gibt (tief, band, hoch).
#[derive(Default, Clone, Copy)]
pub struct Svf(f32, f32);
impl Svf {
    #[inline]
    pub fn run(&mut self, x: f32, f: f32, q: f32) -> [f32; 3] {
        let g = (PI * (f / SR).clamp(0.0002, 0.45)).tan();
        let k = 1.0 / q;
        let a1 = 1.0 / (1.0 + g * (g + k));
        let v3 = x - self.1;
        let v1 = a1 * self.0 + a1 * g * v3;
        let v2 = self.1 + g * v1;
        self.0 = 2.0 * v1 - self.0;
        self.1 = 2.0 * v2 - self.1;
        [v2, v1, x - k * v1 - v2]
    }
}

/// Weich interpoliert lesen.
#[inline]
pub fn rd(s: &[f32], p: f32) -> f32 {
    let i = p as usize;
    if i + 3 >= s.len() {
        return 0.0;
    }
    let f = p - i as f32;
    let (a, b, c, d) = (if i > 0 { s[i - 1] } else { 0.0 }, s[i], s[i + 1], s[i + 2]);
    b + 0.5 * f * (c - a + f * (2.0 * a - 5.0 * b + 4.0 * c - d + f * (3.0 * (b - c) + d - a)))
}

/// Vierfach überabgetastete Verzerrung, damit die Höhen nicht digital klirren.
pub fn drive(b: &[f32], mut f: impl FnMut(f32) -> f32) -> Vec<f32> {
    const T: usize = 16;
    let n = T * 4;
    let mut h = vec![0.0f32; n];
    for (i, v) in h.iter_mut().enumerate() {
        let x = i as f32 - (n as f32 - 1.0) / 2.0;
        let s = if x.abs() < 1e-6 { 1.0 } else { (PI * x * 0.22).sin() / (PI * x * 0.22) };
        let w = 0.5 - 0.5 * (2.0 * PI * (i as f32 + 0.5) / n as f32).cos();
        *v = s * w * 0.22;
    }
    let mut up = vec![0.0f32; b.len() * 4 + n];
    for (i, u) in up.iter_mut().enumerate() {
        let (q, r) = (i / 4, i % 4);
        let mut a = 0.0;
        for t in 0..T {
            if q >= t && q - t < b.len() {
                a += b[q - t] * h[t * 4 + r];
            }
        }
        *u = f(a * 4.0);
    }
    (0..b.len())
        .map(|i| {
            let c = i * 4 + n - 1; // beide Filterlaufzeiten ausgleichen
            let mut a = 0.0;
            for (t, k) in h.iter().enumerate() {
                if let Some(x) = up.get(c.wrapping_sub(t)) {
                    a += x * k;
                }
            }
            a
        })
        .collect()
}

pub struct Tone {
    pub gain: f32,
    pub tight: f32,
    pub mid: f32,
    pub air: f32,
    /// kleine Unterschiede zwischen linker und rechter Box
    pub off: f32,
}

/// Röhrenverstärker mit zwei Stufen und 4x12-Box.
pub fn amp(di: &[f32], t: &Tone) -> Vec<f32> {
    let mut b = di.to_vec();
    eq(&mut b, &[Bq::hp(t.tight, 0.7), Bq::pk(800.0, 0.55, 7.0), Bq::lp(6500.0, 0.6)]);
    let (g, mut dc, mut env) = (t.gain, 0.0f32, 0.0f32);
    let mut b = drive(&b, |x| {
        // Vorstufe, ungleich auf beiden Seiten wie eine echte Röhre
        let y = (x * g + 0.18).tanh() - 0.178;
        dc += (y - dc) * 0.0004;
        let y = y - dc;
        env += (y.abs() - env) * 0.00012;
        let z = y * (3.4 - 0.9 * env);
        z / (1.0 + z.abs().powf(2.4)).powf(1.0 / 2.4)
    });
    let o = t.off;
    eq(
        &mut b,
        &[
            Bq::pk(480.0 * o, 0.8, t.mid),
            Bq::hp(78.0, 0.8),
            Bq::pk(118.0 * o, 1.3, 3.5),
            Bq::pk(390.0, 1.2, -2.5),
            Bq::pk(1350.0 / o, 1.6, -1.5),
            Bq::pk(2500.0 * o, 1.0, 4.5),
            Bq::pk(3600.0 / o, 3.0, 2.5),
            Bq::pk(4700.0 * o, 4.0, -5.0),
            Bq::lp(5200.0 + t.air, 0.8),
            Bq::lp(6400.0 + t.air, 0.65),
        ],
    );
    // kurze Rückwürfe im Gehäuse
    let d = [(11.0 * o, 0.22), (27.0 / o, -0.16), (53.0 * o, 0.10), (97.0 / o, -0.07)];
    let s = b.clone();
    for (d, g) in d {
        let d = d as usize;
        for i in d..b.len() {
            b[i] += s[i - d] * g;
        }
    }
    b
}

pub fn reverb(x: &St, secs: f32, damp: f32, pre: f32) -> St {
    const L: [usize; 8] = [1433, 1601, 1867, 2053, 2251, 2399, 2617, 2797];
    let mut d: Vec<Vec<f32>> = L.iter().map(|&n| vec![0.0; n]).collect();
    let g: Vec<f32> = L.iter().map(|&n| 10f32.powf(-3.0 * n as f32 / SR / secs)).collect();
    let mut p = [0usize; 8];
    let mut lp = [0.0f32; 8];
    // vier Allpässe je Seite verdichten den Anfang
    let apl = [[142usize, 107, 379, 277], [151, 113, 367, 283]];
    let mut ap: Vec<Vec<Vec<f32>>> = apl.iter().map(|a| a.iter().map(|&n| vec![0.0; n]).collect()).collect();
    let pre = (pre * SR) as usize;
    let (mut hl, mut hr) = (Bq::hp(180.0, 0.7), Bq::hp(180.0, 0.7));
    let mut out = vec![[0.0; 2]; x.len()];
    for i in 0..x.len() {
        let s = if i >= pre { x[i - pre] } else { [0.0; 2] };
        let mut s = [hl.run(s[0]), hr.run(s[1])];
        for c in 0..2 {
            for (k, b) in ap[c].iter_mut().enumerate() {
                let n = apl[c][k];
                let z = b[i % n];
                let v = s[c] - 0.62 * z;
                b[i % n] = v;
                s[c] = z + 0.62 * v;
            }
        }
        let mut v = [0.0f32; 8];
        for k in 0..8 {
            let r = d[k][p[k]];
            lp[k] += (r - lp[k]) * (1.0 - damp);
            v[k] = lp[k] * g[k];
        }
        out[i] = [v[0] + v[2] - v[4] + v[6], v[1] - v[3] + v[5] + v[7]];
        let m = v.iter().sum::<f32>() * 0.25;
        for k in 0..8 {
            d[k][p[k]] = v[k] - m + s[k % 2] * 0.35;
            p[k] = (p[k] + 1) % L[k];
        }
    }
    out
}

pub fn comp(b: &mut [[f32; 2]], thr: f32, ratio: f32, atk: f32, rel: f32) {
    let (ka, kr) = (1.0 - (-1.0 / (atk * SR)).exp(), 1.0 - (-1.0 / (rel * SR)).exp());
    let mut e = 0.0f32;
    for x in b.iter_mut() {
        let p = x[0].abs().max(x[1].abs());
        e += (p - e) * if p > e { ka } else { kr };
        let over = 20.0 * (e.max(1e-6)).log10() - thr;
        if over > 0.0 {
            let g = db(-over * (1.0 - 1.0 / ratio));
            x[0] *= g;
            x[1] *= g;
        }
    }
}

/// Vorausschauender Begrenzer.
pub fn limit(b: &mut [[f32; 2]], ceil: f32) {
    let w = 160usize;
    let n = b.len();
    let need: Vec<f32> = b.iter().map(|x| (ceil / x[0].abs().max(x[1].abs()).max(1e-9)).min(1.0)).collect();
    // gleitendes Minimum über beide Seiten, dann glätten
    let mut q: std::collections::VecDeque<usize> = Default::default();
    let mut mn = vec![1.0f32; n];
    for i in 0..n + w {
        if i < n {
            while q.back().is_some_and(|&j| need[j] >= need[i]) {
                q.pop_back();
            }
            q.push_back(i);
        }
        if i >= w {
            while q.front().is_some_and(|&j| j + 2 * w < i) {
                q.pop_front();
            }
            mn[i - w] = q.front().map(|&j| need[j]).unwrap_or(1.0);
        }
    }
    let mut sum = w as f64;
    let (mut e, mut hist) = (1.0f32, vec![1.0f32; w]);
    for i in 0..n {
        let m = mn[i];
        e = if m < e { m } else { e + (m - e) * 0.0006 };
        sum += (e - hist[i % w]) as f64;
        hist[i % w] = e;
        let g = (sum / w as f64) as f32;
        b[i] = [(b[i][0] * g).clamp(-ceil, ceil), (b[i][1] * g).clamp(-ceil, ceil)];
    }
}

/// Lautheit wie im Rundfunk (LUFS, mit Pausen-Ausblendung).
pub fn lufs(b: &[[f32; 2]]) -> f32 {
    let mut c = b.to_vec();
    eq2(&mut c, &[Bq::hs(1600.0, 4.0), Bq::hp(38.0, 0.5)]);
    let w = (0.4 * SR) as usize;
    let p: Vec<f32> = c.chunks(w).map(|k| k.iter().map(|x| x[0] * x[0] + x[1] * x[1]).sum::<f32>() / k.len() as f32).collect();
    let l = |v: f32| -0.691 + 10.0 * v.max(1e-12).log10();
    let mean = |v: &[f32]| v.iter().sum::<f32>() / v.len().max(1) as f32;
    let a: Vec<f32> = p.iter().copied().filter(|&v| l(v) > -65.0).collect();
    let m = l(mean(&a));
    let a: Vec<f32> = a.into_iter().filter(|&v| l(v) > m - 10.0).collect();
    if a.is_empty() { -99.0 } else { l(mean(&a)) }
}

/// Auf eine Ziellautheit bringen.
pub fn level(b: &mut St, target: f32) {
    let l = lufs(b);
    if l > -90.0 {
        let g = db(target - l);
        b.iter_mut().for_each(|x| *x = [x[0] * g, x[1] * g]);
    }
}

pub fn mix(a: &mut St, b: &St, g: f32) {
    for (x, y) in a.iter_mut().zip(b) {
        x[0] += y[0] * g;
        x[1] += y[1] * g;
    }
}

pub fn pan(m: &[f32], p: f32) -> St {
    let a = (p + 1.0) * PI / 4.0;
    let (l, r) = (a.cos() * 1.414, a.sin() * 1.414);
    m.iter().map(|&x| [x * l, x * r]).collect()
}

/// Echo im Wechsel links und rechts.
pub fn echo(x: &St, d: f32, fb: f32) -> St {
    let n = (d * SR) as usize;
    let mut o: St = vec![[0.0; 2]; x.len()];
    let mut f = [Bq::lp(3200.0, 0.6), Bq::lp(3200.0, 0.6)];
    let mut h = [Bq::hp(300.0, 0.6), Bq::hp(300.0, 0.6)];
    for i in n..x.len() {
        let m = (x[i - n][0] + x[i - n][1]) * 0.5;
        let l = m + o[i - n][1] * fb;
        let r = o[i - n][0];
        o[i] = [h[0].run(f[0].run(l)), h[1].run(f[1].run(r))];
    }
    o
}
