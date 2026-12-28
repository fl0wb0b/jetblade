use super::*;
use egui::{TextureHandle, TextureOptions};
use hangar::STEEL;
use hangar::paint::{BASE, ICE, LEFT, MID, RIGHT};
use std::cell::OnceCell;

const WHITE: Color32 = Color32::from_rgb(240, 247, 255);
const VERSION: &str = concat!("v", env!("CARGO_PKG_VERSION"), env!("JETBLADE_GIT_SUFFIX"));
const PROMPT: &str = "Beliebige Taste drücken";
const UV: Rect = Rect::from_min_max(pos2(0., 0.), pos2(1., 1.));

#[derive(Default)]
pub(super) struct Art {
    title: OnceCell<Option<TextureHandle>>,
    compact: OnceCell<Option<TextureHandle>>,
    still: OnceCell<Option<TextureHandle>>,
}
fn texture<'a>(
    ctx: &egui::Context,
    cell: &'a OnceCell<Option<TextureHandle>>,
    name: &str,
    bytes: &[u8],
) -> Option<&'a TextureHandle> {
    cell.get_or_init(|| {
        let im = image::load_from_memory(bytes).ok()?.into_rgba8();
        let size = [im.width() as usize, im.height() as usize];
        Some(ctx.load_texture(
            name,
            egui::ColorImage::from_rgba_unmultiplied(size, &im),
            TextureOptions::LINEAR,
        ))
    })
    .as_ref()
}
fn scale(r: Rect) -> f32 {
    (r.height() / 800.).min(r.width() / 1180.)
}
fn origin(r: Rect) -> Pos2 {
    pos2(r.left() + r.width() * 0.045, r.center().y - 400. * scale(r))
}
pub(super) fn row(r: Rect, j: usize) -> Rect {
    let z = scale(r);
    let gap = if j < 6 { 0. } else { 16. };
    Rect::from_min_size(
        origin(r) + vec2(-9., 148. + j as f32 * 49. + gap) * z,
        vec2(424., 45.) * z,
    )
}
fn label(k: &Ink, at: Pos2, align: Align2, s: &str, size: f32, c: Color32) {
    k.p.text(at, align, s, font(W::Bold, size * k.k), c);
}
fn line(k: &Ink, at: Pos2, len: f32, c: Color32) {
    k.p.line_segment([at, at + vec2(len * k.k, 0.)], Stroke::new(1.5 * k.k, c));
}
fn stripes(k: &Ink, at: Pos2, c: Color32) {
    for j in 0..3 {
        k.skew(
            Rect::from_center_size(at + vec2(j as f32 * 10., 0.) * k.k, vec2(10., 17.) * k.k),
            a(c, 1. - 0.29 * j as f32),
        );
    }
}
fn prompt(k: &Ink, r: Rect, t: f32, demo: bool) {
    let z = k.k;
    let y = if demo { 58. } else { 119. };
    let size = if demo { 23. } else { 32. };
    let at = r.center_bottom() - vec2(0., y * z);
    let w = k.width(PROMPT, W::Black, size) + 98. * z;
    let rect = Rect::from_center_size(at, vec2(w, (size + 29.) * z));
    let pulse = 0.94 + 0.06 * (t * 3.1).cos();
    k.skew(rect.translate(vec2(0., 5.) * z), BASE);
    k.skew(rect, if demo { a(BASE, 0.93) } else { a(GOLD, pulse) });
    let fg = if demo { GOLD } else { BASE };
    k.p.text(at, MID, PROMPT, font(W::Black, size * z), fg);
    for side in [-1., 1.] {
        let edge = at + vec2(side * (w * 0.5 + 22. * z), 0.);
        line(k, edge, side * 96., a(GOLD, 0.75));
        k.skew(Rect::from_center_size(edge, vec2(9., 19.) * z), GOLD);
    }
}
fn footer(k: &Ink, r: Rect) {
    let z = k.k;
    let y = r.bottom() - 31. * z;
    let pad = r.width() * 0.045;
    label(
        k,
        pos2(r.left() + pad, y),
        LEFT,
        "Fl0wb0b & HWK",
        18.,
        STEEL,
    );
    label(k, pos2(r.right() - pad, y), RIGHT, VERSION, 18., STEEL);
}
impl Arcade {
    fn logo(&self, ctx: &egui::Context, k: &Ink, r: Rect, main: bool) {
        let z = k.k;
        let (tex, width, at) = if main {
            (
                texture(
                    ctx,
                    &self.art.compact,
                    "Jetblade / Menü",
                    include_bytes!("../../../assets/brand/compact.png"),
                ),
                461. * z,
                origin(r) + vec2(226., 77.) * z,
            )
        } else {
            (
                texture(
                    ctx,
                    &self.art.title,
                    "Jetblade / Titel",
                    include_bytes!("../../../assets/brand/jetblade.png"),
                ),
                971. * z * (1. + 0.004 * (self.clock * 1.6).sin()),
                pos2(r.center().x, r.center().y - 236. * z),
            )
        };
        let ease = (1. - self.entry).powi(3);
        let at = at + vec2(if main { 28. } else { 0. }, -14.) * z * ease;
        if let Some(tex) = tex {
            let area = Rect::from_center_size(at, vec2(width, width * tex.aspect_ratio().recip()));
            k.p.image(tex.id(), area, UV, Color32::WHITE);
        } else {
            k.slant(
                at,
                MID,
                "JETBLADE",
                W::Black,
                if main { 72. } else { 156. },
                WHITE,
            );
        }
    }
    fn backdrop(&self, ctx: &egui::Context, k: &Ink, r: Rect, save: &Save) {
        if self.still(save) || self.preview.active != Some(self.route) {
            k.fade_y(r, Color32::from_rgb(24, 56, 86), BASE);
            if let Some(tex) = texture(
                ctx,
                &self.art.still,
                "Jetblade / Standbild",
                include_bytes!("../../../assets/courses/03.jpg"),
            ) {
                let aspect = r.aspect_ratio() / tex.aspect_ratio();
                let uv = Rect::from_center_size(
                    pos2(0.5, 0.5),
                    vec2(aspect.min(1.), (1. / aspect).min(1.)),
                );
                k.p.image(tex.id(), r, uv, Color32::from_rgb(163, 186, 218));
            }
        }
        let intro = (1. - self.entry).powi(2);
        if intro > 0. {
            k.p.rect_filled(r, 0., a(BASE, 0.42 * intro));
        }
        if self.reel.visibility < 1. {
            k.p.rect_filled(r, 0., a(BASE, 1. - self.reel.visibility));
        }
        let z = k.k;
        k.fade_y(
            Rect::from_min_max(r.min, pos2(r.right(), r.top() + 340. * z)),
            a(BASE, 0.8),
            a(BASE, 0.),
        );
        k.fade_y(
            Rect::from_min_max(pos2(r.left(), r.bottom() - 232. * z), r.max),
            a(BASE, 0.),
            BASE,
        );
    }
    fn menu(&self, k: &Ink, r: Rect, sel: usize, error: bool) {
        let z = k.k;
        let p = origin(r);
        let edge = p.x + 690. * z;
        k.fade_x(
            Rect::from_min_max(r.min, pos2(edge, r.bottom())),
            BASE,
            a(BASE, 0.),
        );
        k.fade_x(
            Rect::from_min_max(r.min, pos2(edge + 230. * z, r.bottom())),
            a(BASE, 0.72),
            a(BASE, 0.),
        );
        line(k, p + vec2(0., 130.) * z, 430., a(STEEL, 0.35));
        let progress = 1. - (1. - self.selection).powi(3);
        for (j, item) in ITEMS.iter().enumerate() {
            let area = row(r, j);
            let active = j == sel;
            let at = area.left_center();
            let shift = if active { 12. * progress } else { 0. };
            if active {
                k.skew(area.translate(vec2(0., 3.) * z), BASE);
                k.skew(area, GOLD);
                k.skew(
                    Rect::from_min_size(area.min - vec2(12., 0.) * z, vec2(17., 45.) * z),
                    GOLD,
                );
                stripes(k, area.right_center() - vec2(52., 0.) * z, BASE);
            }
            let color = if active { BASE } else { WHITE };
            let size = if j < 6 { 33. } else { 29. };
            let pt = at + vec2(28. + shift, -1.) * z;
            if active {
                k.p.text(pt, LEFT, item.label, font(W::Black, size * z), color);
            } else {
                k.slant(pt, LEFT, item.label, W::Bold, size, color);
            }
        }
        let at = p + vec2(0., 702.) * z;
        let desc = if error {
            "Strecke konnte nicht geladen werden. Bitte erneut versuchen."
        } else {
            ITEMS[sel].description
        };
        let box_r = Rect::from_min_size(at - vec2(12., 30.) * z, vec2(830., 60.) * z);
        k.fade_x(box_r, a(BASE, 0.94), a(BASE, 0.));
        k.skew(
            Rect::from_center_size(at, vec2(10., 25.) * z),
            if error { RED } else { GOLD },
        );
        k.text(
            at + vec2(18. + 12. * (1. - progress), 0.) * z,
            LEFT,
            desc,
            W::Bold,
            23.,
            a(WHITE, 0.72 + progress * 0.28),
        );
    }
    fn broadcast(&self, k: &Ink, r: Rect, d: &demo::Demo) {
        let z = k.k;
        let s = &d.race.ships[d.subject()];
        let c = &CRAFTS[s.craft];
        let corner = r.min + vec2(43., 38.) * z;
        let bar = Rect::from_min_size(corner, vec2(433., 93.) * z);
        k.skew(bar, a(BASE, 0.92));
        k.skew(Rect::from_min_size(corner, vec2(104., 93.) * z), GOLD);
        let p = bar.left_center();
        k.p.text(
            p + vec2(51., 0.) * z,
            MID,
            format!("{:02}", s.place),
            font(W::Black, 46. * z),
            BASE,
        );
        label(k, p + vec2(123., -16.) * z, LEFT, c.pilot, 27., WHITE);
        label(k, p + vec2(123., 17.) * z, LEFT, c.name, 21., ICE);
        let at = r.right_top() + vec2(-37., 37.) * z;
        let badge = Rect::from_min_size(at - vec2(235., 0.) * z, vec2(235., 46.) * z);
        k.skew(badge, a(BASE, 0.94));
        stripes(k, badge.left_center() + vec2(21., 0.) * z, GOLD);
        label(
            k,
            badge.right_center() - vec2(20., 0.) * z,
            RIGHT,
            "DEMONSTRATION",
            19.,
            GOLD,
        );
        k.text(
            at + vec2(-6., 55.) * z,
            Align2::RIGHT_TOP,
            TRACKS[self.route].name,
            W::Bold,
            23.,
            WHITE,
        );
        prompt(k, r, 0., true);
    }
}
impl App {
    pub(in crate::app) fn paint_front(&mut self, ctx: &egui::Context, k: &Ink, r: Rect) {
        let a = &self.arcade;
        if let Some(d) = &a.demo {
            a.broadcast(k, r, d);
            return;
        }
        a.backdrop(ctx, k, r, &self.save);
        if a.main {
            a.menu(k, r, self.main_sel, self.load_error);
        } else {
            prompt(k, r, a.clock, false);
        }
        a.logo(ctx, k, r, a.main);
        footer(k, r);
        if let Some(action) = self.arcade.activate.take() {
            self.audio.play(Sfx::Pick, 1., 0.);
            match action {
                Play(mode) => {
                    self.mode = mode;
                    self.course.select(0);
                    self.go(Screen::Craft);
                }
                Open(screen) => self.go(screen),
                Quit => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            }
        }
    }
}
