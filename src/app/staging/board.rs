use super::*;
const ROWS: usize = 10;
#[derive(Clone, Copy, PartialEq, Debug)]
enum Action {
    Again,
    Course,
    Menu,
    Retry,
    Next,
    Stand,
    Results,
    Awards,
    Lobby,
}
use Action::*;

fn actions(r: &Race, cup: Option<&Cup>, page: Page, seen: bool) -> Vec<(Action, &'static str)> {
    let mut list = vec![];
    if let Some(c) = cup {
        if !c.counted {
            if c.tries > 0 {
                list.push((Retry, "Neuer Versuch"));
            }
        } else if page == Page::Race {
            list.push((
                Stand,
                if c.last() {
                    "Cup-Endstand"
                } else {
                    "Cup-Stand"
                },
            ));
        } else {
            if !c.last() {
                list.push((Next, "Nächstes Rennen"));
            }
            if c.last() && !seen {
                list.push((Awards, "Siegerehrung"));
            }
            if c.last() && seen {
                list.push((Menu, "Cup abschließen"));
            }
            list.push((Results, "Rennwertung"));
            if c.last() && seen {
                list.push((Awards, "Siegerehrung"));
            }
            if c.last() {
                return list;
            }
        }
        if !c.last() || !c.counted {
            list.push((
                Menu,
                if !c.counted && c.tries == 0 {
                    "Zum Menü"
                } else {
                    "Cup abbrechen"
                },
            ));
        }
    } else {
        let ceremony = matches!(r.mode, Mode::Single | Mode::Duel)
            && r.order
                .first()
                .is_some_and(|&i| r.ships[i].finish.is_some());
        if ceremony && !seen {
            list.push((Awards, "Sieger zeigen"));
        }
        list.extend([
            (Again, "Nochmal"),
            (Course, "Andere Strecke"),
            (Menu, "Zum Menü"),
        ]);
        if ceremony && seen {
            list.push((Awards, "Sieger zeigen"));
        }
    }
    list
}
fn move_rows(offset: usize, step: i32, count: usize) -> usize {
    offset
        .saturating_add_signed(step as isize)
        .min(count.saturating_sub(ROWS))
}
impl App {
    fn perform(&mut self, action: Action) {
        self.sel = 0;
        self.audio.play(Sfx::Pick, 0.8, 0.);
        match action {
            Again => self.launch(self.track_id),
            Course => {
                self.go(Screen::Course);
            }
            Menu => self.to_menu(),
            Next | Retry => {
                if let Some(id) = self
                    .cup
                    .as_mut()
                    .and_then(|c| c.next_track(action == Retry))
                {
                    self.launch(Some(id));
                }
            }
            Results => self.stage.show(Page::Race),
            Stand => self.stage.show(Page::Championship),
            Awards => self.open_awards(),
            Lobby => self.to_lobby(),
        }
    }
    pub(in crate::app) fn results(
        &mut self,
        ctx: &egui::Context,
        ink: &Ink,
        full: Rect,
        n: Nav,
        dt: f32,
    ) {
        let Some(r) = &self.race else { return };
        let l = Layout::new(full, false, false);
        let k = &Ink { p: ink.p, k: l.z };
        let (focus, click, pointer, scroll) = ctx.input(|i| {
            (
                i.focused,
                i.pointer.primary_pressed(),
                i.pointer.hover_pos(),
                i.events
                    .iter()
                    .find_map(|e| {
                        if let egui::Event::MouseWheel { delta, .. } = e {
                            Some(delta.y)
                        } else {
                            None
                        }
                    })
                    .unwrap_or(0.),
            )
        });
        let input = focus && !std::mem::take(&mut self.stage.fresh);
        if self.stage.awards() {
            self.award_overlay(k, l, full);
            if focus {
                self.stage.elapsed += dt;
            }
            let duration = match self.save.presentation.awards {
                Length::Minimal => f32::INFINITY,
                Length::Short => {
                    if self.cup.is_some() {
                        2.6
                    } else {
                        1.6
                    }
                }
                Length::Full => {
                    if self.cup.is_some() {
                        6.5
                    } else {
                        3.4
                    }
                }
            };
            if self.stage.elapsed >= duration || input && (click || n.ok || n.back) {
                self.stage.seen = true;
                self.stage.show(if self.cup.is_some() {
                    Page::Championship
                } else {
                    Page::Race
                });
                self.sel = 0;
            }
            return;
        }
        let mut items = actions(r, self.cup.as_ref(), self.stage.page, self.stage.seen);
        if self.online.on() {
            items.retain(|i| i.0 == Awards);
            items.insert(0, (Lobby, "Zur Lobby"));
        }
        let mut action = None;
        let mut change = 0;
        if input {
            if n.back && self.stage.page == Page::Championship {
                action = Some(Results);
            } else {
                if n.dx != 0 || n.tab {
                    self.sel = (self.sel as i32 + if n.tab { 1 } else { n.dx.signum() })
                        .rem_euclid(items.len() as i32) as usize;
                    self.audio.play(Sfx::Click, 0.65, 0.);
                }
                change = n.dy.signum()
                    + if scroll.abs() > 0. {
                        -scroll.signum() as i32 * 3
                    } else {
                        0
                    };
                if n.ok {
                    action = Some(items[self.sel].0);
                }
            }
        }
        self.board(k, full, false);
        let w = l.width();
        let col = self.accent();
        if r.order.len() > ROWS {
            for (j, caption) in ["Vorherige", "Weitere"].iter().enumerate() {
                let rect = l.rect(w - 275. + j as f32 * 129., 602., 121., 35.);
                let hot = pointer.is_some_and(|p| skew_contains(rect, p));
                button(k, rect, caption, col, false, hot);
                if hot && input && click {
                    change = if j == 0 { -(ROWS as i32) } else { ROWS as i32 };
                }
            }
            text(
                k,
                xy(l, w - 291., 620.),
                RIGHT,
                &format!(
                    "{} – {}  /  {}",
                    self.stage.offset + 1,
                    self.stage.offset + ROWS,
                    r.order.len()
                ),
                18.,
                PAPER,
            );
            text(
                k,
                xy(l, 406., 620.),
                LEFT,
                "Tabelle    ↑ ↓   /   Mausrad",
                17.,
                STEEL,
            );
        }
        let width = ((w - 55.) / items.len() as f32).min(228.);
        for (i, (act, caption)) in items.iter().enumerate() {
            let rect = l.rect(24. + i as f32 * width, 656., width - 9., 46.);
            let hot = pointer.is_some_and(|p| skew_contains(rect, p));
            let caption = if *act == Retry {
                format!("Neuer Versuch ({})", self.cup.as_ref().unwrap().tries)
            } else {
                caption.to_string()
            };
            button(k, rect, &caption, col, self.sel == i, hot);
            if hot && input && click {
                action = Some(*act);
            }
        }
        text(
            k,
            xy(l, w - 26., 679.),
            RIGHT,
            "← →   Auswahl     Enter / A",
            17.,
            STEEL,
        );
        let new_offset = move_rows(self.stage.offset, change, r.order.len());
        if new_offset != self.stage.offset {
            self.stage.offset = new_offset;
            self.audio.play(Sfx::Click, 0.6, 0.);
        }
        if let Some(act) = action {
            self.perform(act);
        }
    }

    pub(in crate::app) fn board(&self, ink: &Ink, full: Rect, live: bool) {
        let Some(r) = &self.race else { return };
        let l = Layout::new(full, false, false);
        let k = &Ink { p: ink.p, k: l.z };
        let w = l.width();
        let col = self.accent();
        let cup = self
            .cup
            .as_ref()
            .filter(|_| self.stage.page == Page::Championship);
        self.hangar.background(k.p, full);
        let headline = if live {
            "Vorläufige Wertung"
        } else if let Some(c) = cup {
            if c.last() {
                "Cup-Endstand"
            } else {
                "Meisterschaft"
            }
        } else {
            "Rennergebnis"
        };
        self.banner(k, l, headline, &r.track.name);
        if let Some(c) = cup {
            self.championship(k, l, c);
        } else {
            for h in 0..if r.mode == Mode::Duel { 2 } else { 1 } {
                self.analysis(k, l, r, h, live);
            }
        }
        let order = cup.map(|c| ranking(&c.points));
        let start = 397.;
        let space = w - 421.;
        let row_id = |j: usize| order.map_or_else(|| r.ships[r.order[j]].craft, |o| o[j]);
        let human = |j: usize| {
            if cup.is_some() {
                (row_id(j) == r.ships[self.me(0)].craft).then_some(0)
            } else {
                r.ships[r.order[j]].human
            }
        };
        let count = r.order.len().min(3);
        let stride = (space + 8.) / count as f32;
        for j in 0..count {
            let id = row_id(j);
            let car = &CRAFTS[id];
            let x = start + stride * j as f32;
            let c = human(j).map_or(
                [
                    GOLD,
                    Color32::from_rgb(187, 213, 225),
                    Color32::from_rgb(243, 156, 98),
                ][j],
                |h| PLAYER[h],
            );
            panel(k, l.rect(x, 102., stride - 8., 88.), c);
            self.hangar.portrait(k, id, l.rect(x + 9., 110., 72., 72.));
            let caption = if let Some(c) = cup {
                format!("{}.   /   {} Pkt.", j + 1, c.points[id])
            } else if r.mode == Mode::Time {
                clock(r.ships[0].finish)
            } else if r.mode == Mode::Knockout {
                format!("Rang {}   ·   {} KO", j + 1, r.ships[r.order[j]].kos)
            } else {
                format!(
                    "Platz {}{}",
                    j + 1,
                    human(j).map_or(String::new(), |h| format!("    /    P{}", h + 1))
                )
            };
            text(k, xy(l, x + 92., 121.), LEFT, &caption, 17., c);
            name(
                k,
                xy(l, x + 92., 146.),
                LEFT,
                self.online.name(r.ships[r.order[j]].seat).unwrap_or(car.pilot),
                22.,
                stride - 111.,
                PAPER,
            );
            fit_text(
                k,
                xy(l, x + 92., 172.),
                LEFT,
                car.name,
                17.,
                stride - 111.,
                STEEL,
            );
        }
        let cols = |x: f32, y: f32| xy(l, w - 24. - x, y);
        let finish = r.ships[r.order[0]].finish;
        k.p.rect_filled(l.rect(start, 204., space, 31.), 0., RAIL);
        text(
            k,
            xy(l, start + 9., 219.),
            LEFT,
            "#        Pilot  /  Gleiter",
            16.,
            PAPER,
        );
        let headers = if cup.is_some() {
            [(237., "Gesamt"), (146., "Rang ±"), (50., "Abstand")]
        } else {
            [
                (248., "Differenz"),
                (143., "Bestzeit"),
                (
                    64.,
                    if r.mode == Mode::Knockout {
                        "KO"
                    } else {
                        "Pkt."
                    },
                ),
            ]
        };
        for (x, t) in headers {
            text(k, cols(x, 219.), RIGHT, t, 16., PAPER);
        }
        if let Some(c) = cup {
            let step = 207. / course::order(c.id).len() as f32;
            for j in 0..course::order(c.id).len() {
                text(
                    k,
                    cols(
                        300. + step * (course::order(c.id).len() - j - 1) as f32,
                        219.,
                    ),
                    RIGHT,
                    &format!("R{}", j + 1),
                    16.,
                    STEEL,
                );
            }
        } else {
            text(k, cols(354., 219.), RIGHT, "Rennzeit", 16., PAPER);
            text(k, cols(8., 219.), RIGHT, "Status", 16., PAPER);
        }
        for j in self.stage.offset..(self.stage.offset + ROWS).min(r.order.len()) {
            let id = row_id(j);
            let s = &r.ships[r.order[j]];
            let y = 255. + (j - self.stage.offset) as f32 * 35.4;
            // Mitspieler aus dem Netz mit ihrem eigenen Namen
            let guest = self.online.name(s.seat);
            let c = human(j).map_or(if guest.is_some() { PLAYER[1] } else { PAPER }, |h| PLAYER[h]);
            let rect = l.rect(start, y - 17., space, 34.);
            k.p.rect_filled(
                rect,
                0.,
                if human(j).is_some() {
                    a(c, 0.21)
                } else if j % 2 == 0 {
                    PANEL
                } else {
                    a(PANEL, 0.55)
                },
            );
            if human(j).is_some() {
                frame(k, rect, 1., c);
            }
            let pos = |x| xy(l, start + x, y);
            text(k, pos(32.), RIGHT, &(j + 1).to_string(), 18., c);
            self.hangar
                .portrait(k, id, l.rect(start + 42., y - 15., 30., 30.));
            let car = &CRAFTS[id];
            let who = human(j).filter(|_| guest.is_none()).map_or(String::new(), |h| format!("P{}  ", h + 1));
            let mw = space - 80. - if cup.is_some() { 490. } else { 455. };
            fit_text(
                k,
                pos(81.),
                LEFT,
                &format!("{who}{}", guest.unwrap_or(car.pilot)),
                16.,
                mw * 0.52,
                c,
            );
            fit_text(
                k,
                pos(81. + mw * 0.54),
                LEFT,
                car.name,
                15.,
                mw * 0.44,
                STEEL,
            );
            if let Some(cup) = cup {
                let step = 207. / course::order(cup.id).len() as f32;
                for (i, round) in cup.history.iter().enumerate() {
                    text(
                        k,
                        cols(
                            300. + step * (course::order(cup.id).len() - i - 1) as f32,
                            y,
                        ),
                        RIGHT,
                        &round[id].to_string(),
                        18.,
                        STEEL,
                    );
                }
                text(k, cols(237., y), RIGHT, &cup.points[id].to_string(), 21., c);
                let d = cup.delta(id);
                text(
                    k,
                    cols(146., y),
                    RIGHT,
                    &d.map_or("—".into(), signed),
                    18.,
                    match d.unwrap_or(0).signum() {
                        1 => MINT,
                        -1 => RED,
                        _ => STEEL,
                    },
                );
                text(
                    k,
                    cols(50., y),
                    RIGHT,
                    &(cup.points[row_id(0)] - cup.points[id]).to_string(),
                    18.,
                    c,
                );
            } else {
                let points = if r.mode == Mode::Knockout {
                    s.kos.to_string()
                } else {
                    self.cup
                        .as_ref()
                        .filter(|c| c.counted)
                        .and_then(|c| c.history.last())
                        .map_or("—".into(), |round| round[id].to_string())
                };
                let gap = s
                    .finish
                    .zip(finish)
                    .filter(|_| j != 0)
                    .map(|(t, f)| format!("+{:.3}", t - f));
                let (status, color) = if s.finish.is_some() {
                    ("Ziel", MINT)
                } else if s.active() {
                    (if r.mode == Mode::Knockout { "Dabei" } else { "Bahn" }, if r.mode == Mode::Knockout { MINT } else { STEEL })
                } else {
                    ("Aus", RED)
                };
                for (x, t) in [
                    (354., clock(s.finish)),
                    (248., gap.unwrap_or("—".into())),
                    (143., clock(best(s))),
                    (64., points),
                ] {
                    text(k, cols(x, y), RIGHT, &t, 17., c);
                }
                text(k, cols(8., y), RIGHT, status, 15., color);
            }
        }
        if r.mode == Mode::Time {
            for (j, &t) in r.ships[0].laps.iter().take(6).enumerate() {
                let y = 328. + j as f32 * 61.;
                let c = if Some(t) == best(&r.ships[0]) {
                    MINT
                } else {
                    PAPER
                };
                panel(k, l.rect(start, y - 26., space, 53.), c);
                text(
                    k,
                    xy(l, start + 22., y),
                    LEFT,
                    &format!("Runde {}", j + 1),
                    22.,
                    c,
                );
                text(k, cols(24., y), RIGHT, &time(t), 26., c);
            }
        }
        if live {
            text(
                k,
                xy(l, w - 27., 675.),
                RIGHT,
                "Rennauslauf   /   Wertung läuft …",
                23.,
                col,
            );
        }
    }

    fn analysis(&self, k: &Ink, l: Layout, r: &Race, h: usize, live: bool) {
        let s = &r.ships[self.me(h)];
        let car = &CRAFTS[s.craft];
        let split = r.mode == Mode::Duel;
        let top = 102. + h as f32 * 274.;
        let c = PLAYER[h];
        panel(
            k,
            l.rect(24., top, 357., if split { 260. } else { 535. }),
            c,
        );
        let at = |x, y| xy(l, x, top + y);
        self.hangar
            .portrait(k, s.craft, l.rect(39., top + 14., 77., 77.));
        text(
            k,
            at(130., 24.),
            LEFT,
            &format!("P{}   /   Rennanalyse", h + 1),
            17.,
            c,
        );
        name(k, at(130., 52.), LEFT, self.online.name(s.seat).unwrap_or(car.pilot), 27., 235., PAPER);
        text(k, at(130., 79.), LEFT, car.name, 18., STEEL);
        let t = self.stage.telemetry.0[h];
        let status = if !s.active() && s.finish.is_none() {
            format!("{}  ·  Aus", s.place)
        } else if r.mode == Mode::Time {
            "Zeitrennen".into()
        } else {
            format!(
                "{}   ({})",
                s.place,
                signed(t.start as i32 - s.place as i32)
            )
        };
        let mut rows = vec![
            ("Startplatz", t.start.to_string()),
            (if live { "Rang" } else { "Ergebnis" }, status),
            ("Rennzeit", clock(s.finish)),
            ("Beste Runde", clock(best(s))),
            (
                "Höchsttempo",
                t.peak.map_or("—".into(), |p| format!("{p:.0} km/h")),
            ),
        ];
        if let Some(cup) = &self.cup {
            rows.push((
                "Cup-Punkte",
                cup.history
                    .last()
                    .filter(|_| cup.counted)
                    .map_or("—".into(), |p| format!("+{}", p[s.craft])),
            ));
        }
        if r.mode == Mode::Knockout {
            rows.push(("Abgeräumt", s.kos.to_string()));
        }
        if r.mode != Mode::Time && !split {
            for (i, &t) in s.laps.iter().take(3).enumerate() {
                rows.push((["Runde 1", "Runde 2", "Runde 3"][i], time(t)));
            }
        }
        for (i, (key, val)) in rows.iter().enumerate() {
            let y = if split {
                116. + i as f32 * 30.
            } else {
                130. + i as f32 * 39.
            };
            text(k, at(43., y), LEFT, key, 18., STEEL);
            text(
                k,
                at(361., y),
                RIGHT,
                val,
                if split { 19. } else { 21. },
                PAPER,
            );
        }
        if !split {
            let (title, col) = outcome(r.mode, s, self.new_best);
            let sub = match (self.new_best, self.stage.lap_record) {
                (true, true) => "Neue Bestzeit und Rundenrekord",
                (true, _) => "Neue Bestleistung",
                (_, true) => "Neuer Rundenrekord",
                _ => title,
            };
            k.skew(l.rect(40., top + 478., 322., 39.), a(col, 0.15));
            fit_text(k, at(201., 497.), MID, sub, 20., 297., col);
        }
    }
    fn championship(&self, k: &Ink, l: Layout, c: &Cup) {
        let col = self.accent();
        panel(k, l.rect(24., 102., 357., 535.), col);
        let at = |x, y| xy(l, x, y);
        let tracks = course::order(c.id);
        for (i, &id) in tracks.iter().enumerate() {
            let y = 129. + i as f32 * 32.;
            let color = if i <= c.race {
                PAPER
            } else if i == c.race + 1 {
                col
            } else {
                STEEL
            };
            text(
                k,
                at(41., y),
                LEFT,
                &format!("{:02}   {}", i + 1, TRACKS[id].name),
                19.,
                color,
            );
            text(
                k,
                at(364., y),
                RIGHT,
                if i <= c.race {
                    "Gewertet"
                } else if i == c.race + 1 {
                    "Als Nächstes"
                } else {
                    "Offen"
                },
                16.,
                color,
            );
        }
        let id = self.race.as_ref().unwrap().ships[self.me(0)].craft;
        let result = format!(
            "P1    /    Rang {}    {}     ·     {} Pkt.  (+{})",
            c.position(id),
            c.delta(id)
                .map_or(String::new(), |v| format!("({})", signed(v))),
            c.points[id],
            c.history.last().map_or(0, |p| p[id])
        );
        k.skew(l.rect(36., 253., 332., 43.), a(ICE, 0.14));
        fit_text(k, at(202., 274.), MID, &result, 19., 307., ICE);
        if let Some(&next) = tracks.get(c.race + 1) {
            text(k, at(40., 322.), LEFT, "NÄCHSTES RENNEN", 16., col);
            name(k, at(39., 354.), LEFT, TRACKS[next].name, 32., 322., PAPER);
            let img = l.rect(40., 382., 324., 154.);
            let map = l.rect(229., 445., 135., 91.);
            let (character, distance) = self.course.preview_card(k, next, img, map, col);
            text(
                k,
                at(41., 563.),
                LEFT,
                &format!("{LAPS} Runden    /    {distance}"),
                21.,
                PAPER,
            );
            fit_text(k, at(41., 601.), LEFT, character, 18., 321., col);
        } else {
            let champion = ranking(&c.points)[0];
            self.hangar
                .portrait(k, champion, l.rect(110., 319., 184., 184.));
            text(k, at(202., 531.), MID, "CUP-SIEG", 19., col);
            name(
                k,
                at(202., 565.),
                MID,
                CRAFTS[champion].pilot,
                32.,
                322.,
                PAPER,
            );
            text(
                k,
                at(202., 603.),
                MID,
                &format!("{} Punkte", c.points[champion]),
                20.,
                col,
            );
        }
    }
}

#[test]
fn mode_actions_and_all_rows() {
    use super::tests::{cup, field};
    assert_eq!(move_rows(0, -1, 30), 0);
    assert_eq!(move_rows(10, 10, 30), 20);
    assert_eq!(move_rows(20, 1, 30), 20);
    assert_eq!(move_rows(0, 20, 1), 0);
    for mode in [Mode::Knockout, Mode::Time] {
        assert!(
            !actions(&field(mode), None, Page::Race, false)
                .iter()
                .any(|a| a.0 == Awards)
        );
    }
    let mut c = cup();
    let r = field(Mode::Cup);
    assert_eq!(actions(&r, Some(&c), Page::Race, false)[0].0, Retry);
    c.tries = 0;
    assert_eq!(actions(&r, Some(&c), Page::Race, false)[0].0, Menu);
    c.counted = true;
    assert_eq!(actions(&r, Some(&c), Page::Race, false)[0].0, Stand);
    assert_eq!(actions(&r, Some(&c), Page::Championship, false)[0].0, Next);
    c.race = 3;
    assert_eq!(
        actions(&r, Some(&c), Page::Championship, false)[0].0,
        Awards
    );
    assert_eq!(actions(&r, Some(&c), Page::Championship, true)[0].0, Menu);
}
