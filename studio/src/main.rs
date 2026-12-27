//! Tonstudio: spielt die Stücke und Geräusche des Spiels ein und legt sie als Ogg ab.
//! Aufruf: studio <Ordner mit Aufnahmen> <Zielordner> [musik|sfx|pruefen] [Nummer]
mod band;
mod dsp;
mod sfx;
mod songs;
use dsp::*;
use std::num::{NonZeroU8, NonZeroU32};
use std::path::{Path, PathBuf};

fn ogg(p: &Path, b: &St, q: f32) {
    let f = std::fs::File::create(p).unwrap();
    let mut e = vorbis_rs::VorbisEncoderBuilder::new(NonZeroU32::new(SR as u32).unwrap(), NonZeroU8::new(2).unwrap(), f)
        .unwrap()
        .bitrate_management_strategy(vorbis_rs::VorbisBitrateManagementStrategy::QualityVbr { target_quality: q })
        .build()
        .unwrap();
    for c in b.chunks(4096) {
        let (l, r): (Vec<f32>, Vec<f32>) = c.iter().map(|x| (x[0], x[1])).unzip();
        e.encode_audio_block([l, r]).unwrap();
    }
    e.finish().unwrap();
}

/// Energie je Oktavband in dB, bezogen auf das lauteste Band.
fn bands(b: &St) -> String {
    let e: Vec<f32> = [45.0f32, 90.0, 180.0, 360.0, 720.0, 1440.0, 2880.0, 5760.0, 11520.0]
        .iter()
        .map(|&f| {
            let mut m: Vec<f32> = b.iter().map(|x| (x[0] + x[1]) * 0.5).collect();
            eq(&mut m, &[Bq::bp(f, 1.4), Bq::bp(f, 1.4)]);
            10.0 * (m.iter().map(|x| x * x).sum::<f32>() / m.len() as f32).max(1e-12).log10()
        })
        .collect();
    let top = e.iter().cloned().fold(-200.0, f32::max);
    e.iter().map(|x| format!("{:5.0}", x - top)).collect()
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (src, out) = (PathBuf::from(&a[1]), PathBuf::from(&a[2]));
    let what = a.get(3).map(|s| s.as_str()).unwrap_or("alles");
    let only: Option<usize> = a.get(4).and_then(|s| s.parse().ok());
    std::fs::create_dir_all(&out).unwrap();
    let bank = band::Bank::open(&src);
    if what == "pruefen" {
        bank.check();
        return;
    }
    if what != "musik" {
        println!("Geräusch       Länge  Spitze  LUFS   45Hz  90  180  360  720 1.4k 2.9k 5.8k  11k");
        for (n, b) in sfx::all(&bank) {
            let p = b.iter().fold(0.0f32, |a, x| a.max(x[0].abs()).max(x[1].abs()));
            println!("{n:12} {:5.2}s   {p:.2}  {:5.1} {}", b.len() as f32 / SR, lufs(&b), bands(&b));
            ogg(&out.join(format!("{n}.ogg")), &b, 0.6);
        }
    }
    if what != "sfx" {
        let songs = songs::all();
        let mut marks = vec![String::new(); songs.len()];
        std::thread::scope(|s| {
            for ((i, so), m) in songs.iter().enumerate().zip(&mut marks) {
                if only.is_some_and(|o| o != i) {
                    continue;
                }
                let (bank, out) = (&bank, &out);
                s.spawn(move || {
                    let t = band::perform(bank, so, i);
                    let p = t.mix.iter().fold(0.0f32, |a, x| a.max(x[0].abs()).max(x[1].abs()));
                    let clip = t.mix.iter().filter(|x| x[0].abs() > 0.885).count() as f32 / t.mix.len() as f32 * 100.0;
                    let stems: String = t.stems.iter().map(|(n, l)| format!("{n} {l:.1}  ")).collect();
                    println!("{i} {:15} {:5.1}s Schleife ab {:4.1}s  Spitze {p:.2} am Anschlag {clip:.2}%  {:5.1} LUFS\n   Bänder {}\n   {stems}", so.name, t.mix.len() as f32 / SR, t.from as f32 / SR, lufs(&t.mix), bands(&t.mix));
                    ogg(&out.join(format!("musik{i}.ogg")), &t.mix, 0.55);
                    *m = format!("{} {} {}\n", t.from, t.to, so.name);
                });
            }
        });
        if only.is_none() {
            std::fs::write(out.join("schleifen.txt"), marks.concat()).unwrap();
        }
    }
}
