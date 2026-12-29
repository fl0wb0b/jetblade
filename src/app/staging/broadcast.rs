use super::*;

pub(in crate::app) fn grid_camera(
    tr: &Track,
    start: f32,
    driver: bool,
    t: f32,
) -> (Vec3, Vec3, f32) {
    let s = start + if driver { 11. + t * 1.6 } else { 13. + t * 11. };
    let q = tr.at(s);
    (q.pos + q.u * if driver { 3.15 } else { 6.1 }, q.u, s)
}

impl App {
    pub(in crate::app) fn intro_view(&self, r: &Race, rect: [i32; 4]) -> Option<View> {
        let shot = self.stage.shot()?;
        let t = if self.save.reduced_motion {
            0.
        } else {
            self.stage.elapsed
        };
        match shot {
            Shot::Track => Some(course::fly(&r.track, self.track_id, t, rect)),
            Shot::Grid | Shot::Drivers => {
                let driver = shot == Shot::Drivers;
                // Die freie Mitte der gestaffelten Aufstellung. Bei nur einem
                // Fahrzeug kommt die Kamera nicht über die Nase hinaus.
                let start = r.ships[if driver { self.me(0) } else { 0 }].s;
                let (cam, up, s) = grid_camera(&r.track, start, driver, t);
                let focus = if driver {
                    let p = self.frame_poses[self.me(0)].pos;
                    if r.mode == Mode::Duel {
                        p.lerp(self.frame_poses[self.me(1)].pos, 0.5)
                    } else {
                        p + up * 0.5
                    }
                } else {
                    r.track.at(s - 48.).pos
                };
                Some(View {
                    cam,
                    focus,
                    fwd: (focus - cam).normalize(),
                    up,
                    fov: if r.mode == Mode::Duel && driver {
                        68.
                    } else {
                        52.
                    },
                    rect,
                    flow: Vec3::ZERO,
                    warn: 0.,
                    skip: None,
                })
            }
            Shot::Cockpit => None,
        }
    }

    pub(in crate::app) fn broadcast(&self, ink: &Ink, full: Rect) {
        let Some(r) = &self.race else { return };
        let Some(shot) = self.stage.shot() else {
            return;
        };
        let l = Layout::new(full, false, false);
        let k = &Ink { p: ink.p, k: l.z };
        let w = l.width();
        let col = self.accent();
        let at = |x, y| xy(l, x, y);
        k.fade_y(
            full.split_top_bottom_at_fraction(0.35).0,
            a(BASE, 0.95),
            a(BASE, 0.),
        );
        k.fade_y(
            full.split_top_bottom_at_fraction(0.54).1,
            a(BASE, 0.),
            a(BASE, 0.98),
        );
        let title = match shot {
            Shot::Track => "Streckenprofil",
            Shot::Grid => "Startaufstellung",
            Shot::Drivers => "Im Fokus",
            Shot::Cockpit => "Startbereit",
        };
        self.banner(
            k,
            l,
            title,
            if shot == Shot::Track {
                &r.track.place
            } else {
                &r.track.name
            },
        );
        match shot {
            Shot::Track => {
                k.fade_x(l.rect(0., 410., 850., 225.), a(BASE, 0.96), a(BASE, 0.));
                let spec = if r.mode == Mode::Knockout {
                    format!("Der Letzte gewinnt    /    {:.0} s", crate::sim::hunt::START_TIME)
                } else {
                    format!(
                        "{} Runden    /    {}",
                        r.laps,
                        course::distance(r.track.len * r.laps as f32)
                    )
                };
                k.skew(l.rect(28., 442., 308., 35.), col);
                text(k, at(182., 459.), MID, &spec, 20., BASE);
                name(k, at(29., 526.), LEFT, &r.track.name, 83., 820., PAPER);
                let detail = match (self.track_id, r.mode) {
                    (None, _) => format!("Zufallsstrecke    /    Seed {}", r.track.seed),
                    (_, Mode::Knockout) => format!(
                        "Bestleistung    /    {} abgeräumt",
                        self.save
                            .cups
                            .get(HUNT_KEY)
                            .map_or("—".into(), usize::to_string)
                    ),
                    (Some(id), _) => {
                        let b = course::records(&self.save, id, r.mode == Mode::Time);
                        format!(
                            "{}    {}       /       Beste Runde    {}",
                            if r.mode == Mode::Time {
                                "Zeitrekord"
                            } else {
                                "Rennrekord"
                            },
                            b[0],
                            b[1]
                        )
                    }
                };
                text(k, at(34., 593.), LEFT, &detail, 23., PAPER);
                let map = l.rect(w - 302., 418., 276., 198.);
                panel(k, map, col);
                let project = fit(&self.map, map.shrink(27. * l.z));
                let mut pts: Vec<_> = self.map.iter().copied().map(project).collect();
                if let Some(&first) = pts.first() {
                    pts.push(first);
                    k.p.line(pts, Stroke::new(4. * l.z, col));
                    k.p.circle_filled(first, 6. * l.z, PAPER);
                }
            }
            Shot::Grid => {
                let n = r.ships.len();
                let columns = n.min(15);
                let cell = ((w - 52.) / columns as f32).min(112.);
                for (i, s) in r.ships.iter().enumerate() {
                    let x = 26. + (i % columns) as f32 * cell;
                    let y = if n > 15 {
                        447. + (i / 15) as f32 * 99.
                    } else {
                        539.
                    };
                    let c = s
                        .human
                        .map_or(if i == 0 { col } else { STEEL }, |h| PLAYER[h]);
                    let rect = l.rect(x, y, cell - 4., 94.);
                    k.p.rect_filled(rect, 0., a(BASE, 0.94));
                    frame(k, rect, if s.human.is_some() { 3. } else { 1. }, c);
                    self.hangar.portrait(
                        k,
                        s.craft,
                        l.rect(x + (cell - 62.) / 2., y + 6., 58., 58.),
                    );
                    let v = s.human.map_or(format!("{:02}", i + 1), |h| {
                        format!("P{} · {}", h + 1, i + 1)
                    });
                    text(k, at(x + cell / 2. - 2., y + 78.), MID, &v, 17., c);
                }
            }
            Shot::Drivers => {
                let mut drivers = vec![self.me(0)];
                if self.mode == Mode::Duel {
                    drivers.push(self.me(1));
                } else if self.save.presentation.drivers == Length::Full && r.ships.len() > 1 {
                    let leader = self
                        .cup
                        .as_ref()
                        .filter(|c| c.race > 0)
                        .map(|c| ranking(&c.points)[0]);
                    let pick = r
                        .ships
                        .iter()
                        .position(|s| Some(s.craft) == leader && s.human.is_none())
                        .unwrap_or(0);
                    if !drivers.contains(&pick) {
                        drivers.push(pick);
                    }
                }
                for (j, i) in drivers.into_iter().enumerate() {
                    let s = &r.ships[i];
                    let c = &CRAFTS[s.craft];
                    let color = s.human.map_or(col, |h| PLAYER[h]);
                    let x = if j == 0 { 24. } else { w - 510. };
                    let y = 479.;
                    let card = l.rect(x, y, 486., 156.);
                    panel(k, card, color);
                    self.hangar
                        .portrait(k, s.craft, l.rect(x + 10., y + 8., 140., 140.));
                    let role = s.human.map_or_else(
                        || {
                            if self
                                .cup
                                .as_ref()
                                .is_some_and(|c| c.race > 0 && ranking(&c.points)[0] == s.craft)
                            {
                                "Cup-Führung".into()
                            } else {
                                "Poleposition".into()
                            }
                        },
                        |h| format!("Spieler {}", h + 1),
                    );
                    text(
                        k,
                        at(x + 165., y + 23.),
                        LEFT,
                        &format!("{role}    /    Startplatz {}", i + 1),
                        19.,
                        color,
                    );
                    name(k, at(x + 164., y + 60.), LEFT, c.pilot, 38., 305., PAPER);
                    text(k, at(x + 166., y + 97.), LEFT, c.name, 24., PAPER);
                    let detail = if r.mode == Mode::Time {
                        format!(
                            "Rekord   {}   ·   Setup {:.0} %",
                            course::records(
                                &self.save,
                                self.track_id.unwrap_or(TRACKS.len()),
                                true
                            )[0],
                            100. * s.tune
                        )
                    } else {
                        format!("Abstimmung    {:.0} %", s.tune * 100.)
                    };
                    fit_text(k, at(x + 166., y + 132.), LEFT, &detail, 18., 305., STEEL);
                }
            }
            Shot::Cockpit => {}
        }
        let (_, dur) = self.stage.shots[self.stage.index];
        if !self.save.reduced_motion {
            let fade = if shot == Shot::Cockpit {
                1. - self.stage.elapsed / (dur * 0.42)
            } else if self
                .stage
                .shots
                .get(self.stage.index + 1)
                .is_some_and(|s| s.0 == Shot::Cockpit)
            {
                1. - (dur - self.stage.elapsed) / 0.16
            } else {
                0.
            };
            if fade > 0. {
                k.p.rect_filled(full, 0., a(BASE, fade));
            }
            k.p.rect_filled(
                l.rect(
                    25.,
                    660.,
                    (w - 50.) * (self.stage.elapsed / dur).min(1.),
                    2.,
                ),
                0.,
                col,
            );
        }
        text(
            k,
            at(26., 686.),
            LEFT,
            &format!(
                "{:02}   /   {:02}",
                self.stage.index + 1,
                self.stage.shots.len()
            ),
            18.,
            col,
        );
        text(
            k,
            at(w - 26., 686.),
            RIGHT,
            "Tab / Y   Weiter      ·      Enter / A / Klick   Intro überspringen",
            19.,
            PAPER,
        );
    }

    pub(in crate::app) fn signal(
        &self,
        k: &Ink,
        graphics: &Ink,
        full: Rect,
        h: usize,
        r: &Race,
    ) -> bool {
        let s = &r.ships[self.me(h)];
        let z = k.k.min(full.height() / 480.).min(full.width() / 970.);
        let mid = full.center() - vec2(0., full.height() * 0.16);
        let still = self.save.reduced_motion || !self.save.hud.animations;
        if r.time < 0. || (r.time < 0.9 && !self.auto) {
            let go = r.time >= 0.;
            let n = (-r.time).ceil() as i32;
            let col = if go { MINT } else { PAPER };
            let caption = if go {
                "LOS!".into()
            } else if n > 3 {
                "BEREIT".into()
            } else {
                n.to_string()
            };
            let q = if still {
                0.
            } else if go {
                r.time / 0.9
            } else {
                n as f32 + r.time
            };
            let size = if n > 3 {
                47.
            } else if go {
                86.
            } else {
                115.
            };
            let letters = Ink { p: k.p, k: z };
            let fade = if go { 1. - q } else { 1. };
            let plate = if go || n > 3 { 288. } else { 136. };
            graphics.skew(
                Rect::from_center_size(mid, vec2(plate, 108.) * z),
                a(BASE, 0.78 * fade),
            );
            if self.save.presentation.hybrid {
                // Gleiche Ampel wie am Starttor: schließt von außen nach innen
                let center = mid - vec2(0., 104. * z);
                graphics.skew(
                    Rect::from_center_size(center, vec2(452., 78.) * z),
                    a(BASE, 0.94 * fade),
                );
                graphics.skew(
                    Rect::from_center_size(center + vec2(-6., 42.) * z, vec2(452., 5.) * z),
                    a(if go { MINT } else { RED }, 0.95 * fade),
                );
                for (j, on) in start_lamps_lit(r.time).into_iter().enumerate() {
                    let color = if go { MINT } else { RED };
                    let c = center + vec2((j as f32 - 2.) * 80. * z, 0.);
                    if on {
                        for (size, glow) in [(44., 0.10), (35., 0.18), (30., 0.30)] {
                            k.p.circle_filled(c, size * z, a(color, glow * fade));
                        }
                    }
                    k.p.circle_filled(c, 24. * z, a(if on { color } else { RAIL }, fade));
                    if on {
                        k.p.circle_filled(c - vec2(6., 7.) * z, 7. * z, a(PAPER, 0.6 * fade));
                    }
                    k.p.circle_stroke(
                        c,
                        24. * z,
                        Stroke::new(2. * z, a(if on { PAPER } else { LINE }, fade)),
                    );
                }
                let span = (plate / 2. + 8.) * z;
                for d in [-1., 1.] {
                    for j in 0..3 {
                        letters.skew(
                            Rect::from_center_size(
                                mid + vec2(d * (span + (j as f32 * 16. + q * 14.) * z), 0.),
                                vec2(17., 44.) * z,
                            ),
                            a(
                                if go { MINT } else { GOLD },
                                (0.95 - 0.26 * j as f32) * fade,
                            ),
                        );
                    }
                }
            }
            letters.slant(
                mid,
                MID,
                &caption,
                W::Black,
                size * (1. - q * 0.14),
                a(col, if go { 1. - q } else { 1. }),
            );
            return true;
        }
        // Beim Zuschauen im Netzwerkrennen macht die Tafel nach kurzer Zeit Platz
        let since = s.finish.map_or(s.gone_t, |t| r.time - t);
        let watching = self.online.on() && !self.stage.closed && since > 4.0;
        if !watching && (self.stage.closed || s.finish.is_some() || s.state == State::Out) {
            let local = !self.stage.closed;
            let (title, col) = outcome(r.mode, s, self.new_best);
            let u = Ink { p: k.p, k: z };
            let box_at = full.center() - vec2(0., full.height() * 0.21);
            let rect = Rect::from_center_size(box_at, vec2(586., 153.) * z);
            graphics.skew(rect, a(BASE, 0.89));
            name(&u, box_at - vec2(0., 32. * z), MID, title, 57., 500., col);
            let detail = match r.mode {
                Mode::Knockout => format!("Platz {}    /    {} abgeräumt{}", s.place, s.kos, if self.new_best { ", neuer Bestwert" } else { "" }),
                Mode::Time => clock(s.finish),
                _ if s.finish.is_some() => format!("Platz {}    /    {}", s.place, clock(s.finish)),
                _ => CRAFTS[s.craft].name.to_string(),
            };
            text(&u, box_at + vec2(0., 15. * z), MID, &detail, 25., PAPER);
            let tail = if local {
                if self.online.on() { "Du siehst jetzt den anderen zu" } else { "Zweiter Fahrer noch im Rennen" }
            } else if self.new_best && r.mode != Mode::Time {
                "Neue Bestleistung"
            } else if self.stage.lap_record {
                "Neuer Rundenrekord"
            } else {
                CRAFTS[s.craft].pilot
            };
            text(&u, box_at + vec2(0., 51. * z), MID, tail, 19., col);
            if !local {
                let at = full.center_bottom() - vec2(0., 30. * z);
                graphics.skew(
                    Rect::from_center_size(at, vec2(332., 37.) * z),
                    a(BASE, 0.84),
                );
                text(&u, at, MID, "Enter / A / Klick   Überspringen", 19., PAPER);
            }
            return true;
        }
        false
    }
}
