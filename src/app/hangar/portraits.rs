//! Öffentliche Bildauswahl über die Startnummer. Die reservierte Variante
//! ist weder in der Tabelle noch im Programm enthalten.
use super::*;
use egui::{ColorImage, TextureHandle, TextureOptions};
use std::cell::OnceCell;

static PUBLIC: [[&[u8]; 2]; 30] = include!(concat!(env!("OUT_DIR"), "/pilots.rs"));

pub(super) fn public(no: u8) -> Option<&'static [&'static [u8]; 2]> {
    PUBLIC.get(no.checked_sub(1)? as usize)
}

pub(super) fn decode(bytes: &[u8], side: usize) -> Option<ColorImage> {
    let rgb = image::load_from_memory_with_format(bytes, image::ImageFormat::Jpeg)
        .ok()?
        .into_rgb8();
    (rgb.dimensions() == (side as u32, side as u32)).then(|| ColorImage::from_rgb([side; 2], &rgb))
}

#[derive(Default)]
pub(super) struct Portraits {
    grid: OnceCell<(TextureHandle, [bool; 30])>,
    large: [OnceCell<Option<TextureHandle>>; 30],
}

const SIDE: usize = 128;

fn atlas(ctx: &egui::Context) -> (TextureHandle, [bool; 30]) {
    let mut pixels = ColorImage::filled([SIDE * 6, SIDE * 5], INK);
    let valid = std::array::from_fn(|i| {
        let Some(img) = decode(PUBLIC[i][1], SIDE) else {
            return false;
        };
        let start = (i / 6 * 6 * SIDE + i % 6) * SIDE;
        for (row, chunk) in img.pixels().chunks_exact(SIDE).enumerate() {
            let at = start + row * 6 * SIDE;
            pixels.pixels_mut()[at..at + SIDE].copy_from_slice(chunk);
        }
        true
    });
    (
        ctx.load_texture("Pilotenraster", pixels, TextureOptions::LINEAR),
        valid,
    )
}

impl Portraits {
    pub(super) fn paint(&self, k: &Ink, no: u8, r: Rect, small: bool, alpha: f32) {
        let ctx = k.p.ctx();
        let image = public(no).and_then(|entry| {
            let i = (no - 1) as usize;
            if small {
                let (atlas, valid) = self.grid.get_or_init(|| atlas(ctx));
                let origin = pos2((i % 6) as f32 / 6., (i / 6) as f32 / 5.);
                let uv = Rect::from_min_size(origin, vec2(1. / 6., 1. / 5.))
                    .shrink2(vec2(0.5 / 768., 0.5 / 640.));
                valid[i].then_some((atlas.id(), uv))
            } else {
                let tex = self.large[i]
                    .get_or_init(|| {
                        let img = decode(entry[0], 512)?;
                        Some(ctx.load_texture(format!("Pilot {no}"), img, TextureOptions::LINEAR))
                    })
                    .as_ref()?;
                Some((tex.id(), Rect::from_min_max(Pos2::ZERO, pos2(1., 1.))))
            }
        });
        if let Some((id, uv)) = image {
            k.p.image(id, r, uv, a(Color32::WHITE, alpha));
        } else {
            k.p.rect_filled(r, 0., a(INK, alpha));
            k.p.line_segment(
                [r.left_top(), r.right_bottom()],
                Stroke::new(k.k, a(STEEL, alpha)),
            );
            k.p.line_segment(
                [r.left_bottom(), r.right_top()],
                Stroke::new(k.k, a(STEEL, alpha)),
            );
            k.text(
                r.center(),
                Align2::CENTER_CENTER,
                &format!("#{no:02}"),
                W::Black,
                24.,
                a(PAPER, alpha),
            );
        }
    }
}
