//! Rennanzeigen. Keine Änderungen an Gleitern, Eingaben oder Zeitmessung.
pub(super) mod map;
mod telemetry;

use super::{App, Note, ghost_sample};
use crate::craft::CRAFTS;
use crate::save::HudStyle;
use crate::sim::{BOOST_COST, Mode, Race, Ship};
use crate::ui::*;
use eframe::egui::{self, Align2, Color32, Pos2, Rect, Stroke, pos2, vec2};
use telemetry::{Alert, Boost, Player, Reference, boost, speed_fraction};

#[derive(Default)]
pub(super) struct Dashboard {
    players: [Player; 2],
    maps: [map::Map; 2],
    reference: Reference,
    trial_best: Option<(f32, bool)>,
}

impl Dashboard {
    pub fn new(ghost: Option<&[[f32; 4]]>, record: Option<&crate::save::Record>) -> Self {
        Self {
            trial_best: record
                .and_then(|e| e.time_trial_best().map(|t| (t, e.time_trial.is_none()))),
            reference: ghost.map(Reference::from_samples).unwrap_or_default(),
            ..Default::default()
        }
    }
}

const DRIFT_HINT: &str = "Driftschub bereit";

// Der allgemeine Meldungstimer kann die Driftfreigabe überdauern.
fn expire_drift_hint(note: &mut Option<Note>, s: &Ship) {
    if (!s.active() || s.finish.is_some() || s.drift <= telemetry::DRIFT_READY)
        && note.as_ref().is_some_and(|n| n.text == DRIFT_HINT)
    {
        *note = None;
    }
}

fn accept(old: Option<&Note>, priority: u8) -> bool {
    old.is_none_or(|n| priority > n.priority || (n.t > 1.5 && priority >= n.priority))
}

impl App {
    pub(super) fn notify(&mut self, h: usize, text: &str, sub: String, col: Color32, priority: u8) {
        if self.save.hud.messages
            && let Some(slot) = self.notes.get_mut(h)
            && (self.save.hud.style == HudStyle::Classic || accept(slot.as_ref(), priority))
        {
            *slot = Some(Note {
                text: text.into(),
                sub,
                col,
                t: 0.0,
                priority,
            });
        }
    }

    // Beim Verlassen von Klassisch die Anzeigen aus dem pausierten Zustand
    // initialisieren, ohne ältere Meldungen nachträglich auszulösen.
    pub(super) fn sync_hud(&mut self) {
        let Some(r) = &self.race else { return };
        for h in 0..self.cams.len().min(2) {
            let mut player = Player::default();
            player.update(&r.ships[self.me(h)], r.mode, r.time);
            self.dashboard.players[h] = player;
        }
    }

    pub(super) fn update_hud(&mut self) {
        for h in 0..self.cams.len().min(2) {
            let Some(r) = &self.race else { return };
            let s = &r.ships[self.me(h)];
            expire_drift_hint(&mut self.notes[h], s);
            if self.save.hud.style == HudStyle::Classic {
                continue;
            }
            let Some(alert) = self.dashboard.players[h].update(s, r.mode, r.time) else {
                continue;
            };
            if !self.save.hud.messages {
                continue;
            }
            match alert {
                Alert::Critical => self.notify(h, "Energie kritisch", String::new(), RED, 4),
                Alert::Drift => self.notify(h, DRIFT_HINT, "Luftbremse loslassen".into(), GOLD, 2),
                Alert::Places(n) => self.notify(
                    h,
                    &format!("{n:+} Plätze"),
                    String::new(),
                    if n > 0 { MINT } else { GOLD },
                    1,
                ),
            }
        }
    }

    pub(super) fn hud(&mut self, k: &Ink, full: Rect, h: usize) {
        let Some(r) = &self.race else { return };
        let cfg = self.save.hud;
        let split = self.cams.len() == 2;
        // Im Optionsmenü bleibt rechts Platz für die Vorschau. Die linke
        // Hälfte und Meldungen würden Titel, Regler und Fußzeile überlagern.
        let preview = self.screen == super::Screen::Options;
        let clip = if preview {
            Rect::from_min_max(pos2(full.center().x, full.top()), full.max)
        } else {
            full
        };
        let p = k.p.with_clip_rect(clip);
        let mut letters = p.clone();
        letters.multiply_opacity(cfg.text_opacity as f32 / 100.0);
        let background = cfg.background_opacity as f32 / 100.0;
        let dims = Layout::new(full, split, cfg.size);
        let k = Ink {
            p: &p,
            k: if cfg.style == HudStyle::Classic {
                (k.k * cfg.size as f32 / 100.0)
                    .min(full.height() / 480.0)
                    .min(full.width() / 970.0)
            } else {
                dims.z
            },
        };
        let text = Ink {
            p: &letters,
            k: k.k,
        };
        if cfg.style == HudStyle::Classic {
            self.classic_hud(&text, &k, full, h, background);
        } else {
            let i = self.me(h);
            let s = &r.ships[i];
            let minimal = cfg.style == HudStyle::Minimal;
            let panel = Panel {
                k: &k,
                labels: Labels {
                    ink: &k,
                    opacity: letters.opacity(),
                },
                background,
                dim: dims,
                minimal,
                animated: cfg.animations,
                drift_kick: self.motion[i].drift_kick(),
            };
            let state = &self.dashboard.players[h];
            panel.timing(r, s);
            panel.speed(r, s, state);
            if preview {
                return;
            }
            let ghost = self
                .ghost
                .as_ref()
                .map(|(_, frames)| frames.as_slice())
                .unwrap_or_default();
            let delta = if r.mode == Mode::Time && s.active() && s.finish.is_none() {
                self.dashboard
                    .reference
                    .delta(ghost, s.progress(r.track.len), r.time)
            } else {
                None
            };
            panel.standing(r, s, state, h, delta);
            if r.mode == Mode::Time
                && !minimal
                && let Some((best, approx)) = self.dashboard.trial_best
            {
                panel.plate(dims.rect(20., 120., 247., 30.), 7., a(NIGHT, 0.82));
                panel.text(
                    35.,
                    135.,
                    Align2::LEFT_CENTER,
                    if approx { "REKORD  ~" } else { "REKORD" },
                    18.,
                    STEEL,
                );
                panel.text(247., 135., Align2::RIGHT_CENTER, &time(best), 21., PAPER);
            }
            panel.power(r, s, state);
            if !minimal {
                panel.rear(r, s);
            }
            if cfg.minimap {
                let rect = panel.map_box();
                let ghost = ghost_sample(ghost, r.time).map(|p| p[0]);
                self.dashboard.maps[h].draw(panel.labels, rect, r, h, ghost);
            }
        }
        if !preview {
            self.countdown(&text, &k, full, h);
        }
    }
}

#[derive(Clone, Copy)]
struct Layout {
    full: Rect,
    z: f32,
    split: bool,
}

impl Layout {
    fn new(full: Rect, split: bool, size: u8) -> Self {
        let (w, h) = if split { (1440., 450.) } else { (1280., 720.) };
        let z = (full.width() / w).min(full.height() / h) * size as f32 / 100.;
        Self { full, z, split }
    }

    // Negative Koordinaten verankern am rechten bzw. unteren Rand.
    fn at(self, x: f32, y: f32) -> Pos2 {
        pos2(
            if x < 0. {
                self.full.right()
            } else {
                self.full.left()
            } + x * self.z,
            if y < 0. {
                self.full.bottom()
            } else {
                self.full.top()
            } + y * self.z,
        )
    }
    fn rect(self, x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect::from_min_size(self.at(x, y), vec2(w, h) * self.z)
    }
}

const NIGHT: Color32 = Color32::from_rgb(8, 21, 30);
const STEEL: Color32 = Color32::from_rgb(210, 224, 230);

struct Panel<'a> {
    k: &'a Ink<'a>,
    labels: Labels<'a>,
    background: f32,
    dim: Layout,
    minimal: bool,
    animated: bool,
    drift_kick: bool,
}

fn lap_time(s: &Ship, now: f32) -> Option<f32> {
    (s.lap_start >= 0.0 && s.active() && s.finish.is_none()).then(|| (now - s.lap_start).max(0.0))
}

// Ein Layout, auch für den Saum. Die Deckkraft pro TextShape vermeidet
// Kopien der Glyphen beim Verschieben des Schriftreglers.
#[derive(Clone, Copy)]
struct Labels<'a> {
    ink: &'a Ink<'a>,
    opacity: f32,
}

impl Labels<'_> {
    fn draw(self, at: Pos2, align: Align2, text: &str, weight: W, size: f32, color: Color32) {
        let k = self.ink;
        let mut job = egui::text::LayoutJob::default();
        job.append(
            text,
            0.,
            egui::TextFormat {
                font_id: font(weight, size * k.k),
                italics: weight == W::Black,
                color,
                ..Default::default()
            },
        );
        let g = k.p.layout_job(job);
        let pos = align.anchor_size(at, g.size()).min;
        let offset = egui::Vec2::splat((size * k.k * 0.027).max(1.0));
        let shadow = a(NIGHT, 0.86);
        let glyphs = |p, c| {
            egui::Shape::Text(
                egui::epaint::TextShape::new(p, g.clone(), c)
                    .with_override_text_color(c)
                    .with_opacity_factor(self.opacity),
            )
        };
        k.p.extend([
            glyphs(pos - offset, shadow),
            glyphs(pos + offset, shadow),
            glyphs(pos, color),
        ]);
    }
}

impl Panel<'_> {
    fn text(&self, x: f32, y: f32, align: Align2, text: &str, size: f32, color: Color32) {
        self.labels
            .draw(self.dim.at(x, y), align, text, W::Bold, size, color);
    }

    // Abgeschrägte Außenkanten, flache Innenseite für die Daten.
    fn plate(&self, rect: Rect, cut: f32, color: Color32) {
        if self.background > 0.0 {
            let edge = Stroke::new(self.dim.z, a(STEEL, 0.22 * self.background));
            self.shape(rect, cut, a(color, self.background), edge);
        }
    }

    fn gauge(&self, rect: Rect, cut: f32, color: Color32) {
        self.shape(rect, cut, color, Stroke::NONE);
    }

    /// Dreieck nach oben oder unten, für Platzwechsel und Nachbarn im Feld.
    fn arrow(&self, at: Pos2, size: f32, up: bool, color: Color32) {
        let (x, y) = (size * self.dim.z, size * self.dim.z * if up { -1. } else { 1. });
        self.k.p.add(egui::Shape::convex_polygon(
            vec![at + vec2(-x, -y * 0.6), at + vec2(x, -y * 0.6), at + vec2(0., y * 0.8)],
            color,
            Stroke::NONE,
        ));
    }

    fn shape(&self, rect: Rect, cut: f32, color: Color32, edge: Stroke) {
        let d = vec2((cut * self.dim.z).min(rect.width() * 0.45), 0.);
        self.k.p.add(egui::Shape::convex_polygon(
            vec![
                rect.left_top() + d,
                rect.right_top(),
                rect.right_bottom() - d,
                rect.left_bottom(),
            ],
            color,
            edge,
        ));
    }

    fn standing(&self, r: &Race, s: &Ship, state: &Player, h: usize, delta: Option<f32>) {
        let d = self.dim;
        let k = self.k;
        let tint = if h == 0 { RED } else { MINT };
        let compact = d.split || self.minimal;
        let height = if compact { 74. } else { 90. };
        let cy = 20. + height * 0.5;
        let ko = r.mode == Mode::Knockout;
        let place_flash = if self.animated && !ko {
            (1. - (r.time - state.place_at) / 0.42).clamp(0., 1.)
        } else {
            0.
        };
        let is_time = r.mode == Mode::Time;
        let w = if ko {
            256.
        } else if is_time {
            298.
        } else {
            276.
        };
        self.plate(d.rect(20., 20., w, height), 17., a(NIGHT, 0.89));
        self.plate(d.rect(20., 20., 23., height), 17., tint);
        if is_time {
            self.text(58., cy - 18., Align2::LEFT_CENTER, "GEIST", 18., STEEL);
            let (label, color) = match delta {
                Some(t) => (
                    format!("{:+.2} s", if t.abs() < 0.005 { 0.0 } else { t }).replace('.', ","),
                    if t.abs() < 0.005 {
                        PAPER
                    } else if t < 0. {
                        MINT
                    } else {
                        GOLD
                    },
                ),
                None => ("–".into(), PAPER),
            };
            self.labels.draw(
                d.at(54., cy + 9.),
                Align2::LEFT_CENTER,
                &label,
                W::Black,
                34.,
                color,
            );
        } else {
            let value = if ko { s.kos as usize } else { s.place };
            let color = if ko {
                GOLD
            } else if place_flash > 0.0 && state.place_dir != 0 {
                if state.place_dir > 0 { MINT } else { GOLD }
            } else {
                PAPER
            };
            let size = if compact { 58. } else { 75. };
            self.labels.draw(
                d.at(47., cy + place_flash * 3.),
                Align2::LEFT_CENTER,
                &format!("{value:02}"),
                W::Black,
                size,
                color,
            );
            let x = if compact { 119. } else { 136. };
            let label = if ko {
                "K.O."
            } else if d.split {
                if h == 0 { "P1" } else { "P2" }
            } else {
                "POS"
            };
            self.text(x, cy - 13., Align2::LEFT_CENTER, label, 20., tint);
            if place_flash > 0. && state.place_dir != 0 {
                let up = state.place_dir > 0;
                self.arrow(d.at(x + 46., cy - 13.), 7. + 5. * place_flash, up, color);
            }
            let total = if ko { format!("NOCH {}", r.alive()) } else { format!("/ {}", r.ships.len()) };
            self.text(x, cy + 12., Align2::LEFT_CENTER, &total, 24., STEEL);
        }
        if !ko {
            let x = w - 51.;
            let lap = s.lap.clamp(1, r.laps);
            k.p.line_segment(
                [d.at(x - 31., cy - 23.), d.at(x - 39., cy + 23.)],
                Stroke::new(1.5 * d.z, a(STEEL, 0.45)),
            );
            self.text(x - 18., cy - 15., Align2::LEFT_CENTER, "RUNDE", 18., STEEL);
            self.text(
                x - 20.,
                cy + 11.,
                Align2::LEFT_CENTER,
                &format!("{lap} / {}", r.laps),
                29.,
                PAPER,
            );
            if !compact {
                let progress = if s.finish.is_some() {
                    1.0
                } else if s.lap < 1 {
                    0.
                } else {
                    (s.s / r.track.len).clamp(0., 1.)
                };
                let bar = d.rect(21., 111., w - 18., 4.);
                k.p.rect_filled(bar, 0., a(INK, 0.8));
                k.p.rect_filled(
                    Rect::from_min_size(bar.min, vec2(bar.width() * progress, bar.height())),
                    0.,
                    tint,
                );
            }
        }
        if ko && !compact && r.time > 0. {
            self.leaders(r, s);
        }
        if !compact && !ko && !is_time && s.place > 1 && s.active() && s.finish.is_none() {
            self.neighbour(r, s, &r.ships[r.order[s.place - 2]], true);
        }
        if !compact && !ko && !is_time && s.place < r.order.len() && s.active() && s.finish.is_none() {
            self.neighbour(r, s, &r.ships[r.order[s.place]], false);
        }
    }

    /// Rangliste im Abräumer: die drei Besten und der eigene Platz.
    fn leaders(&self, r: &Race, me: &Ship) {
        let d = self.dim;
        let own = (me.place > 3).then_some(me.place - 1);
        for (row, p) in (0..3.min(r.order.len())).chain(own).enumerate() {
            let s = &r.ships[r.order[p]];
            let mine = s.human.is_some();
            let y = 120. + 33. * row as f32;
            self.plate(d.rect(20., y, 249., 30.), 7., a(NIGHT, 0.80));
            self.text(37., y + 15., Align2::LEFT_CENTER, &format!("{}", p + 1), 20., if p == 0 { GOLD } else { STEEL });
            self.text(68., y + 15., Align2::LEFT_CENTER, CRAFTS[s.craft].name, 20., if !s.active() { STEEL } else if mine { GOLD } else { PAPER });
            self.text(251., y + 15., Align2::RIGHT_CENTER, &format!("{} K.O.", s.kos), 20., if mine { GOLD } else { STEEL });
        }
    }

    /// Vorder- oder Hintermann mit Abstand.
    fn neighbour(&self, r: &Race, s: &Ship, other: &Ship, ahead: bool) {
        if !other.active() || other.finish.is_some() || r.time <= 0.0 {
            return;
        }
        let d = self.dim;
        let y = if ahead || s.place == 1 { 120. } else { 153. };
        let gap = (other.progress(r.track.len) - s.progress(r.track.len)).abs();
        let color = if ahead {
            GOLD
        } else if gap < 20. {
            RED
        } else {
            STEEL
        };
        self.plate(d.rect(20., y, 249., 30.), 7., a(NIGHT, 0.80));
        self.arrow(d.at(39., y + 15.), 6., ahead, color);
        self.text(54., y + 15., Align2::LEFT_CENTER, CRAFTS[other.craft].name, 20., PAPER);
        self.text(251., y + 15., Align2::RIGHT_CENTER, &format!("{gap:.0} m"), 20., color);
    }

    /// Warnt vor Gegnern dicht im Rücken, auf der Seite, auf der sie kommen.
    fn rear(&self, r: &Race, s: &Ship) {
        if r.mode == Mode::Time || !s.active() || s.finish.is_some() || r.time < 1. {
            return;
        }
        let mut near = [f32::MAX; 2];
        for o in r.ships.iter().filter(|o| o.active() && o.finish.is_none()) {
            let back = -r.track.delta(s.s, o.s);
            if (4.0..42.).contains(&back) {
                let side = &mut near[usize::from(o.x > s.x)];
                *side = side.min(back);
            }
        }
        let z = self.dim.z;
        let base = self.dim.full.center_bottom() - vec2(0., if self.dim.split { 40. } else { 58. } * z);
        for (i, gap) in near.into_iter().enumerate() {
            if gap == f32::MAX {
                continue;
            }
            let side = i as f32 * 2. - 1.;
            let close = 1. - (gap - 4.) / 38.;
            let color = if gap < 16. { RED } else { GOLD };
            let at = base + vec2(side * 196. * z, 0.);
            for j in 0..3 {
                let level = (close * 3.4 - j as f32).clamp(0.12, 1.);
                self.arrow(at - vec2(0., (j as f32 * 19.) * z), 13. - 1.5 * j as f32, true, a(color, 0.92 * level));
            }
            self.labels.draw(at + vec2(0., 20. * z), Align2::CENTER_CENTER, &format!("{gap:.0} m"), W::Bold, 18., color);
        }
    }

    fn timing(&self, r: &Race, s: &Ship) {
        let d = self.dim;
        let ko = r.mode == Mode::Knockout;
        let clock = if ko {
            r.hunt.left
        } else {
            s.finish.unwrap_or(r.time.max(0.))
        };
        let details = !self.minimal && !ko;
        self.plate(d.rect(-305., 20., 285., 56.), 12., a(NIGHT, 0.90));
        self.plate(d.rect(-39., 20., 19., 56.), 12., RED);
        self.text(
            -278.,
            48.,
            Align2::LEFT_CENTER,
            if ko { "RESTZEIT" } else { "GESAMT" },
            19.,
            STEEL,
        );
        self.labels.draw(
            d.at(-55., 48.),
            Align2::RIGHT_CENTER,
            &time(clock),
            W::Black,
            40.,
            if ko && clock < 10. { RED } else { PAPER },
        );
        if !details {
            return;
        }
        let best = s.laps.iter().copied().min_by(f32::total_cmp);
        let last = s.laps.last().copied();
        for (i, (label, value)) in [
            ("AKTUELL", lap_time(s, r.time)),
            ("LETZTE", last),
            ("BESTE", best),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 79. + i as f32 * 27.;
            let c = if i == 2 && best.is_some() {
                MINT
            } else {
                PAPER
            };
            self.plate(d.rect(-238., y, 205., 26.), 6., a(NIGHT, 0.79));
            self.text(-220., y + 13., Align2::LEFT_CENTER, label, 17., STEEL);
            self.text(
                -51.,
                y + 13.,
                Align2::RIGHT_CENTER,
                &value.map(time).unwrap_or_else(|| "–".into()),
                21.,
                c,
            );
        }
    }

    fn speed(&self, r: &Race, s: &Ship, state: &Player) {
        let d = self.dim;
        let compact = d.split || self.minimal;
        let active = boost(s) == Boost::Active;
        let fraction = if self.animated {
            state.speed
        } else {
            speed_fraction(s)
        };
        let hi = state.high;
        let accent = if active {
            MINT
        } else if hi {
            GOLD
        } else {
            RED
        };
        let cy = if compact { -73. } else { -91. };
        let height = if compact { 96. } else { 128. };
        let width = if compact { 281. } else { 328. };
        let edge = -20. - width;
        self.plate(
            d.rect(edge, -20. - height, width, height),
            23.,
            a(NIGHT, 0.88),
        );
        self.plate(d.rect(-50., -20. - height, 30., height), 23., accent);
        let scale = if compact { 72. } else { 94. };
        let burst = if self.animated && active {
            (1. - (r.time - state.boost_at) / 0.35).clamp(0., 1.)
        } else {
            0.
        };
        self.labels.draw(
            d.at(-124., cy),
            Align2::RIGHT_CENTER,
            &thousands(s.kmh().round() as u32),
            W::Black,
            scale + burst * 3.,
            if active { MINT } else { PAPER },
        );
        self.text(-65., cy + 10., Align2::RIGHT_CENTER, "km/h", 24., STEEL);
        if !self.minimal {
            let (label, col) = if active {
                ("BOOST", MINT)
            } else if self.drift_kick {
                ("DRIFTSCHUB", GOLD)
            } else if s.kick_t > 0. {
                ("LANDESCHUB", GOLD)
            } else if s.pad_t > 0. {
                ("SCHUBFELD", GOLD)
            } else if s.draft {
                ("WINDSCHATTEN", PAPER)
            } else {
                (CRAFTS[s.craft].name, PAPER)
            };
            self.plate(d.rect(-222., -height - 53., 201., 30.), 7., a(NIGHT, 0.84));
            self.text(-40., -height - 38., Align2::RIGHT_CENTER, label, 21., col);
        }
        let step = (width - 64.) / 22.;
        // Ansteigende Segmente: Höhe und Farbe zeigen das Tempo auch im Augenwinkel. Alle Segmente in einem Mesh statt 22 einzelner Polygonpfade.
        let mut segments = egui::Mesh::default();
        segments.reserve_vertices(22 * 4);
        segments.reserve_triangles(22 * 2);
        let cut = vec2(2.4 * d.z, 0.);
        for i in 0..22 {
            let x = edge + 16. + step * i as f32;
            let level = (fraction * 22. - i as f32).clamp(0., 1.);
            let c = if active {
                MINT
            } else if i < 14 {
                PAPER
            } else if i < 19 {
                GOLD
            } else {
                RED
            };
            let tall = if compact { 8. } else { 8. + 17. * (i as f32 / 21.).powf(1.6) };
            let bar = d.rect(x, -29. - tall, step - 1.5, tall);
            let fill = a(c, 0.20 + 0.80 * level);
            let first = segments.vertices.len() as u32;
            for p in [
                bar.left_top() + cut,
                bar.right_top(),
                bar.right_bottom() - cut,
                bar.left_bottom(),
            ] {
                segments.colored_vertex(p, fill);
            }
            segments.add_triangle(first, first + 1, first + 2);
            segments.add_triangle(first, first + 2, first + 3);
        }
        self.k.p.add(segments);
    }

    fn power(&self, r: &Race, s: &Ship, state: &Player) {
        let d = self.dim;
        let compact = self.minimal || d.split;
        let w = if compact { 308. } else { 350. };
        let e = s.energy.clamp(0., 100.);
        let low = e < 25.;
        let c = if low {
            RED
        } else if e < 50. {
            GOLD
        } else {
            MINT
        };
        let pulse = if self.animated && low {
            0.5 + 0.5 * (r.time * 5.).sin()
        } else {
            0.
        };
        let y = if compact { -99. } else { -112. };
        self.plate(d.rect(20., y, w, -20. - y), 16., a(NIGHT, 0.9));
        if low {
            self.gauge(d.rect(20., y, w, 3. + pulse * 3.), 1., c);
        } else {
            self.plate(d.rect(20., y, w, 3.), 1., c);
        }
        let delta = if self.animated && r.time - state.energy_at < 0.48 {
            state.energy_delta
        } else {
            0.
        };
        let title = if !s.active() {
            "AUS"
        } else if low {
            "KRITISCH"
        } else if s.charge || delta > 0. {
            "LÄDT"
        } else if delta < 0. {
            "ENERGIE −"
        } else {
            "ENERGIE"
        };
        self.text(
            48.,
            y + 26.,
            Align2::LEFT_CENTER,
            title,
            21.,
            if low || s.charge { c } else { PAPER },
        );
        // So oft reicht die Energie noch für einen Boost
        let shots = ((e - 1.) / BOOST_COST).max(0.) as u32;
        let ready = format!("BOOST × {shots}");
        let (status, color) = match boost(s) {
            Boost::Locked => ("BOOST AB R. 2", STEEL),
            Boost::Low => ("BOOST GESPERRT", RED),
            Boost::Ready => (ready.as_str(), MINT),
            Boost::Active => ("BOOST AKTIV", MINT),
            Boost::Off => ("–", STEEL),
        };
        self.text(w - 76., y + 26., Align2::RIGHT_CENTER, status, 19., color);
        self.labels.draw(
            d.at(w - 10., y + 25.),
            Align2::RIGHT_CENTER,
            &format!("{e:.0}"),
            W::Black,
            37.,
            c,
        );
        let rail = d.rect(40., if compact { -51. } else { -57. }, w - 40., if compact { 18. } else { 24. });
        self.gauge(rail.expand(1.8 * d.z), 4., a(NIGHT, 0.84));
        let fill = |level: f32| {
            Rect::from_min_size(
                rail.min,
                vec2(rail.width() * (level / 100.).clamp(0., 1.), rail.height()),
            )
        };
        if delta < 0. {
            self.gauge(fill(e - delta), 4., a(RED, 0.72));
        }
        if e > 0. {
            let value = fill(e);
            self.gauge(
                value,
                (value.width() / d.z * 0.4).min(4.),
                if delta > 0. { PAPER } else { c },
            );
        }
        if e > 4. {
            // Lichtkante auf der oberen Hälfte
            let shine = Rect::from_min_size(rail.min, vec2(fill(e).width() - 3. * d.z, rail.height() * 0.34));
            self.gauge(shine, 2., a(PAPER, 0.26));
        }
        // Eine Marke je Boost
        for k in 1..=(99. / BOOST_COST) as i32 {
            let at = fill(BOOST_COST * k as f32 + 1.).right();
            let ink = if e > BOOST_COST * k as f32 { INK } else { a(STEEL, 0.5) };
            self.k.p.line_segment(
                [pos2(at + 1.5 * d.z, rail.top()), pos2(at - 1.5 * d.z, rail.bottom())],
                Stroke::new(if k == 1 { 3. } else { 1.8 } * d.z, ink),
            );
        }
        if s.active() && s.finish.is_none() && (!self.minimal || s.drift > 0. || self.drift_kick) {
            let ready = s.drift > telemetry::DRIFT_READY;
            let label = if self.drift_kick {
                "DRIFTSCHUB"
            } else if ready {
                "LOSLASSEN"
            } else {
                "DRIFT"
            };
            let color = if ready || self.drift_kick {
                GOLD
            } else if s.drift > 0. {
                MINT
            } else {
                STEEL
            };
            self.plate(d.rect(28., y - 36., w - 14., 32.), 7., a(NIGHT, 0.84));
            self.text(46., y - 20., Align2::LEFT_CENTER, label, 18., color);
            let charge = (s.drift / telemetry::DRIFT_MAX).clamp(0., 1.);
            let flash = if self.animated && ready {
                (1. - (r.time - state.drift_at) / 0.4).clamp(0., 1.)
            } else {
                0.
            };
            let bar = d.rect(151., y - 24., w - 157., 8. + 2. * flash);
            self.gauge(bar.expand(1.8 * d.z), 2., a(NIGHT, 0.84));
            if charge > 0.0 {
                let len = bar.width() * charge;
                self.gauge(
                    Rect::from_min_size(bar.min, vec2(len, bar.height())),
                    2f32.min(len / d.z * 0.4),
                    color,
                );
            }
            let threshold =
                bar.left() + bar.width() * telemetry::DRIFT_READY / telemetry::DRIFT_MAX;
            self.k.p.line_segment(
                [
                    pos2(threshold, bar.top() - 3. * d.z),
                    pos2(threshold, bar.bottom() + 3. * d.z),
                ],
                Stroke::new(2. * d.z, if ready { INK } else { STEEL }),
            );
        }
    }

    fn map_box(&self) -> Rect {
        let d = self.dim;
        let small = d.split || self.minimal;
        let (w, h, base) = if small {
            (158., 101., -148.)
        } else {
            (224., 150., -168.)
        };
        let rect = d.rect(24., base - h, w, h);
        self.plate(rect, 15., a(NIGHT, 0.56));
        rect.shrink2(vec2(24., 13.) * d.z)
    }
}

pub(super) fn message(
    k: &Ink,
    graphics: &Ink,
    full: Rect,
    n: &Note,
    opacity: f32,
    background: f32,
) {
    let labels = Labels {
        ink: graphics,
        opacity: opacity * k.p.opacity(),
    };
    let center = pos2(full.center().x, full.top() + 66. * k.k);
    let w = (k
        .width(&n.text, W::Black, 32.)
        .max(k.width(&n.sub, W::Bold, 21.))
        + 64. * k.k)
        .min(full.width() * 0.39);
    let sub = !n.sub.is_empty();
    let rect = Rect::from_center_size(center, vec2(w, if sub { 70. } else { 47. } * k.k));
    if background > 0.0 {
        graphics.skew(rect, a(NIGHT, 0.9 * opacity * background));
    }
    labels.draw(
        center - vec2(0., if sub { 12. * k.k } else { 0. }),
        Align2::CENTER_CENTER,
        &n.text,
        W::Black,
        32.,
        n.col,
    );
    if sub {
        labels.draw(
            center + vec2(0., 16. * k.k),
            Align2::CENTER_CENTER,
            &n.sub,
            W::Bold,
            21.,
            PAPER,
        );
    }
}

#[cfg(test)]
mod tests;
