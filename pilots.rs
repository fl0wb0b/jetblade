//! Build-Schritt. Nur öffentliche Nummern, nie das Verzeichnis durchsuchen.
use image::{ImageFormat, codecs::jpeg::JpegEncoder, imageops};
use std::path::Path;

fn resize(path: &Path) -> Option<[Vec<u8>; 2]> {
    let source = std::fs::read(path).ok()?;
    let image = image::load_from_memory_with_format(&source, ImageFormat::Png).ok()?;
    if (image.width(), image.height()) != (1024, 1024) {
        return None;
    }
    let mut result = [Vec::new(), Vec::new()];
    let rgb = image.into_rgb8();
    for (bytes, size) in result.iter_mut().zip([512, 128]) {
        let scaled = imageops::resize(&rgb, size, size, imageops::FilterType::Triangle);
        JpegEncoder::new_with_quality(bytes, 96)
            .encode_image(&scaled)
            .ok()?;
    }
    Some(result)
}

pub fn prepare() {
    println!("cargo:rerun-if-changed=pilots.rs");
    println!("cargo:rerun-if-changed=assets/pilots");
    let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    let mut table = String::from("[\n");
    for no in 1..=30 {
        let name = format!("assets/pilots/Pilot_{no:02}.png");
        let images = resize(Path::new(&name)).unwrap_or_else(|| {
            println!("cargo:warning={name} fehlt oder ist unlesbar. Verwende Platzhalter.");
            Default::default()
        });
        table.push('[');
        for (i, bytes) in images.iter().enumerate() {
            let file = format!("pilot-{no}-{i}.jpg");
            std::fs::write(out.join(&file), bytes).expect("Porträt in OUT_DIR schreiben");
            table.push_str(&format!("include_bytes!({file:?}),"));
        }
        table.push_str("],\n");
    }
    std::fs::write(out.join("pilots.rs"), table + "]").expect("Porträtliste schreiben");
}
