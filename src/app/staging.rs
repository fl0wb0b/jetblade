//! Regie ohne eigene Rennuhr. Nur die UI darf den Vorspann weiterschalten.
//! Die Auslaufzeit gehört weiterhin zum Rennen, bis run die Wertung abschließt.
use super::*;
use crate::save::{Length, Presentation};
use hangar::STEEL;
use hangar::paint::{
    BASE, ICE, LEFT, LINE, MID, PANEL, PLAYER, RAIL, RIGHT, button, frame, name, text,
};
mod broadcast;
#[cfg(test)]
pub(super) use broadcast::grid_camera;
mod board;
mod podium;
#[cfg(test)]
mod tests;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shot {
    Track,
    Grid,
    Drivers,
    Cockpit,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Page {
    #[default]
    Race,
    Championship,
    Awards,
}

#[derive(Default)]
pub(super) struct Stage {
    shots: Vec<(Shot, f32)>,
    index: usize,
    elapsed: f32,
    pub(super) telemetry: Telemetry,
    pub(super) lap_record: bool,
    pub(super) closed: bool,
    pub(super) skip_finish: bool,
    pub(super) pad_ids: [Option<gilrs::GamepadId>; 2],
    pub(super) block_south: Vec<gilrs::GamepadId>,
    page: Page,
    offset: usize,
    seen: bool,
    fresh: bool,
}
impl Stage {
    pub(super) fn start(r: &Race, cfg: Presentation, intro: bool) -> Self {
        let mut s = Self {
            telemetry: Telemetry::new(r),
            ..Default::default()
        };
        if intro {
            for (shot, len, full, short) in [
                (Shot::Track, cfg.track, 3.4, 0.8),
                (Shot::Grid, cfg.grid, 2.4, 0.5),
                (Shot::Drivers, cfg.drivers, 3.4, 1.),
            ] {
                if len != Length::Minimal {
                    s.shots
                        .push((shot, if len == Length::Full { full } else { short }));
                }
            }
            if !s.shots.is_empty() {
                let long = s.shots.iter().any(|q| q.1 > 1.);
                s.shots.push((Shot::Cockpit, if long { 0.8 } else { 0.4 }));
            }
        }
        s
    }
    pub(super) fn capture_confirm(&mut self, pads: &Option<gilrs::Gilrs>) {
        self.block_south.clear();
        if let Some(g) = pads {
            self.block_south.extend(
                g.gamepads()
                    .filter(|(_, p)| p.is_pressed(gilrs::Button::South))
                    .map(|(id, _)| id),
            );
        }
    }
    fn shot(&self) -> Option<Shot> {
        self.shots.get(self.index).map(|p| p.0)
    }
    pub(super) fn intro(&self) -> bool {
        self.shot().is_some()
    }
    pub(super) fn advance(&mut self, dt: f32, all: bool, next: bool) {
        if all {
            self.index = self.shots.len();
            self.elapsed = 0.;
            return;
        }
        self.elapsed += dt;
        if let Some(&(_, duration)) = self.shots.get(self.index)
            && (next || self.elapsed >= duration)
        {
            self.index += 1;
            self.elapsed = if next { 0. } else { self.elapsed - duration };
        }
    }
    fn show(&mut self, page: Page) {
        self.page = page;
        self.offset = 0;
        self.elapsed = 0.;
        self.fresh = true;
    }
    pub(super) fn show_race(&mut self) {
        self.show(Page::Race);
    }
    pub(super) fn awards(&self) -> bool {
        self.page == Page::Awards
    }
}

#[derive(Default, Debug, Clone, Copy, PartialEq)]
struct Stat {
    start: usize,
    peak: Option<f32>,
    done: bool,
}
#[derive(Default)]
pub(super) struct Telemetry([Stat; 2]);
impl Telemetry {
    fn new(r: &Race) -> Self {
        let mut data = Self::default();
        for s in &r.ships {
            if let Some(h) = s.human {
                data.0[h].start = s.place;
            }
        }
        data
    }
    pub(super) fn observe(&mut self, r: &Race) {
        if r.time < 0. {
            return;
        }
        for s in &r.ships {
            let Some(h) = s.human else { continue };
            let t = &mut self.0[h];
            if t.done {
                continue;
            }
            if s.active() && s.kmh().is_finite() {
                t.peak = Some(t.peak.unwrap_or(0.).max(s.kmh()));
            }
            t.done = s.finish.is_some()
                || !s.active()
                || r.mode == Mode::Knockout && r.hunt.left <= 0.;
        }
    }
}

fn ranking(points: &[u32; 30]) -> [usize; 30] {
    let mut order = std::array::from_fn(|i| i);
    order.sort_by_key(|&i| std::cmp::Reverse(points[i]));
    order
}
impl Cup {
    fn last(&self) -> bool {
        self.race + 1 == course::order(self.id).len()
    }
    fn position(&self, id: usize) -> usize {
        ranking(&self.points).iter().position(|&i| i == id).unwrap() + 1
    }
    fn delta(&self, id: usize) -> Option<i32> {
        if self.history.len() < 2 {
            return None;
        }
        let last = self.history.last()?;
        let previous = std::array::from_fn(|i| self.points[i] - last[i]);
        Some(
            ranking(&previous).iter().position(|&i| i == id)? as i32 + 1 - self.position(id) as i32,
        )
    }
    // Derselbe Schnitt wie bisher beim ersten Aufruf des Ergebnisbildes.
    fn award(&mut self, r: &Race) -> bool {
        if self.counted
            || r.mode != Mode::Cup
            || !complete(r)
            || !r
                .ships
                .iter()
                .any(|s| s.human == Some(0) && s.finish.is_some())
            || !self.grid.finish(r)
        {
            return false;
        }
        let mut round = [0; 30];
        for s in &r.ships {
            if s.state != State::Out || s.finish.is_some() {
                let p = points(s.place);
                self.points[s.craft] += p;
                round[s.craft] += p;
            }
        }
        self.history.push(round);
        self.counted = true;
        true
    }
    fn next_track(&mut self, retry: bool) -> Option<usize> {
        if retry {
            if self.counted || self.tries == 0 {
                return None;
            }
            self.tries -= 1;
        } else {
            if !self.counted || self.last() {
                return None;
            }
            self.grid.advance();
            self.race += 1;
            self.counted = false;
        }
        Some(course::order(self.id)[self.race])
    }
}
pub(super) fn complete(r: &Race) -> bool {
    // Der Abräumer endet nur mit der Uhr: Zerstörte kommen zurück, Gegner rücken nach
    if r.mode == Mode::Knockout {
        return r.hunt.left <= 0.;
    }
    r.ships
        .iter()
        .filter(|s| s.human.is_some())
        .all(|s| s.finish.is_some() || s.state == State::Out)
}
fn best(s: &Ship) -> Option<f32> {
    s.laps.iter().copied().min_by(f32::total_cmp)
}
fn clock(t: Option<f32>) -> String {
    t.map(time).unwrap_or_else(|| "—".into())
}
fn signed(d: i32) -> String {
    if d == 0 {
        "±0".into()
    } else {
        format!("{d:+}")
    }
}
fn label(m: Mode) -> &'static str {
    match m {
        Mode::Cup => "Cup",
        Mode::Time => "Zeitrennen",
        Mode::Knockout => "Abräumer",
        Mode::Single => "Einzelrennen",
        Mode::Duel => "Duell",
    }
}
fn outcome(m: Mode, s: &Ship, record: bool) -> (&'static str, Color32) {
    if s.state == State::Out && s.finish.is_none() && m != Mode::Knockout {
        return ("Ausgeschieden", RED);
    }
    match m {
        Mode::Knockout if record => ("Neuer Bestwert", MINT),
        Mode::Knockout => ("Zeit abgelaufen", GOLD),
        Mode::Time if record => ("Neue Bestzeit", MINT),
        Mode::Time => ("Im Ziel", ICE),
        _ if s.place == 1 => ("Sieg", GOLD),
        _ if s.place <= 3 => ("Podium", MINT),
        _ => ("Im Ziel", ICE),
    }
}
impl App {
    pub(super) fn finalize(&mut self) {
        if self.screen != Screen::Race || !self.stage.closed || self.end_t <= 3.6 {
            return;
        }
        if let (Some(c), Some(r)) = (&mut self.cup, &self.race)
            && c.award(r)
            && c.last()
            && !self.auto
        {
            let p = c.position(r.ships.iter().find(|s| s.human == Some(0)).unwrap().craft);
            let e = self
                .save
                .cups
                .entry(format!("{}-{}", c.id, self.save.level))
                .or_insert(99);
            if p < *e {
                *e = p;
                self.save.store();
            }
        }
        self.stage.show(Page::Race);
        self.go(Screen::Results);
    }
    pub(super) fn provisional(&self) -> bool {
        self.end_t > 0.
            && self.screen == Screen::Race
            && (self.stage.skip_finish
                || self.end_t
                    >= match self.save.presentation.finish {
                        Length::Full => 4.,
                        Length::Short => 1.5,
                        Length::Minimal => 0.65,
                    })
    }
}

use hangar::layout::Layout;
fn xy(l: Layout, x: f32, y: f32) -> Pos2 {
    l.area.min + vec2(x, y) * l.z
}
fn panel(k: &Ink, r: Rect, c: Color32) {
    k.p.rect_filled(r, 0., a(PANEL, 0.96));
    frame(k, r, 1., a(c, 0.55));
    k.p.rect_filled(
        Rect::from_min_size(r.min, vec2(4. * k.k, r.height())),
        0.,
        c,
    );
}
fn fit_text(k: &Ink, p: Pos2, align: Align2, s: &str, size: f32, max: f32, c: Color32) {
    let fit = (max * k.k / k.width(s, W::Bold, size).max(1.)).min(1.);
    text(k, p, align, s, size * fit, c);
}
impl App {
    fn accent(&self) -> Color32 {
        self.cup.as_ref().map_or(ICE, |c| course::color(c.id))
    }
    fn banner(&self, k: &Ink, l: Layout, heading: &str, right: &str) {
        let col = self.accent();
        let x = if let Some(c) = &self.cup {
            course::logo(k, c.id, xy(l, 49., 44.), 26.);
            text(
                k,
                xy(l, 88., 24.),
                LEFT,
                &format!(
                    "{}    /    RENNEN  {:02}   VON   {:02}",
                    CUPS[c.id].0.to_uppercase(),
                    c.race + 1,
                    course::order(c.id).len()
                ),
                16.,
                col,
            );
            86.
        } else {
            text(
                k,
                xy(l, 26., 24.),
                LEFT,
                &label(self.mode).to_uppercase(),
                16.,
                col,
            );
            24.
        };
        name(k, xy(l, x, 55.), LEFT, heading, 38., 680., PAPER);
        fit_text(k, xy(l, l.width() - 26., 49.), RIGHT, right, 21., 380., col);
        k.fade_x(l.rect(24., 85., l.width() - 48., 2.), col, a(col, 0.12));
    }
}
