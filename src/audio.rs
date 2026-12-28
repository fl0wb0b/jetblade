//! Ton: mischt die im Tonstudio (Ordner `studio`) eingespielten Stücke, Geräusche und Triebwerksschleifen.
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

const RATE: f64 = 44_100.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Sfx {
    Beep,
    Go,
    Boost,
    Pad,
    Hit,
    Rail,
    Land,
    Boom,
    Ram,
    Pass,
    Lap,
    Final,
    Click,
    Pick,
    Fall,
    Warn,
    Win,
}

type Clip = Arc<Vec<[i16; 2]>>;

macro_rules! ogg {
    ($n:literal) => {
        include_bytes!(concat!("../assets/sound/", $n, ".ogg")) as &[u8]
    };
}

/// Jedes Geräusch mit seinen Fassungen; mehrere Fassungen wechseln sich ab.
const CLIPS: [(Sfx, &[&[u8]]); 17] = [
    (Sfx::Beep, &[ogg!("beep")]),
    (Sfx::Go, &[ogg!("go")]),
    (Sfx::Boost, &[ogg!("boost")]),
    (Sfx::Pad, &[ogg!("pad")]),
    (Sfx::Hit, &[ogg!("hit0"), ogg!("hit1"), ogg!("hit2")]),
    (Sfx::Rail, &[ogg!("rail0"), ogg!("rail1"), ogg!("rail2")]),
    (Sfx::Land, &[ogg!("land")]),
    (Sfx::Boom, &[ogg!("boom")]),
    (Sfx::Ram, &[ogg!("ram")]),
    (Sfx::Pass, &[ogg!("pass")]),
    (Sfx::Lap, &[ogg!("lap")]),
    (Sfx::Final, &[ogg!("final")]),
    (Sfx::Click, &[ogg!("click")]),
    (Sfx::Pick, &[ogg!("pick")]),
    (Sfx::Fall, &[ogg!("fall")]),
    (Sfx::Warn, &[ogg!("warn")]),
    (Sfx::Win, &[ogg!("win")]),
];
const LOOPS: [&[u8]; 5] = [ogg!("engine"), ogg!("turbine"), ogg!("wind"), ogg!("jet"), ogg!("charge")];
const MUSIC: [&[u8]; 8] = [ogg!("musik0"), ogg!("musik1"), ogg!("musik2"), ogg!("musik3"), ogg!("musik4"), ogg!("musik5"), ogg!("musik6"), ogg!("musik7")];
const MARKS: &str = include_str!("../assets/sound/schleifen.txt");

fn decode(b: &[u8]) -> Vec<[i16; 2]> {
    let mut out = vec![];
    if let Ok(mut r) = lewton::inside_ogg::OggStreamReader::new(std::io::Cursor::new(b)) {
        while let Ok(Some(p)) = r.read_dec_packet_itl() {
            out.extend(p.as_chunks::<2>().0);
        }
    }
    out
}

/// (Titel, Sprungziel, Ende) eines Stücks.
pub fn song_info(id: usize) -> (&'static str, usize, usize) {
    let l = MARKS.lines().nth(id).unwrap_or("0 0 ");
    let mut p = l.splitn(3, ' ');
    let mut n = || p.next().and_then(|x| x.parse().ok()).unwrap_or(0);
    let (a, b) = (n(), n());
    (l.splitn(3, ' ').nth(2).unwrap_or(""), a, b)
}

/// Was das eigene Triebwerk gerade tut.
#[derive(Clone, Copy, Default, Debug)]
pub struct Engine {
    /// 0 steht, 1 Höchsttempo
    pub speed: f32,
    pub gas: f32,
    pub on: bool,
    pub boost: bool,
    pub charge: bool,
    /// Rutschen und Luftbremse
    pub slide: f32,
    pub air: bool,
}

#[derive(Default)]
struct Shared {
    eng: Engine,
    music_vol: f32,
    sfx_vol: f32,
    song: Option<Clip>,
    song_id: usize,
    queue: Vec<(Sfx, f32, f32)>,
    bank: Option<Arc<Bank>>,
    duck: f32,
}

struct Bank {
    fx: HashMap<Sfx, Vec<Clip>>,
    loops: Vec<Clip>,
}

impl Bank {
    fn load() -> Bank {
        let get = |b: &[u8]| Arc::new(decode(b));
        Bank { fx: CLIPS.iter().map(|(k, v)| (*k, v.iter().map(|b| get(b)).collect())).collect(), loops: LOOPS.iter().map(|b| get(b)).collect() }
    }
}

pub struct Audio {
    sh: Arc<Mutex<Shared>>,
    songs: Arc<Mutex<HashMap<usize, Clip>>>,
    want: usize,
    _stream: Option<cpal::Stream>,
}

impl Audio {
    pub fn new(on: bool) -> Audio {
        let sh = Arc::new(Mutex::new(Shared { music_vol: 0.6, sfx_vol: 0.8, ..Default::default() }));
        let mut stream = None;
        if on {
            if let Some(dev) = cpal::default_host().default_output_device() {
                if let Ok(cfg) = dev.default_output_config() {
                    let c = cfg.config();
                    let ch = c.channels as usize;
                    let s2 = sh.clone();
                    let mut mix = Mixer::new(c.sample_rate as f32);
                    stream = dev
                        .build_output_stream(c, move |o: &mut [f32], _: &cpal::OutputCallbackInfo| mix.fill(o, ch, &s2), |_| {}, None)
                        .ok();
                    if let Some(s) = &stream {
                        let _ = s.play();
                    }
                }
            }
            let s3 = sh.clone();
            std::thread::spawn(move || {
                let b = Arc::new(Bank::load());
                if let Ok(mut s) = s3.lock() {
                    s.bank = Some(b);
                }
            });
        }
        Audio { sh, songs: Default::default(), want: usize::MAX, _stream: stream }
    }

    pub fn play(&self, k: Sfx, vol: f32, pan: f32) {
        if let Ok(mut s) = self.sh.lock() {
            if s.queue.len() < 24 {
                s.queue.push((k, vol, pan));
            }
        }
    }

    pub fn volumes(&self, music: f32, sfx: f32) {
        if let Ok(mut s) = self.sh.lock() {
            s.music_vol = music;
            s.sfx_vol = sfx;
        }
    }

    pub fn engine(&self, e: Engine) {
        if let Ok(mut s) = self.sh.lock() {
            s.eng = e;
        }
    }

    pub fn duck(&self, d: f32) {
        if let Ok(mut s) = self.sh.lock() {
            s.duck = d;
        }
    }

    /// Stück wählen; es wird im Hintergrund entpackt und dann weich eingeblendet.
    pub fn music(&mut self, id: usize) {
        if self._stream.is_none() {
            return;
        }
        if id != self.want {
            self.want = id;
            let mut all = self.songs.lock().unwrap();
            // nur Menü und aktuelles Stück im Speicher halten
            all.retain(|k, _| *k == 0 || *k == id);
            if !all.contains_key(&id) {
                let songs = self.songs.clone();
                std::thread::spawn(move || {
                    let s = Arc::new(decode(MUSIC[id % MUSIC.len()]));
                    songs.lock().unwrap().insert(id, s);
                });
            }
        }
        let ready = self.songs.lock().unwrap().get(&id).cloned();
        if let (Some(song), Ok(mut s)) = (ready, self.sh.lock()) {
            if s.song_id != id + 1 {
                s.song = Some(song);
                s.song_id = id + 1;
            }
        }
    }
}

/// Weich zwischen Abtastwerten lesen; `wrap` für Schleifen.
#[inline]
fn read(c: &[[i16; 2]], p: f64, wrap: bool) -> [f32; 2] {
    let n = c.len();
    let i = p as usize;
    let f = (p - i as f64) as f32;
    let g = |k: usize| -> [f32; 2] {
        let k = if wrap { k % n } else { k };
        c.get(k).map(|v| [v[0] as f32 / 32768.0, v[1] as f32 / 32768.0]).unwrap_or([0.0; 2])
    };
    let (a, b, c2, d) = (g(if i > 0 { i - 1 } else if wrap { n - 1 } else { 0 }), g(i), g(i + 1), g(i + 2));
    let h = |k: usize| {
        let (a, b, c, d) = (a[k], b[k], c2[k], d[k]);
        b + 0.5 * f * (c - a + f * (2.0 * a - 5.0 * b + 4.0 * c - d + f * (3.0 * (b - c) + d - a)))
    };
    [h(0), h(1)]
}

struct Voice {
    clip: Clip,
    kind: Sfx,
    pos: f64,
    rate: f64,
    l: f32,
    r: f32,
}

struct Mixer {
    step: f64,
    dt: f32,
    voices: Vec<Voice>,
    bank: Option<Arc<Bank>>,
    /// geglättet: Tempo, Gas, an, Boost, Laden, Rutschen, Luft
    eng: [f32; 7],
    pos: [f64; 5],
    lp: [[f32; 2]; 2],
    seed: u32,
    turn: usize,
    song: Option<Clip>,
    id: usize,
    mark: (usize, usize),
    mpos: f64,
    fade: f32,
    mlp: [f32; 2],
    dip: f32,
    gain: f32,
}

impl Mixer {
    fn new(rate: f32) -> Mixer {
        Mixer {
            step: RATE / rate as f64, dt: 1.0 / rate, voices: vec![], bank: None, eng: [0.0; 7], pos: [0.0; 5], lp: [[0.0; 2]; 2], seed: 9_871_231, turn: 0,
            song: None, id: 0, mark: (0, 0), mpos: 0.0, fade: 0.0, mlp: [0.0; 2], dip: 0.0, gain: 1.0,
        }
    }

    fn rnd(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed >> 8) as f32 / 16_777_216.0
    }

    fn start(&mut self, k: Sfx, vol: f32, pan: f32) {
        let Some(b) = self.bank.clone() else { return };
        let set = &b.fx[&k];
        self.turn += 1;
        // gleiche Geräusche nicht stapeln
        if self.voices.iter().filter(|v| v.kind == k).count() >= if matches!(k, Sfx::Hit | Sfx::Rail | Sfx::Pass) { 3 } else { 2 } || self.voices.len() > 20 {
            return;
        }
        let vary = match k {
            Sfx::Hit | Sfx::Rail | Sfx::Pass | Sfx::Ram | Sfx::Boom | Sfx::Land => 0.16,
            Sfx::Boost | Sfx::Pad => 0.05,
            _ => 0.0,
        };
        let rate = 1.0 + (self.rnd() - 0.5) * vary;
        self.dip = self.dip.max(match k {
            Sfx::Boom => 0.55,
            Sfx::Boost | Sfx::Go | Sfx::Win | Sfx::Final => 0.35,
            Sfx::Hit => 0.25 * vol,
            _ => 0.0,
        });
        let p = pan.clamp(-1.0, 1.0);
        self.voices.push(Voice { clip: set[self.turn % set.len()].clone(), kind: k, pos: 0.0, rate: rate as f64, l: vol * (1.0 - p.max(0.0) * 0.85), r: vol * (1.0 + p.min(0.0) * 0.85) });
    }

    fn fill(&mut self, out: &mut [f32], ch: usize, sh: &Mutex<Shared>) {
        let (mut target, mut mv, mut sv, mut duck) = (self.eng, 0.5, 0.7, 0.0);
        let mut swap = None;
        let mut new = vec![];
        if let Ok(mut s) = sh.lock() {
            let e = s.eng;
            let b = |x: bool| if x { 1.0 } else { 0.0 };
            target = [e.speed, e.gas, b(e.on), b(e.boost), b(e.charge), e.slide, b(e.air)];
            (mv, sv, duck) = (s.music_vol, s.sfx_vol, s.duck);
            new.append(&mut s.queue);
            if self.bank.is_none() {
                self.bank = s.bank.clone();
            }
            if s.song_id != self.id {
                swap = Some((s.song.clone(), s.song_id));
            }
        }
        for (k, v, p) in new {
            self.start(k, v, p);
        }
        // Lautstärkeregler wirken gehörrichtig
        let (mv, sv) = (mv * mv * 1.25, sv * sv * 1.35);
        let (dt, step) = (self.dt, self.step);
        let bank = self.bank.clone();
        for fr in out.chunks_mut(ch.max(1)) {
            let quick = [5.0, 9.0, 7.0, 10.0, 8.0, 12.0, 14.0];
            for i in 0..7 {
                self.eng[i] += (target[i] - self.eng[i]) * dt * quick[i];
            }
            let [sp, gas, on, boost, charge, slide, air] = self.eng;
            let (mut l, mut r) = (0.0f32, 0.0f32);
            if let (true, Some(b)) = (on > 0.002, &bank) {
                // Drehzahl folgt dem Tempo, Gas hebt sie leicht an, in der Luft dreht das Triebwerk hoch
                let rev = 0.62 + 0.88 * sp + 0.10 * gas + 0.16 * boost + 0.10 * air;
                let rates = [rev, 0.50 + 0.85 * sp + 0.12 * boost + 0.08 * air, 0.7 + 0.6 * sp, 0.75 + 0.35 * sp + 0.25 * boost, 1.0];
                let vol = [
                    0.62 * (0.55 + 0.45 * gas),
                    0.40 * sp * (0.45 + 0.55 * gas),
                    0.75 * sp * sp + 0.55 * slide,
                    0.14 * gas * (0.72 + 0.28 * sp.min(1.0)) + 0.80 * boost,
                    0.7 * charge,
                ];
                let mut v = [[0.0f32; 2]; 5];
                for i in 0..5 {
                    let c = &b.loops[i];
                    if c.is_empty() {
                        continue;
                    }
                    if vol[i] > 0.002 {
                        v[i] = read(c, self.pos[i], true);
                        v[i] = [v[i][0] * vol[i], v[i][1] * vol[i]];
                    }
                    self.pos[i] = (self.pos[i] + rates[i] as f64 * step) % c.len() as f64;
                }
                // ohne Gas klingt der Kern dumpfer
                let cut = ((350.0 + 3200.0 * gas * (0.35 + 0.65 * sp) + 1500.0 * boost) * dt * 6.0).min(0.9);
                for c in 0..2 {
                    let x = v[0][c] + v[3][c];
                    self.lp[0][c] += (x - self.lp[0][c]) * cut;
                    self.lp[1][c] += (self.lp[0][c] - self.lp[1][c]) * cut;
                    let y = (self.lp[1][c] + v[1][c] + v[2][c] + v[4][c]) * on * 0.8;
                    if c == 0 { l += y } else { r += y }
                }
            }
            self.voices.retain_mut(|v| {
                if v.pos as usize >= v.clip.len() {
                    return false;
                }
                let x = read(&v.clip, v.pos, false);
                l += x[0] * v.l * 1.25;
                r += x[1] * v.r * 1.25;
                v.pos += v.rate * step;
                true
            });
            l *= sv;
            r *= sv;

            if swap.is_some() {
                self.fade -= dt * 2.2;
                if self.fade <= 0.0 || self.song.is_none() {
                    let (s, id) = swap.take().unwrap();
                    self.song = s;
                    self.id = id;
                    let m = song_info(id.saturating_sub(1));
                    self.mark = (m.1, m.2);
                    self.mpos = 0.0;
                    self.fade = 0.0;
                }
            } else {
                self.fade = (self.fade + dt * 4.0).min(1.0);
            }
            self.dip *= 1.0 - dt * 2.4;
            if let Some(s) = &self.song {
                let end = self.mark.1.min(s.len());
                if end > 2 {
                    let m = read(s, self.mpos, false);
                    self.mpos += step;
                    if self.mpos >= end as f64 - 1.0 {
                        self.mpos += self.mark.0 as f64 - end as f64;
                    }
                    let g = mv * self.fade.max(0.0) * (1.0 - self.dip) * (1.0 - 0.45 * duck);
                    // Pause: Musik wie durch eine Wand
                    let k = 1.0 - 0.94 * duck;
                    for c in 0..2 {
                        self.mlp[c] += (m[c] - self.mlp[c]) * k;
                    }
                    l += self.mlp[0] * g;
                    r += self.mlp[1] * g;
                }
            }
            // Summenbegrenzer: schnell zu, langsam auf, Rest weich abgerundet
            let pk = l.abs().max(r.abs()) * self.gain;
            if pk > 0.86 {
                self.gain *= 1.0 - (pk - 0.86).min(0.5) * 0.12;
            } else {
                self.gain += (1.0 - self.gain) * dt * 3.0;
            }
            let lim = |x: f32| {
                let a = x.abs();
                if a < 0.85 { x } else { x.signum() * (0.85 + 0.14 * ((a - 0.85) / 0.14).tanh()) }
            };
            let o = [lim(l * self.gain), lim(r * self.gain)];
            if ch == 1 {
                fr[0] = (o[0] + o[1]) * 0.5;
            } else {
                for (i, x) in fr.iter_mut().enumerate() {
                    *x = if i < 2 { o[i] } else { 0.0 };
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rms(b: &[f32]) -> f32 {
        (b.iter().map(|x| x * x).sum::<f32>() / b.len().max(1) as f32).sqrt()
    }

    #[test]
    fn clips_are_complete() {
        for (k, v) in CLIPS {
            for b in v {
                let c = decode(b);
                assert!(c.len() > 2000, "{k:?} ist leer");
                assert!(c.iter().any(|x| x[0].unsigned_abs() > 2000), "{k:?} ist stumm");
            }
        }
        for b in LOOPS {
            // Schleifen müssen exakt vier Sekunden lang sein und am Übergang nicht springen
            let c = decode(b);
            assert_eq!(c.len(), 4 * 44_100);
            let jump = (c[0][0] as i32 - c[c.len() - 1][0] as i32).abs();
            let usual = c.windows(2).map(|w| (w[1][0] as i32 - w[0][0] as i32).abs()).max().unwrap();
            assert!(jump <= usual + 400, "Sprung {jump}, sonst höchstens {usual}");
        }
    }

    #[test]
    fn songs_loop_cleanly() {
        for id in 0..MUSIC.len() {
            let c = decode(MUSIC[id]);
            let (name, a, b) = song_info(id);
            assert!(a > 0 && b > a + 40 * 44_100 && c.len() >= b, "{name}: {a} {b} {}", c.len());
            // direkt nach dem Sprung muss es klingen wie an der Stelle, an der es weitergeht
            let (x, y) = (c[b - 2][0] as f32, c[a][0] as f32);
            println!("{id} {name:15} {:.1}s, Übergang {:.3}", b as f32 / 44_100.0, (x - y).abs() / 32768.0);
            assert!((x - y).abs() / 32768.0 < 0.25);
        }
    }

    /// Volles Getümmel: nichts darf übersteuern oder verstummen.
    #[test]
    fn full_mix_is_clean() {
        let sh = Mutex::new(Shared { music_vol: 1.0, sfx_vol: 1.0, bank: Some(Arc::new(Bank::load())), ..Default::default() });
        {
            let mut s = sh.lock().unwrap();
            s.song = Some(Arc::new(decode(MUSIC[1])));
            s.song_id = 2;
            s.eng = Engine { speed: 1.0, gas: 1.0, on: true, boost: true, ..Default::default() };
        }
        let mut m = Mixer::new(48_000.0);
        let mut all = vec![];
        for i in 0..400 {
            if i % 25 == 0 {
                let q = &mut sh.lock().unwrap().queue;
                q.extend([(Sfx::Hit, 1.0, -0.4), (Sfx::Boost, 1.0, 0.0), (Sfx::Rail, 1.0, 0.5), (Sfx::Boom, 0.8, 0.0)]);
            }
            let mut b = vec![0.0f32; 2048];
            m.fill(&mut b, 2, &sh);
            all.extend(b);
        }
        let peak = all.iter().fold(0.0f32, |a, x| a.max(x.abs()));
        println!("Spitze {peak:.2}, Pegel {:.2}", rms(&all));
        assert!(peak < 1.0 && rms(&all) > 0.08 && all.iter().all(|x| x.is_finite()));
    }
}
