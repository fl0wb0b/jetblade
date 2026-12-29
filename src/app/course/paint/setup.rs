use super::*;

fn col(l: Layout, i: usize) -> Rect {
    let w = (l.width() - 76.) / 3.;
    l.rect(24. + (w + 14.) * i as f32, 76., w, 564.)
}
pub(super) fn level(l: Layout, i: usize) -> Rect {
    let r = col(l, 1);
    l.within(r, 16., 92. + i as f32 * 72., r.width() / l.z - 32., 60.)
}
fn panel(k: &Ink, l: Layout, r: Rect, label: &str, c: Color32) {
    fill(k, r, PANEL);
    frame(k, r, 1., LINE);
    let head = l.within(r, 0., 0., r.width() / l.z, 48.);
    k.fade_x(head, a(c, 0.18), a(BASE, 0.35));
    fill(k, Rect::from_min_size(r.min, vec2(5., 48.) * l.z), c);
    text(k, point(r, k, 19., 24.), LEFT, label, 20., c);
}
fn pair(k: &Ink, r: Rect, y: f32, key: &str, value: &str, c: Color32) {
    text(k, point(r, k, 19., y), LEFT, key, 18., STEEL);
    text(
        k,
        point(r, k, r.width() / k.k - 19., y),
        RIGHT,
        value,
        20.,
        c,
    );
}
impl App {
    pub(super) fn setup_panels(&self, k: &Ink, l: Layout) {
        let b = &self.course;
        let c = colors(b.choice);
        let duel = self.mode == Mode::Duel;
        let ko = self.mode == Mode::Knockout;
        let players = if duel { 2 } else { 1 };
        for h in 0..players {
            let mut r = col(l, 0);
            if duel {
                r = l.within(r, 0., 289. * h as f32, r.width() / l.z, 275.);
            }
            let w = r.width() / l.z;
            let color = PLAYER[h];
            let craft = &CRAFTS[self.save.craft[h]];
            panel(k, l, r, &format!("P{}    /    #{}", h + 1, craft.no), color);
            let at = |x, y| point(r, k, x, y);
            let size = if duel { 121. } else { 262. };
            let img = l.within(
                r,
                if duel { 14. } else { (w - size) / 2. },
                if duel { 60. } else { 64. },
                size,
                size,
            );
            self.hangar.setup_portrait(k, craft.no, img);
            frame(k, img, 1., LINE);
            let x = if duel { 148. } else { 19. };
            let y = if duel { 87. } else { 353. };
            name(
                k,
                at(x, y),
                LEFT,
                craft.pilot,
                if duel { 23. } else { 30. },
                w - x - 16.,
                PAPER,
            );
            name(
                k,
                at(x, y + 34.),
                LEFT,
                craft.name,
                if duel { 21. } else { 26. },
                w - x - 16.,
                color,
            );
            text(
                k,
                at(x, y + 67.),
                LEFT,
                &format!("{} kg", thousands(craft.weight as u32)),
                19.,
                STEEL,
            );
            let y = if duel { 202. } else { 464. };
            let t = self.save.tune[h];
            pair(k, r, y, "Feintuning", &format!("{:.0} %", 100. * t), color);
            let bar = l.within(r, 19., y + 21., w - 38., 6.);
            fill(k, bar, RAIL);
            let mark = bar.left_center() + vec2(t * bar.width(), 0.);
            fill(
                k,
                Rect::from_min_max(bar.min, pos2(mark.x, bar.bottom())),
                color,
            );
            k.skew(Rect::from_center_size(mark, vec2(10., 17.) * l.z), PAPER);
            text(
                k,
                at(19., y + if duel { 49. } else { 58. }),
                LEFT,
                "Beschleunigung",
                16.,
                STEEL,
            );
            text(
                k,
                at(w - 19., y + if duel { 49. } else { 58. }),
                RIGHT,
                "Höchsttempo",
                16.,
                STEEL,
            );
        }
        let r = col(l, 1);
        panel(k, l, r, "RENNREGELN", c);
        text(k, point(r, k, 19., 70.), LEFT, "KI-STÄRKE", 17., STEEL);
        for (i, s) in LEVELS.iter().enumerate() {
            let q = level(l, i);
            let on = i == self.save.level;
            let fg = if on { BASE } else { PAPER };
            fill(
                k,
                q,
                if on {
                    c
                } else if hot(k, q) {
                    LINE
                } else {
                    RAIL
                },
            );
            for j in 0..3 {
                let height = 10. + j as f32 * 7.;
                k.skew(
                    l.within(q, 18. + 11. * j as f32, 42. - height, 10., height),
                    if j <= i { fg } else { a(fg, 0.22) },
                );
            }
            text(k, point(q, k, 72., 30.), LEFT, s, 24., fg);
            if on {
                text(
                    k,
                    q.right_center() - vec2(21., 0.) * l.z,
                    RIGHT,
                    "‹   ›",
                    24.,
                    BASE,
                );
            }
        }
        text(
            k,
            point(r, k, 19., 345.),
            LEFT,
            "VOM MODUS FESTGELEGT",
            17.,
            STEEL,
        );
        line(k, r, 368., LINE);
        pair(
            k,
            r,
            396.,
            "KI-Gegner",
            &(CRAFTS.len() - players).to_string(),
            PAPER,
        );
        pair(
            k,
            r,
            445.,
            if ko { "Startzeit" } else { "Runden je Rennen" },
            &if ko {
                format!("{:.0} s", crate::sim::hunt::START_TIME)
            } else {
                LAPS.to_string()
            },
            PAPER,
        );
        line(k, r, 475., LINE);
        let rule = match self.mode {
            Mode::Cup => "Punktewertung über die gesamte Serie",
            Mode::Knockout => "Wer als Letzter übrig bleibt, gewinnt",
            Mode::Duel => "Geteilter Bildschirm für zwei Piloten",
            _ => "Ein Rennen auf dem gewählten Kurs",
        };
        scale_text(
            k,
            point(r, k, 19., 518.),
            rule,
            18.,
            r.width() / l.z - 38.,
            c,
        );
        let r = col(l, 2);
        let w = r.width() / l.z;
        let at = |x, y| point(r, k, x, y);
        if self.mode == Mode::Cup {
            let group = b.choice.group;
            let ids = order(group);
            panel(k, l, r, "CUP-FOLGE", c);
            emblem(k, at(64., 111.), 44., &SERIES[group], 1.);
            name(k, at(125., 99.), LEFT, CUPS[group].0, 31., w - 143., PAPER);
            let pos = self.save.cups.get(&format!("{group}-{}", self.save.level));
            text(
                k,
                at(125., 133.),
                LEFT,
                &format!(
                    "Bester Platz   {}",
                    pos.map_or("—".into(), |n| n.to_string())
                ),
                18.,
                STEEL,
            );
            let h = 316. / ids.len() as f32;
            for (i, &id) in ids.iter().enumerate() {
                let y = 175. + h * i as f32;
                let img = l.within(r, 15., y, 94., h - 10.);
                b.photo(k, id, img, 1.);
                let center = y + (h - 10.) * 0.5;
                text(k, at(121., center), LEFT, &format!("{:02}", i + 1), 19., c);
                name(
                    k,
                    at(158., center - 12.),
                    LEFT,
                    TRACKS[id].name,
                    21.,
                    w - 173.,
                    PAPER,
                );
                text(
                    k,
                    at(158., center + 14.),
                    LEFT,
                    &b.routes[id].distance(Mode::Cup),
                    16.,
                    STEEL,
                );
            }
            line(k, r, 500., LINE);
            let total = ids.iter().map(|&id| b.routes[id].tr.len).sum::<f32>() * LAPS as f32;
            pair(k, r, 531., "Cup-Distanz", &km(total), c);
        } else {
            let id = b.choice.id();
            let route = &b.routes[id];
            panel(k, l, r, "STRECKE", c);
            if b.photo(k, id, l.within(r, 1., 48., w - 2., 163.), 1.) {
                k.fade_y(l.within(r, 0., 85., w, 127.), a(BASE, 0.), BASE);
            }
            name(k, at(18., 172.), LEFT, &route.tr.name, 33., w - 40., PAPER);
            text(k, at(18., 198.), LEFT, &route.tr.place, 17., c);
            route.draw_map(k, l.within(r, 34., 241., w - 68., 145.), 0.08, c);
            line(k, r, 409., LINE);
            pair(k, r, 436., "Schwierigkeit", route.rank, PAPER);
            pair(k, r, 482., "Streckenlänge", &km(route.tr.len), PAPER);
            pair(
                k,
                r,
                530.,
                if ko { "Rundenzahl" } else { "Renndistanz" },
                &if ko {
                    "Offen".into()
                } else {
                    route.distance(self.mode)
                },
                c,
            );
        }
    }
}
