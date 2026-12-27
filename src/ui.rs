//! Zeichenhelfer für Menüs und Anzeigen.
use eframe::egui::{self, Align2, Color32, FontFamily, FontId, Painter, Pos2, Rect, Shape, Stroke, Vec2, pos2, vec2};
use std::sync::Arc;

pub const PAPER: Color32 = Color32::from_rgb(247, 241, 228);
pub const DIM: Color32 = Color32::from_rgb(222, 222, 212);
pub const INK: Color32 = Color32::from_rgb(12, 24, 28);
pub const RED: Color32 = Color32::from_rgb(255, 88, 40);
pub const MINT: Color32 = Color32::from_rgb(98, 230, 192);
pub const GOLD: Color32 = Color32::from_rgb(255, 196, 82);

pub fn a(c: Color32, v: f32) -> Color32 {
    c.gamma_multiply(v.clamp(0.0, 1.0))
}

#[derive(Clone, Copy, PartialEq)]
pub enum W {
    Medium,
    Bold,
    Black,
}

pub fn fonts(ctx: &egui::Context) {
    let mut f = egui::FontDefinitions::default();
    for (n, d) in [
        ("medium", &include_bytes!("../assets/fonts/Saira-Medium.ttf")[..]),
        ("bold", include_bytes!("../assets/fonts/Saira-Bold.ttf")),
        ("black", include_bytes!("../assets/fonts/Saira-Black.ttf")),
    ] {
        f.font_data.insert(n.into(), Arc::new(egui::FontData::from_static(d)));
        let mut list = vec![n.to_string()];
        list.extend(f.families[&FontFamily::Proportional].iter().cloned());
        f.families.insert(FontFamily::Name(n.into()), list);
    }
    f.families.get_mut(&FontFamily::Proportional).unwrap().insert(0, "medium".into());
    ctx.set_fonts(f);
}

pub fn font(w: W, size: f32) -> FontId {
    let n = match w {
        W::Medium => "medium",
        W::Bold => "bold",
        W::Black => "black",
    };
    FontId::new(size, FontFamily::Name(n.into()))
}

pub struct Ink<'p> {
    pub p: &'p Painter,
    /// Skalierung nach Fensterhöhe
    pub k: f32,
}

impl Ink<'_> {
    pub fn text(&self, at: Pos2, al: Align2, s: &str, w: W, size: f32, c: Color32) -> Rect {
        // Helle Schrift bekommt einen feinen dunklen Saum, damit sie vor jedem Himmel lesbar bleibt
        if c.r() as u32 + c.g() as u32 > 200 {
            let o = (size * self.k * 0.05).max(1.0);
            for d in [vec2(o, o), vec2(-o * 0.5, o), vec2(0.0, -o * 0.5)] {
                self.p.text(at + d, al, s, font(w, size * self.k), a(INK, 0.6 * c.a() as f32 / 255.0));
            }
        }
        self.p.text(at, al, s, font(w, size * self.k), c)
    }
    /// Schräg gestellte Schrift mit Schatten, für alles Schnelle.
    pub fn slant(&self, at: Pos2, al: Align2, s: &str, w: W, size: f32, c: Color32) -> Rect {
        let mk = |col: Color32| {
            let mut j = egui::text::LayoutJob::default();
            j.append(s, 0.0, egui::TextFormat { font_id: font(w, size * self.k), color: col, italics: true, ..Default::default() });
            self.p.layout_job(j)
        };
        let g = mk(c);
        let r = al.anchor_size(at, g.size());
        let o = (size * self.k * 0.045).max(1.0);
        self.p.galley(r.min + vec2(o, o), mk(a(INK, 0.55 * c.a() as f32 / 255.0)), INK);
        self.p.galley(r.min, g, c);
        r
    }
    pub fn width(&self, s: &str, w: W, size: f32) -> f32 {
        self.p.layout_no_wrap(s.into(), font(w, size * self.k), PAPER).size().x
    }
    /// Parallelogramm, die Grundform der Oberfläche.
    pub fn skew(&self, r: Rect, c: Color32) {
        self.p.add(Shape::convex_polygon(skewed(r), c, Stroke::NONE));
    }
    pub fn skew_line(&self, r: Rect, s: Stroke) {
        self.p.add(Shape::closed_line(skewed(r), s));
    }
    /// Verlauf von links (Farbe) nach rechts (durchsichtig).
    pub fn fade_x(&self, r: Rect, l: Color32, rr: Color32) {
        let mut m = egui::Mesh::default();
        for (p, c) in [(r.left_top(), l), (r.right_top(), rr), (r.right_bottom(), rr), (r.left_bottom(), l)] {
            m.colored_vertex(p, c);
        }
        m.add_triangle(0, 1, 2);
        m.add_triangle(0, 2, 3);
        self.p.add(m);
    }
    pub fn fade_y(&self, r: Rect, t: Color32, b: Color32) {
        let mut m = egui::Mesh::default();
        for (p, c) in [(r.left_top(), t), (r.right_top(), t), (r.right_bottom(), b), (r.left_bottom(), b)] {
            m.colored_vertex(p, c);
        }
        m.add_triangle(0, 1, 2);
        m.add_triangle(0, 2, 3);
        self.p.add(m);
    }
    pub fn bar(&self, r: Rect, v: f32, c: Color32) {
        self.skew(r, a(INK, 0.6));
        let mut f = r.shrink(2.0 * self.k);
        f.set_width(f.width() * v.clamp(0.0, 1.0));
        if f.width() > 3.0 {
            self.skew(f, c);
        }
    }
}

fn skew_offset(r: Rect) -> f32 {
    (r.height() * 0.22).min(r.width() * 0.4)
}

/// Dieselbe Schräge wie beim Zeichnen, ohne die freien Ecken der Hitbox.
pub fn skew_contains(r: Rect, p: Pos2) -> bool {
    if !r.contains(p) || r.height() <= 0.0 {
        return false;
    }
    let d = skew_offset(r);
    let left = r.left() + d * (r.bottom() - p.y) / r.height();
    p.x >= left && p.x <= left + r.width() - d
}

fn skewed(r: Rect) -> Vec<Pos2> {
    let d = skew_offset(r);
    vec![pos2(r.left() + d, r.top()), pos2(r.right(), r.top()), pos2(r.right() - d, r.bottom()), pos2(r.left(), r.bottom())]
}

pub fn time(t: f32) -> String {
    let t = t.max(0.0);
    let ms = (t * 1000.0).round() as u32;
    format!("{}:{:02}.{:03}", ms / 60_000, ms / 1000 % 60, ms % 1000)
}

pub fn thousands(v: u32) -> String {
    if v >= 1000 { format!("{}.{:03}", v / 1000, v % 1000) } else { v.to_string() }
}

/// Streckenkarte in ein Rechteck einpassen.
pub fn fit(pts: &[glam::Vec2], r: Rect) -> impl Fn(glam::Vec2) -> Pos2 + use<> {
    let (mut lo, mut hi) = (glam::Vec2::MAX, glam::Vec2::MIN);
    for p in pts {
        lo = lo.min(*p);
        hi = hi.max(*p);
    }
    let sz = hi - lo;
    let k = (r.width() / sz.x).min(r.height() / sz.y);
    let c = (lo + hi) * 0.5;
    let m = r.center();
    move |p| m + Vec2::new((p.x - c.x) * k, (p.y - c.y) * k)
}
