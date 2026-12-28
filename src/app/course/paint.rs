//! Ein Satz Rechtecke für Zeiger, OpenGL und egui. Maße im 720er Hangarraster.
use super::*;
use egui::Shape;
use hangar::{STEEL, paint::*};
mod setup;

pub(super) fn window(l: Layout) -> Rect {
    l.rect(254., 75., l.width() - 610., 370.)
}
fn side(l: Layout) -> Rect {
    l.rect(l.width() - 344., 75., 320., 431.)
}
pub(super) fn groups(l: Layout, mode: Mode, c: Choice) -> impl Iterator<Item = (usize, Rect)> {
    let count = Choice::count(mode);
    let visible = count.min(4);
    let first = c.group.saturating_sub(visible - 1);
    let h = 441. / visible as f32;
    (0..visible).map(move |i| (i + first, l.rect(24., 75. + i as f32 * h, 218., h - 10.)))
}
pub(super) fn cards(l: Layout, c: Choice) -> impl Iterator<Item = (usize, Rect)> {
    let count = if c.random() { 0 } else { order(c.group).len() };
    let visible = count.min(4);
    let first = c.index.saturating_sub(visible - 1);
    let w = (l.width() - 38.) / visible.max(1) as f32;
    (0..visible).map(move |i| (i + first, l.rect(24. + i as f32 * w, 541., w - 10., 100.)))
}
pub(super) fn arrows(l: Layout, c: Choice) -> impl Iterator<Item = (i32, Rect)> {
    let show = !c.random() && order(c.group).len() > 4;
    [-1, 1]
        .into_iter()
        .enumerate()
        .filter(move |_| show)
        .map(move |(j, d)| (d, l.rect(l.width() - 115. + j as f32 * 47., 511., 43., 26.)))
}
pub(super) fn level_rect(l: Layout, i: usize) -> Rect {
    setup::level(l, i)
}
fn point(r: Rect, k: &Ink, x: f32, y: f32) -> Pos2 {
    r.min + vec2(x, y) * k.k
}
fn hot(k: &Ink, r: Rect) -> bool {
    k.p.ctx()
        .input(|i| i.pointer.hover_pos().is_some_and(|p| r.contains(p)))
}
fn fill(k: &Ink, r: Rect, color: Color32) {
    k.p.rect_filled(r, 0., color);
}
fn line(k: &Ink, r: Rect, y: f32, col: Color32) {
    let p = point(r, k, 14., y);
    k.p.line_segment([p, pos2(r.right() - 14. * k.k, p.y)], Stroke::new(k.k, col));
}
fn scale_text(k: &Ink, at: Pos2, s: &str, size: f32, max: f32, c: Color32) {
    let fit = (max * k.k / k.width(s, W::Bold, size).max(1.)).min(1.);
    text(k, at, LEFT, s, size * fit, c);
}
fn colors(choice: Choice) -> Color32 {
    SERIES.get(choice.group).map_or(ICE, |s| s.light)
}

// Geometrische Vektorzeichen in einem lokalen Koordinatensystem von -1 bis 1.
pub(super) fn emblem(k: &Ink, center: Pos2, radius: f32, series: &Series, strength: f32) {
    let radius = radius * k.k * strength;
    let at = |x: f32, y: f32| center + vec2(x, y) * radius;
    let face = |pts: &[(f32, f32)], color| {
        k.p.add(Shape::convex_polygon(
            pts.iter().map(|&(x, y)| at(x, y)).collect(),
            color,
            Stroke::NONE,
        ));
    };
    let (hi, lo) = (series.light, series.dark);
    match series.mark {
        Mark::Rock => {
            face(
                &[
                    (-0.88, -0.43),
                    (-0.16, -0.96),
                    (0.54, -0.82),
                    (0.92, -0.32),
                    (0., -0.02),
                ],
                hi,
            );
            face(
                &[(-0.92, -0.33), (-0.08, 0.06), (-0.18, 0.90), (-0.80, 0.52)],
                lo,
            );
            face(
                &[(0.04, 0.08), (0.92, -0.21), (0.66, 0.58), (-0.06, 0.91)],
                hi,
            );
            face(
                &[
                    (-0.84, -0.45),
                    (-0.16, -0.96),
                    (0.18, -0.88),
                    (-0.22, -0.56),
                ],
                PAPER,
            );
            face(&[(-0.07, 0.87), (0.30, 0.26), (0.65, 0.54)], lo);
            face(&[(-0.83, 0.06), (-0.36, 0.43), (-0.58, 0.52)], hi);
        }
        Mark::Prism => {
            face(
                &[(-0.97, -0.14), (-0.26, -0.91), (-0.08, -0.23), (0., 0.93)],
                lo,
            );
            face(&[(-0.18, -0.96), (0.54, -0.73), (0., -0.31)], PAPER);
            face(
                &[(0.62, -0.68), (0.96, -0.17), (0.06, 0.87), (0.05, -0.22)],
                hi,
            );
            face(&[(-0.93, -0.12), (-0.16, -0.18), (-0.08, 0.72)], hi);
            face(&[(0.19, 0.50), (0.44, -0.14), (0.91, -0.16)], lo);
            face(&[(-1.06, 0.16), (-0.60, 0.33), (-0.44, 0.54)], PAPER);
        }
        Mark::Wind => {
            for blade in 0..3 {
                let mut pts = vec![];
                for i in 0..=17 {
                    let u = i as f32 / 17.;
                    let t = std::f32::consts::TAU * blade as f32 / 3. + 2.45 * u;
                    let radius = 0.28 + 0.69 * u;
                    pts.push(at(t.cos() * radius, t.sin() * radius));
                }
                for i in 0..17 {
                    let t = i as f32 / 17.;
                    let edge = center
                        + (pts[i] - center) * (0.94 - 0.52 * (t * std::f32::consts::PI).sin());
                    let next = center
                        + (pts[i + 1] - center)
                            * (0.94 - 0.52 * ((t + 1. / 17.) * std::f32::consts::PI).sin());
                    k.p.add(Shape::convex_polygon(
                        vec![edge, pts[i], pts[i + 1], next],
                        if blade == 2 { lo } else { hi },
                        Stroke::NONE,
                    ));
                }
            }
            k.p.circle_filled(center, radius * 0.15, PAPER);
        }
    }
}
impl Browser {
    pub(super) fn photo(&self, k: &Ink, id: usize, r: Rect, alpha: f32) -> bool {
        let Some(cell) = self.thumbnails.get(id) else {
            return false;
        };
        let Some(tex) = cell.get_or_init(|| {
            let img = image::load_from_memory_with_format(SHOTS[id], image::ImageFormat::Jpeg)
                .ok()?
                .into_rgb8();
            let data =
                egui::ColorImage::from_rgb([img.width() as usize, img.height() as usize], &img);
            Some(k.p.ctx().load_texture(
                format!("Strecke {id}"),
                data,
                egui::TextureOptions::LINEAR,
            ))
        }) else {
            return false;
        };
        let aspect = r.aspect_ratio() / tex.aspect_ratio();
        let uv =
            Rect::from_center_size(pos2(0.5, 0.5), vec2(aspect.min(1.), (1. / aspect).min(1.)));
        k.p.image(tex.id(), r, uv, a(Color32::WHITE, alpha));
        true
    }
    fn rails(&self, k: &Ink, l: Layout, mode: Mode, save: &Save) {
        for (i, r) in groups(l, mode, self.choice) {
            let on = self.choice.group == i;
            let c = SERIES.get(i).map_or(ICE, |s| s.light);
            fill(k, r, PANEL);
            k.fade_x(r, a(c, if on { 0.25 } else { 0.05 }), a(BASE, 0.2));
            frame(
                k,
                r,
                if on { 2. } else { 1. },
                if on {
                    c
                } else if hot(k, r) {
                    PAPER
                } else {
                    LINE
                },
            );
            if on {
                fill(k, Rect::from_min_size(r.min, vec2(5. * k.k, r.height())), c);
            }
            let y = r.center().y;
            let at = |x: f32, dy: f32| pos2(r.left() + x * k.k, y + dy * k.k);
            let fg = if on { c } else { PAPER };
            if let Some(series) = SERIES.get(i) {
                let anim = if on {
                    1. + (self.reveal * std::f32::consts::PI).sin() * 0.13
                } else {
                    0.88
                };
                emblem(k, at(45., 0.), 34., series, anim);
                name(k, at(86., -10.), LEFT, CUPS[i].0, 23., 123., fg);
                text(k, at(86., 16.), LEFT, CUPS[i].1, 17., STEEL);
                if mode == Mode::Cup
                    && let Some(rank) = save.cups.get(&format!("{i}-{}", save.level))
                {
                    text(
                        k,
                        at(86., 42.),
                        LEFT,
                        &format!("Platz {rank} · {}", LEVELS[save.level]),
                        15.,
                        c,
                    );
                }
                for j in 0..3 {
                    k.skew(
                        l.within(r, 175. + 10. * j as f32, 9., 8., 9.),
                        if j <= i { c } else { RAIL },
                    );
                }
            } else {
                k.slant(at(45., 0.), MID, "?", W::Black, 49., ICE);
                name(k, at(86., -10.), LEFT, "Zufall", 24., 118., fg);
                text(k, at(86., 16.), LEFT, "Generiert", 16., STEEL);
            }
        }
    }
    fn hero(&self, k: &Ink, l: Layout) {
        let r = window(l);
        let z = k.k;
        let c = colors(self.choice);
        let id = self.choice.id();
        let route = &self.routes[id];
        let tr = &route.tr;
        let live = self.live();
        if !live {
            fill(k, r, PANEL);
            if !self.photo(k, id, r, 1.) {
                route.draw_map(k, r.shrink2(vec2(42., 90.) * z), 0.08, c);
            }
        } else if !self.reduced && self.preview.elapsed < 0.24 {
            self.photo(k, id, r, 1. - self.preview.elapsed / 0.24);
        }
        if let Some(old) = self.previous {
            self.photo(k, old, r, 1. - self.reveal);
        }
        k.fade_y(
            l.within(r, 0., 203., r.width() / z, 167.),
            a(BASE, 0.),
            a(BASE, 0.99),
        );
        let tag = l.within(r, 16., 15., 135., 29.);
        fill(k, tag, a(BASE, 0.89));
        let state = if self.reduced {
            "STANDBILD"
        } else if live {
            "LIVE"
        } else if self.preview.failed == Some(id) || self.preview.fallback {
            "ERSATZ"
        } else {
            "VORSCHAU"
        };
        k.p.circle_filled(point(tag, k, 14., 14.5), 4. * z, c);
        text(k, point(tag, k, 27., 14.), LEFT, state, 16., PAPER);
        let x = 20. + (1. - self.reveal) * 12.;
        text(
            k,
            point(r, k, x, 284.),
            LEFT,
            &tr.place.to_uppercase(),
            19.,
            c,
        );
        name(
            k,
            point(r, k, x, 327.),
            LEFT,
            &tr.name.to_uppercase(),
            51.,
            r.width() / z - 52.,
            PAPER,
        );
        frame(k, r, 1., LINE);
        let desc = l.within(r, 0., 370., r.width() / z, 61.);
        fill(k, desc, PANEL);
        scale_text(
            k,
            point(desc, k, 16., 16.),
            &route.character,
            18.,
            desc.width() / z - 32.,
            c,
        );
        scale_text(
            k,
            point(desc, k, 16., 41.),
            BLURBS
                .get(id)
                .copied()
                .unwrap_or("Für diesen Start erzeugt. Die Vorschau zeigt deinen Kurs."),
            17.,
            desc.width() / z - 32.,
            PAPER,
        );
    }
    fn strip(&self, k: &Ink, l: Layout, mode: Mode) {
        let c = colors(self.choice);
        let z = k.k;
        if self.choice.random() {
            let r = l.rect(24., 526., l.width() - 48., 115.);
            fill(k, r, PANEL);
            name(
                k,
                point(r, k, 20., 33.),
                LEFT,
                "ZUFALLSSTRECKE",
                27.,
                350.,
                c,
            );
            text(
                k,
                point(r, k, 20., 76.),
                LEFT,
                "Ein Kurs für diesen Lauf. Es werden keine Streckenrekorde gespeichert.",
                19.,
                PAPER,
            );
            return;
        }
        let series = order(self.choice.group);
        let caption = if mode == Mode::Cup {
            "RENNFOLGE"
        } else {
            "STRECKEN"
        };
        text(
            k,
            l.rect(24., 523., 0., 0.).min,
            LEFT,
            &format!(
                "{caption}    /    {:02} VON {:02}",
                self.choice.index + 1,
                series.len()
            ),
            16.,
            c,
        );
        if mode == Mode::Cup {
            text(
                k,
                l.rect(
                    l.width() - if series.len() > 4 { 130. } else { 24. },
                    523.,
                    0.,
                    0.,
                )
                .min,
                RIGHT,
                "Start auf Strecke 01",
                16.,
                STEEL,
            );
        }
        for (dir, r) in arrows(l, self.choice) {
            button(k, r, if dir < 0 { "‹" } else { "›" }, c, false, hot(k, r));
        }
        for (i, r) in cards(l, self.choice) {
            let id = series[i];
            let on = i == self.choice.index;
            fill(k, r, PANEL);
            self.photo(k, id, r, 1.);
            k.fade_y(r, a(BASE, 0.05), a(BASE, 0.98));
            if !on {
                fill(k, r, a(BASE, 0.26));
            }
            frame(
                k,
                r,
                if on { 3. } else { 1. },
                if on {
                    c
                } else if hot(k, r) {
                    PAPER
                } else {
                    LINE
                },
            );
            let flag = l.within(r, 0., 0., 51., 28.);
            k.skew(flag, if on { c } else { BASE });
            text(
                k,
                flag.center(),
                MID,
                &format!("{:02}", i + 1),
                17.,
                if on { BASE } else { PAPER },
            );
            name(
                k,
                point(r, k, 13., 77.),
                LEFT,
                TRACKS[id].name,
                24.,
                r.width() / z - 104.,
                if on { c } else { PAPER },
            );
            text(
                k,
                r.right_bottom() - vec2(12., 21.) * z,
                RIGHT,
                &km(self.routes[id].tr.len),
                16.,
                PAPER,
            );
        }
    }
    fn information(&self, k: &Ink, l: Layout, save: &Save, mode: Mode) {
        let r = side(l);
        let z = k.k;
        let id = self.choice.id();
        let route = &self.routes[id];
        let accent = colors(self.choice);
        let at = |x, y| point(r, k, x, y);
        fill(k, r, PANEL);
        frame(k, r, 1., LINE);
        text(k, at(14., 21.), LEFT, "KURSPLAN", 17., STEEL);
        text(k, at(306., 21.), RIGHT, route.rank, 18., accent);
        let phase = if self.reduced {
            0.08
        } else {
            (0.08 + self.clock / 12.).fract()
        };
        route.draw_map(k, l.within(r, 24., 52., 272., 113.), phase, accent);
        line(k, r, 185., RAIL);
        route.profile(k, l.within(r, 15., 224., 290., 46.), accent);
        let timing = mode == Mode::Knockout;
        for (i, (label, value)) in [
            ("Länge", km(route.tr.len)),
            (
                "Runden",
                laps(mode).map_or("offen".into(), |n| n.to_string()),
            ),
            (
                if timing { "Zeitlimit" } else { "Distanz" },
                route.distance(mode),
            ),
        ]
        .iter()
        .enumerate()
        {
            let x = [14., 124., 212.][i];
            text(k, at(x, 294.), LEFT, label, 16., STEEL);
            text(k, at(x, 319.), LEFT, value, 19., PAPER);
        }
        let trial = mode == Mode::Time;
        let rec = best(save, id, trial);
        let panel = l.within(r, 1., 343., 318., 87.);
        fill(
            k,
            panel,
            if trial {
                a(accent, 0.15)
            } else {
                a(BASE, 0.65)
            },
        );
        if trial {
            fill(
                k,
                Rect::from_min_size(panel.min, vec2(z * 4., panel.height())),
                accent,
            );
        }
        for (i, s) in [
            if trial { "Zeitfahren" } else { "Rennbestzeit" },
            "Beste Runde",
        ]
        .iter()
        .enumerate()
        {
            let y = 365. + 40. * i as f32;
            text(
                k,
                at(14., y),
                LEFT,
                s,
                17.,
                if trial { PAPER } else { STEEL },
            );
            name(
                k,
                at(305., y),
                RIGHT,
                &rec[i],
                if trial { 27. } else { 23. },
                159.,
                if i == 0 { accent } else { PAPER },
            );
        }
    }
}
impl Route {
    pub(super) fn draw_map(&self, k: &Ink, r: Rect, phase: f32, accent: Color32) {
        let mut cached = self.map.borrow_mut();
        if cached
            .as_ref()
            .is_none_or(|(rect, z, _)| *rect != r || *z != k.k)
        {
            *cached = Some((r, k.k, hud::map::Projection::new(&self.tr, r, k.k * 1.1)));
        }
        if let Some((_, _, band)) = cached.as_ref() {
            band.preview(k, &self.tr, phase, accent);
        }
    }
    fn profile(&self, k: &Ink, r: Rect, accent: Color32) {
        let z = k.k;
        let at = |x: f32| pos2(x, r.top() - 19. * z);
        text(k, at(r.left()), LEFT, "HÖHENPROFIL", 16., STEEL);
        text(
            k,
            at(r.right()),
            RIGHT,
            &format!("{:.0} – {:.0} m", self.low, self.high),
            16.,
            PAPER,
        );
        fill(k, r, a(BASE, 0.69));
        let height = (self.high - self.low).max(1.);
        let samples = &self.tr.samples;
        let mut path = Vec::new();
        let mut mesh = egui::Mesh::default();
        for i in 0..=samples.len() {
            let q = &samples[i % samples.len()];
            let x = r.left() + r.width() * i as f32 / samples.len() as f32;
            let p = pos2(x, r.bottom() - (q.pos.y - self.low) / height * r.height());
            path.push(p);
            mesh.colored_vertex(p, a(accent, 0.46));
            mesh.colored_vertex(pos2(x, r.bottom()), a(accent, 0.05));
            if i != 0 {
                let b = i as u32 * 2;
                mesh.add_triangle(b - 2, b - 1, b);
                mesh.add_triangle(b, b - 1, b + 1);
            }
        }
        k.p.add(mesh);
        k.p.add(Shape::line(path, Stroke::new(1.75 * z, accent)));
    }
}
impl App {
    pub(in crate::app::course) fn render_browser(&self, p: &egui::Painter, full: Rect) {
        let l = Layout::new(full, false, false);
        let k = &Ink { p, k: l.z };
        let b = &self.course;
        let mode = self.mode;
        let setup = self.screen == Screen::Setup;
        let accent = colors(b.choice);
        let title = if setup {
            "RENNSETUP"
        } else if mode == Mode::Cup {
            "CUP-AUSWAHL"
        } else {
            "STRECKENWAHL"
        };
        self.hangar
            .header(k, l, mode, title, if setup { 3 } else { 2 }, accent);
        if setup {
            self.setup_panels(k, l);
        } else {
            b.rails(k, l, mode, &self.save);
            b.hero(k, l);
            b.information(k, l, &self.save, mode);
            b.strip(k, l, mode);
        }
        let bar = l.rect(0., 654., l.width(), 66.);
        fill(k, bar, BASE);
        line(k, bar, 0., LINE);
        button(k, l.back(), "Zurück", PAPER, false, hot(k, l.back()));
        let label = if setup || mode == Mode::Time {
            "Rennen starten   ›"
        } else {
            "Zum Rennsetup   ›"
        };
        button(k, l.confirm(0), label, accent, true, hot(k, l.confirm(0)));
        let tip = if setup {
            "Pfeile / Tab   KI-Stärke     ·     Enter   Start     ·     Esc   zurück"
        } else {
            "W / S   Cup     ·     A / D   Strecke     ·     Enter   weiter     ·     Esc   zurück"
        };
        text(
            k,
            l.rect(l.width() * 0.5 - 53., 684., 0., 0.).min,
            MID,
            tip,
            17.,
            STEEL,
        );
        if b.reveal < 1. {
            fill(k, l.area, a(BASE, (1. - b.reveal) * 0.22));
        }
    }
}
