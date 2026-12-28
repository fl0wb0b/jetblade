use super::*;
use egui::Painter;
use performance::LABELS;

pub(in crate::app) const BASE: Color32 = Color32::from_rgb(7, 15, 27);
pub(in crate::app) const PANEL: Color32 = Color32::from_rgb(15, 31, 49);
pub(in crate::app) const RAIL: Color32 = Color32::from_rgb(36, 57, 76);
pub(in crate::app) const LINE: Color32 = Color32::from_rgb(65, 93, 111);
pub(in crate::app) const ICE: Color32 = Color32::from_rgb(87, 224, 255);
const ORANGE: Color32 = Color32::from_rgb(255, 131, 62);
pub(in crate::app) const PLAYER: [Color32; 2] = [ICE, ORANGE];
pub(in crate::app) const LEFT: Align2 = Align2::LEFT_CENTER;
pub(in crate::app) const MID: Align2 = Align2::CENTER_CENTER;
pub(in crate::app) const RIGHT: Align2 = Align2::RIGHT_CENTER;

fn paint_color(c: [f32; 3]) -> Color32 {
    let [r, g, b] = c.map(|x| (255. * x.powf(1. / 2.2)) as u8);
    Color32::from_rgb(r, g, b)
}
fn accent(c: &Craft) -> Color32 {
    paint_color(c.glow)
}
pub(in crate::app) fn frame(k: &Ink, r: Rect, width: f32, c: Color32) {
    k.p.rect_stroke(r, 0., Stroke::new(width * k.k, c), egui::StrokeKind::Inside);
}

pub(in crate::app) fn text(k: &Ink, at: Pos2, align: Align2, s: &str, size: f32, c: Color32) {
    k.p.text(at, align, s, font(W::Bold, size * k.k), c);
}
pub(in crate::app) fn name(
    k: &Ink,
    at: Pos2,
    align: Align2,
    s: &str,
    size: f32,
    width: f32,
    c: Color32,
) {
    let fit = width * k.k / k.width(s, W::Black, size).max(1.);
    k.slant(at, align, s, W::Black, size * fit.min(1.), c);
}
pub(in crate::app) fn button(k: &Ink, r: Rect, s: &str, c: Color32, primary: bool, hot: bool) {
    let color = if hot { PAPER } else { c };
    k.skew(r, if primary { color } else { PANEL });
    if !primary {
        k.skew_line(r, Stroke::new(1.5 * k.k, color));
    }
    text(
        k,
        r.center(),
        MID,
        s,
        19.,
        if primary { BASE } else { color },
    );
}

fn bar(k: &Ink, r: Rect, value: f32, marker: Option<f32>, c: Color32) {
    k.p.rect_filled(r, 0., RAIL);
    let mut filled = r;
    filled.set_width(value * r.width());
    k.p.rect_filled(filled, 0., c);
    for j in 1..10 {
        let x = r.left() + r.width() * j as f32 / 10.;
        k.p.line_segment(
            [pos2(x, r.top()), pos2(x, r.bottom())],
            Stroke::new(2. * k.k, PANEL),
        );
    }
    if let Some(v) = marker {
        let x = r.left() + v * r.width();
        let line = [pos2(x, r.top() - 3. * k.k), pos2(x, r.bottom() + 3. * k.k)];
        k.p.line_segment(line, Stroke::new(5. * k.k, BASE));
        k.p.line_segment(line, Stroke::new(2. * k.k, PAPER));
    }
}

impl Hangar {
    pub(in crate::app) fn background(&self, p: &Painter, full: Rect) {
        let z = Layout::new(full, false, false).z;
        let k = Ink { p, k: z };
        k.fade_y(full, Color32::from_rgb(17, 34, 52), BASE);
        let step = 36. * z;
        for i in 0..=(full.width() / step) as usize {
            let x = full.left() + i as f32 * step;
            p.line_segment(
                [pos2(x, full.top()), pos2(x, full.bottom())],
                Stroke::new(1., a(LINE, 0.18)),
            );
        }
        let offset = (self.angle / std::f32::consts::TAU * 8.).rem_euclid(1.);
        for i in 0..=(full.height() / step) as usize {
            let y = full.top() + (i as f32 + offset) * step;
            p.line_segment(
                [pos2(full.left(), y), pos2(full.right(), y)],
                Stroke::new(1., a(LINE, 0.18)),
            );
        }
    }

    pub(in crate::app) fn header(
        &self,
        k: &Ink,
        l: Layout,
        mode: Mode,
        title: &str,
        step: usize,
        accent: Color32,
    ) {
        let w = l.width();
        let label = match mode {
            Mode::Cup => "CUP",
            Mode::Time => "ZEITFAHREN",
            Mode::Single => "EINZELRENNEN",
            Mode::Knockout => "ABRÄUMER",
            Mode::Duel => "DUELL",
        };
        let r = l.rect(0., 0., w, 61.);
        k.fade_x(r, BASE, a(BASE, 0.72));
        for j in 0..3 {
            k.skew(
                l.rect(25. + j as f32 * 12., 17., 15., 30.),
                if j == 2 { PAPER } else { RED },
            );
        }
        k.slant(
            l.rect(77., 29., 0., 0.).min,
            LEFT,
            title,
            W::Black,
            39.,
            PAPER,
        );
        text(
            k,
            l.rect(
                w - if mode == Mode::Time { 464. } else { 593. },
                32.,
                0.,
                0.,
            )
            .min,
            RIGHT,
            label,
            18.,
            STEEL,
        );
        for (i, s) in [
            "01   GLEITER",
            "02   TUNING",
            if mode == Mode::Cup {
                "03   CUP"
            } else {
                "03   STRECKE"
            },
            "04   SETUP",
        ]
        .into_iter()
        .enumerate()
        {
            if mode == Mode::Time && i == 3 {
                break;
            }
            let active = i == step;
            let tab = l.rect(
                w - (if mode == Mode::Time { 436. } else { 565. }) + i as f32 * 136.,
                14.,
                133.,
                34.,
            );
            k.skew(tab, if active { accent } else { RAIL });
            text(
                k,
                tab.center(),
                MID,
                s,
                16.,
                if active { BASE } else { STEEL },
            );
        }
        k.p.rect_filled(l.rect(24., 60., w - 48., 1.), 0., LINE);
    }

    fn grid(&self, k: &Ink, l: Layout, save: &Save, hover: Option<Pos2>, pulse: f32) {
        let z = l.z;
        let hit = |r: Rect| hover.is_some_and(|p| r.contains(p));
        for (i, c) in CRAFTS.iter().enumerate() {
            let r = l.cell(i);
            self.portraits.paint(k, c.no, r, true, 1.);
            if !save.craft[..l.players()].contains(&i) {
                if hit(r) {
                    frame(k, r.expand(z * 2.), 2.5, PAPER);
                } else {
                    k.p.rect_filled(r, 0., a(BASE, 0.14));
                    frame(k, r, 1., LINE);
                }
            }
        }
        for h in 0..l.players() {
            let r = l.cell(save.craft[h]);
            let shared = l.duel && save.craft[0] == save.craft[1];
            let c = if l.duel { PLAYER[h] } else { GOLD };
            let outer = r.expand(3. * z);
            if shared {
                if h == 0 {
                    frame(k, outer.expand(z), 5., BASE);
                }
                let mut clip = outer.expand(z);
                if h == 0 {
                    clip.max.x = outer.center().x;
                } else {
                    clip.min.x = outer.center().x;
                }
                k.p.with_clip_rect(clip).rect_stroke(
                    outer,
                    0.,
                    Stroke::new((3. + pulse) * z, c),
                    egui::StrokeKind::Inside,
                );
            } else {
                frame(k, outer.expand(z), 5., BASE);
                frame(k, outer, 3. + pulse, c);
            }
            let corner = r.left_bottom() + vec2(if h == 0 { 0. } else { 50. }, -18.) * z;
            let tag = Rect::from_min_size(corner, vec2(29., 20.) * z);
            k.p.rect_filled(tag, 0., c);
            text(
                k,
                tag.center(),
                MID,
                if h == 0 { "P1" } else { "P2" },
                15.,
                BASE,
            );
        }
        for h in 0..2 {
            let r = l.side(h);
            let w = r.width() / z;
            let c = if l.duel {
                PLAYER[h]
            } else {
                accent(&CRAFTS[save.craft[0]])
            };
            let at = |y| pos2(r.center().x, r.top() + z * y);
            k.fade_y(r, a(PANEL, 0.72), a(BASE, 0.55));
            for y in [0., 247.] {
                for j in 0..9 {
                    k.skew(
                        Rect::from_center_size(
                            at(y + 2.) + vec2(j as f32 - 4., 0.) * 10. * z,
                            vec2(6., 4.) * z,
                        ),
                        a(c, 0.55),
                    );
                }
            }
            if l.duel {
                k.slant(
                    at(39.),
                    MID,
                    if h == 0 { "P1" } else { "P2" },
                    W::Black,
                    42.,
                    c,
                );
                for (i, s) in (if h == 0 {
                    ["W A S D", "Leertaste", "Esc"]
                } else {
                    ["Pfeile", "Enter", "Zurücktaste"]
                })
                .iter()
                .enumerate()
                {
                    text(k, at(80. + i as f32 * 26.), MID, s, 17., PAPER);
                }
                let m = l.mouse(h);
                button(
                    k,
                    m,
                    if self.mouse == h {
                        "Maus aktiv"
                    } else {
                        "Maus"
                    },
                    c,
                    self.mouse == h,
                    hit(m),
                );
                text(
                    k,
                    at(225.),
                    MID,
                    if self.ready[h] { "BEREIT" } else { "WÄHLT" },
                    16.,
                    c,
                );
            } else {
                let sign = if h == 0 { 1. } else { -1. };
                for i in 0..3 {
                    let p = at(126.) + vec2(sign * (i as f32 - 1.) * w * 0.18, 0.) * z;
                    let arm = vec2(0., 44.) * z;
                    let d = vec2(sign * 18., 0.) * z;
                    k.p.add(egui::Shape::line(
                        vec![p - arm - d * 0.5, p + d * 0.5, p + arm - d * 0.5],
                        Stroke::new(9. * z, a(c, 0.10 + i as f32 * 0.13)),
                    ));
                }
            }
        }
    }

    fn hero(&self, k: &Ink, l: Layout, h: usize, c: &Craft) {
        let r = l.portrait(h);
        let anim = &self.display[h];
        if let Some(old) = anim.previous {
            self.portraits.paint(k, CRAFTS[old].no, r, false, 1.);
        }
        self.portraits.paint(k, c.no, r, false, anim.blend);
        frame(k, r, 2., accent(c));
        let z = l.z;
        let badge = Rect::from_min_size(r.left_bottom() - vec2(0., 25.) * z, vec2(46., 25.) * z);
        k.p.rect_filled(badge, 0., BASE);
        text(k, badge.center(), MID, &format!("#{:02}", c.no), 17., PAPER);
        let bottom = Rect::from_min_size(
            r.left_bottom(),
            vec2(r.width(), if l.duel { 36. } else { 52. } * z),
        );
        k.p.rect_filled(bottom, 0., PANEL);
        name(
            k,
            bottom.center(),
            MID,
            c.pilot,
            if l.duel { 19. } else { 26. },
            r.width() / z - 10.,
            PAPER,
        );
    }

    fn showroom(&self, k: &Ink, l: Layout, h: usize, c: &Craft) {
        let r = l.preview(h);
        let z = l.z;
        let tint = accent(c);
        frame(k, r, 1., LINE);
        let fade = 1. - self.display[h].blend;
        k.p.rect_filled(r, 0., a(BASE, 0.45 * fade));
        let size = if l.duel { 36. } else { 52. };
        let plaque = Rect::from_min_size(r.left_bottom(), vec2(r.width(), size * z));
        k.fade_x(plaque, RAIL, PANEL);
        let chip_width = if l.duel { 43. } else { 68. };
        for (i, color) in [c.a, c.b].into_iter().enumerate() {
            k.skew(
                l.within(
                    plaque,
                    10. + (chip_width - 12.) * i as f32 * 0.5,
                    8.,
                    chip_width * 0.5,
                    size - 16.,
                ),
                paint_color(color),
            );
        }
        let at = plaque.center() + vec2(chip_width * 0.45, 0.) * z;
        name(
            k,
            at,
            MID,
            &c.name.to_uppercase(),
            if l.duel { 24. } else { 34. },
            r.width() / z - chip_width - 24.,
            PAPER,
        );
        for x in [r.left(), r.right() - z * 38.] {
            k.p.rect_filled(
                Rect::from_min_size(pos2(x, r.top()), vec2(38., 3.) * z),
                0.,
                tint,
            );
        }
    }
}

fn value(i: usize, v: f32) -> String {
    match i {
        0 => format!("{v:.1} km/h"),
        1 => format!("{v:.3} /s"),
        _ => format!("{:.0} %", 100. * v),
    }
    .replace('.', ",")
}

fn delta(i: usize, now: f32, base: f32) -> String {
    let d = now - base;
    if d == 0. {
        return "=".into();
    }
    if i == 0 {
        format!("{d:+.1}")
    } else {
        format!("{d:+.3}")
    }
    .replace('.', ",")
}

impl Hangar {
    fn stats(&self, k: &Ink, l: Layout, h: usize, c: &Craft, tune: f32) {
        let panel = l.panel(h);
        let width = panel.width() / l.z;
        let now = sheet(c, tune);
        let base = sheet(c, FACTORY);
        let tint = accent(c);
        let bars = self.display[h].bars;
        let grade = |i: usize| Craft::grade(now.bars[i]);
        let weight = format!("{} kg", thousands(c.weight as u32));
        if l.duel && !l.tuning {
            for i in 0..N {
                let w = width / 5.;
                let tile = l.within(panel, w * i as f32, 242., w - 2., 62.);
                k.p.rect_filled(tile, 0., PANEL);
                let label = LABELS[i];
                text(
                    k,
                    tile.center() - vec2(0., 18.) * l.z,
                    MID,
                    label,
                    15.,
                    STEEL,
                );
                let r = l.within(tile, 8., 35., w - 43., 9.);
                bar(k, r, bars[i], None, tint);
                k.slant(
                    tile.right_center() + vec2(-18., 7.) * l.z,
                    MID,
                    grade(i),
                    W::Black,
                    24.,
                    PAPER,
                );
            }
            return;
        }
        let r = match (l.duel, l.tuning) {
            (true, _) => l.within(panel, 0., 266., width, 146.),
            (_, true) => l.within(panel, 0.57 * width + 16., 0., 0.43 * width - 16., 389.),
            _ => l.within(panel, width - 304., 0., 304., 304.),
        };
        let w = r.width() / l.z;
        let at = |x, y| r.min + vec2(x, y) * l.z;
        k.p.rect_filled(r, 0., PANEL);
        frame(k, r, 1., LINE);
        let head = if l.duel { 25. } else { 38. };
        k.p.rect_filled(l.within(r, 0., 0., w, head), 0., RAIL);
        text(
            k,
            at(14., head * 0.5),
            LEFT,
            "LEISTUNG",
            if l.duel { 15. } else { 19. },
            PAPER,
        );
        text(
            k,
            at(w - 14., head * 0.5),
            RIGHT,
            if l.tuning {
                "Differenz zum Werk"
            } else {
                &weight
            },
            if l.duel { 15. } else { 17. },
            STEEL,
        );
        if !l.duel && l.tuning {
            text(k, at(0.5 * w, head * 0.5), MID, &weight, 17., STEEL);
        }
        for i in 0..N {
            let mark = l.tuning.then_some(base.bars[i]);
            let (y, by, step) = if l.duel {
                (37., 37., 23.)
            } else if l.tuning {
                (62., 85., 68.)
            } else {
                (55., 73., 52.)
            };
            let y = y + step * i as f32;
            let by = by + step * i as f32;
            let val = value(i, now.values[i]);
            let sign = delta(i, now.values[i], base.values[i]);
            let diff = if now.values[i] > base.values[i] {
                MINT
            } else if now.values[i] < base.values[i] {
                ORANGE
            } else {
                STEEL
            };
            if l.duel {
                text(k, at(14., y), LEFT, LABELS[i], 16., PAPER);
                bar(
                    k,
                    l.within(r, 149., by - 4., w - 383., 8.),
                    bars[i],
                    mark,
                    tint,
                );
                text(k, at(w - 201., y), MID, grade(i), 18., PAPER);
                text(k, at(w - 98., y), RIGHT, &val, 15., STEEL);
                text(k, at(w - 14., y), RIGHT, &sign, 16., diff);
            } else {
                let sz = if l.tuning { 22. } else { 18. };
                text(k, at(14., y), LEFT, LABELS[i], sz, PAPER);
                text(
                    k,
                    at(if l.tuning { w - 158. } else { w - 48. }, y),
                    RIGHT,
                    &val,
                    sz - 2.,
                    STEEL,
                );
                if l.tuning {
                    text(k, at(w - 64., y), RIGHT, &sign, 20., diff);
                }
                bar(
                    k,
                    l.within(r, 14., by - 5., w - 64., if l.tuning { 13. } else { 10. }),
                    bars[i],
                    mark,
                    tint,
                );
                k.slant(
                    at(w - 26., y + 7.),
                    MID,
                    grade(i),
                    W::Black,
                    if l.tuning { 35. } else { 29. },
                    PAPER,
                );
            }
        }
    }

    fn setup(&self, k: &Ink, l: Layout, h: usize, tune: f32, hover: Option<Pos2>) {
        let panel = l.panel(h);
        let w = panel.width() / l.z;
        let tint = PLAYER[h];
        let r = l.slider(h);
        let rail = l.rail(h);
        let at = |x, y| pos2(x, r.center().y + y * l.z);
        let hit = |r: Rect| !self.ready[h] && hover.is_some_and(|p| r.contains(p));
        let dragging = self.drag == Some(h);
        let col = if dragging || hit(r) { GOLD } else { tint };
        let sz = if l.duel { 17. } else { 21. };
        let y = if l.duel { -34. } else { -46. };
        k.p.rect_filled(
            l.within(
                panel,
                0.,
                if l.duel { 416. } else { 405. },
                w,
                if l.duel { 150. } else { 161. },
            ),
            0.,
            PANEL,
        );
        text(k, at(r.left(), y), LEFT, "Beschleunigung", sz, PAPER);
        text(k, at(r.right(), y), RIGHT, "Höchsttempo", sz, PAPER);
        text(
            k,
            at(r.center().x, y),
            MID,
            &format!("{:.0} %", 100. * tune),
            sz + 3.,
            tint,
        );
        k.p.rect_filled(r, 0., BASE);
        let x = egui::lerp(rail.clone(), tune);
        let track = Rect::from_min_max(at(*rail.start(), -4.), at(*rail.end(), 4.));
        k.p.rect_filled(track, 0., LINE);
        k.p.rect_filled(Rect::from_min_max(track.min, at(x, 4.)), 0., col);
        for i in 0..=4 {
            let x = egui::lerp(rail.clone(), i as f32 * 0.25);
            let d = if i == 2 { 14. } else { 8. };
            k.p.line_segment([at(x, -d), at(x, d)], Stroke::new(l.z * 2., PAPER));
        }
        k.skew(
            Rect::from_center_size(at(x, 0.), vec2(17., if dragging { 34. } else { 30. }) * l.z),
            if dragging { GOLD } else { PAPER },
        );
        text(
            k,
            at(r.center().x, if l.duel { 31. } else { 44. }),
            MID,
            "Werk  50 %",
            sz - 2.,
            STEEL,
        );
        let reset = l.reset(h);
        button(
            k,
            reset,
            if l.duel && h == 1 {
                "Werk  (− / Pad X)"
            } else {
                "Werk  (F / Pad X)"
            },
            if self.ready[h] { LINE } else { tint },
            false,
            hit(reset),
        );
    }

    fn footer(&self, k: &Ink, l: Layout, hover: Option<Pos2>) {
        let w = l.width();
        let hit = |r: Rect| hover.is_some_and(|p| r.contains(p));
        let bar = l.rect(0., 654., w, 66.);
        k.p.rect_filled(bar, 0., BASE);
        k.p.rect_filled(l.rect(24., 654., w - 48., 1.), 0., LINE);
        button(k, l.back(), "Zurück", PAPER, false, hit(l.back()));
        let tip = match (l.duel, l.tuning) {
            (false, false) => {
                "WASD / Pfeile   wählen      ·      Enter / Leertaste   weiter      ·      Esc   zurück"
            }
            (false, true) => {
                "A / D  oder  Pfeile   abstimmen      ·      Tab   wechseln      ·      Esc   zurück"
            }
            (true, false) => {
                "Stick / Steuerkreuz   wählen     ·     A   bereit     ·     B   zurück"
            }
            (true, true) => {
                "P1   A / D  ·  Leertaste  ·  Esc       P2   Pfeile  ·  Enter  ·  Zurücktaste"
            }
        };
        let center = if l.duel { w * 0.5 + 89. } else { w * 0.5 - 53. };
        text(
            k,
            l.rect(center, 684., 0., 0.).min,
            MID,
            tip,
            if l.duel { 16. } else { 17. },
            STEEL,
        );
        for h in 0..l.players() {
            let r = l.confirm(h);
            let label = if !l.duel {
                if l.tuning {
                    "Tuning bestätigen   ›"
                } else {
                    "Zum Feintuning   ›"
                }
            } else if self.ready[h] {
                ["P1   Korrigieren", "P2   Korrigieren"][h]
            } else {
                ["P1   Bestätigen", "P2   Bestätigen"][h]
            };
            button(
                k,
                r,
                label,
                if l.duel { PLAYER[h] } else { RED },
                !self.ready[h],
                hit(r),
            );
        }
    }
}

impl App {
    pub(in crate::app) fn paint_hangar(&self, p: &Painter, full: Rect) {
        let l = Layout::new(full, self.mode == Mode::Duel, self.screen == Screen::Tune);
        let k = &Ink { p, k: l.z };
        let ui = &self.hangar;
        let hover = p.ctx().input(|i| i.pointer.hover_pos());
        ui.header(
            k,
            l,
            self.mode,
            if l.tuning {
                "FEINTUNING"
            } else {
                "GLEITERAUSWAHL"
            },
            l.tuning as usize,
            ICE,
        );
        for h in 0..l.players() {
            let c = &CRAFTS[self.save.craft[h]];
            if l.duel {
                let b = l.panel(h);
                let w = b.width() / l.z;
                let top = l.within(b, 0., 0., w, 31.);
                let col = PLAYER[h];
                p.rect_filled(top, 0., RAIL);
                let chip = l.within(top, 0., 0., 54., 31.);
                p.rect_filled(chip, 0., col);
                text(
                    k,
                    chip.center(),
                    MID,
                    if h == 0 { "P1" } else { "P2" },
                    20.,
                    BASE,
                );
                let label = if ui.ready[h] {
                    "BEREIT"
                } else if l.tuning {
                    "ABSTIMMUNG"
                } else {
                    "WÄHLT"
                };
                let title = if l.tuning {
                    format!("{}   /   {} kg", c.pilot, thousands(c.weight as u32))
                } else {
                    format!("{}   /   {} kg", c.name, thousands(c.weight as u32))
                };
                text(
                    k,
                    chip.right_center() + vec2(12., 0.) * l.z,
                    LEFT,
                    &title,
                    17.,
                    PAPER,
                );
                text(
                    k,
                    top.right_center() - vec2(12., 0.) * l.z,
                    RIGHT,
                    label,
                    18.,
                    if ui.ready[h] { MINT } else { col },
                );
            }
            ui.showroom(k, l, h, c);
            ui.stats(k, l, h, c, self.save.tune[h]);
            if l.tuning {
                ui.setup(k, l, h, self.save.tune[h], hover);
            } else {
                ui.hero(k, l, h, c);
            }
        }
        if !l.tuning {
            let pulse = if self.save.reduced_motion {
                0.
            } else {
                0.5 + 0.5 * (self.time * 4.).sin()
            };
            ui.grid(k, l, &self.save, hover, pulse);
        }
        ui.footer(k, l, hover);
    }
}
