//! Gemeinsamer Hangar für Gleiterauswahl und Feintuning.
use super::*;
use input::Control;
use layout::Layout;
use performance::{FACTORY, N, sheet};

mod input;
pub(super) mod layout;
pub(super) mod paint;
mod performance;
mod portraits;
mod preview;
#[cfg(test)]
mod tests;

pub(super) const STEEL: Color32 = Color32::from_rgb(157, 186, 202);

#[derive(Default)]
struct Animation {
    last: Option<usize>,
    previous: Option<usize>,
    blend: f32,
    bars: [f32; N],
}
impl Animation {
    fn update(&mut self, id: usize, target: [f32; N], dt: f32, reduced: bool) {
        if self.last != Some(id) {
            self.previous = self.last.replace(id);
            self.blend = if self.previous.is_some() && !reduced {
                0.
            } else {
                1.
            };
        }
        self.blend = (self.blend + dt / 0.145).min(1.);
        if self.blend >= 1. {
            self.bars = target;
            self.previous = None;
        } else {
            for (bar, t) in self.bars.iter_mut().zip(target) {
                *bar += (t - *bar) * (1. - (-28. * dt).exp());
            }
        }
    }
}

#[derive(Default)]
pub(super) struct Hangar {
    mouse: usize,
    drag: Option<usize>,
    ready: [bool; 2],
    keys: [Control; 2],
    sticks: [(i32, i32); 2],
    display: [Animation; 2],
    portraits: portraits::Portraits,
    angle: f32,
    bounds: Vec<preview::Bounds>,
}

impl Hangar {
    pub(super) fn portrait(&self, k: &Ink, id: usize, r: Rect) {
        self.portraits.paint(k, CRAFTS[id].no, r, r.width() <= 128., 1.);
    }

    pub(super) fn setup_portrait(&self, k: &Ink, no: u8, r: Rect) {
        self.portraits.paint(k, no, r, false, 1.);
    }

    pub(super) fn menu_motion(&mut self, dt: f32) {
        self.angle = (self.angle + dt * 0.37) % std::f32::consts::TAU;
    }

    pub(super) fn register(&mut self, mesh: &craft::Mesh) {
        self.bounds.push(preview::Bounds::measure(mesh));
    }
    pub(super) fn enter(&mut self, fresh: bool) {
        self.ready = [false; 2];
        self.drag = None;
        self.keys = Default::default();
        if fresh {
            self.display = Default::default();
            self.mouse = 0;
            self.angle = -1.05;
        }
    }
    fn apply(&mut self, l: Layout, save: &mut Save) -> Option<Screen> {
        let mut leave = false;
        for h in 0..l.players() {
            let Control {
                nav,
                reset,
                pick,
                fraction,
            } = self.keys[h];
            if nav.back {
                if self.ready[h] {
                    self.ready[h] = false;
                } else {
                    leave = true;
                }
                continue;
            }
            if self.ready[h] {
                continue;
            }
            if l.tuning {
                let t = &mut save.tune[h];
                *t = if reset {
                    FACTORY
                } else if let Some(value) = fraction {
                    value.clamp(0., 1.)
                } else if nav.tab {
                    if *t > 0.99 { 0. } else { (*t + 0.25).min(1.) }
                } else {
                    (*t + nav.dx.signum() as f32 * 0.25).clamp(0., 1.)
                };
            } else {
                save.craft[h] = pick.unwrap_or_else(|| input::moved(save.craft[h], nav.dx, nav.dy));
            }
            if nav.ok {
                self.ready[h] = true;
                if self.drag == Some(h) {
                    self.drag = None;
                }
            }
        }
        if leave {
            return Some(if l.tuning {
                Screen::Craft
            } else {
                Screen::Main
            });
        }
        if self.ready[..l.players()].iter().all(|v| *v) {
            return Some(if l.tuning {
                Screen::Course
            } else {
                Screen::Tune
            });
        }
        None
    }
}

impl Screen {
    pub(super) fn hangar(self) -> bool {
        matches!(self, Self::Craft | Self::Tune)
    }
}

impl App {
    pub(super) fn prepare_hangar(
        &mut self,
        ctx: &egui::Context,
        full: Rect,
        dt: f32,
    ) -> Option<Screen> {
        let l = Layout::new(full, self.mode == Mode::Duel, self.screen == Screen::Tune);
        let hangar = &mut self.hangar;
        ctx.input(|i| hangar.pointer(i, l));
        let before = (self.save.craft, self.save.tune, hangar.mouse);
        let ready = hangar.ready;
        let next = hangar.apply(l, &mut self.save);
        if hangar.ready != ready || next.is_some() {
            self.audio.play(Sfx::Pick, 0.85, 0.);
        } else if before != (self.save.craft, self.save.tune, hangar.mouse) && hangar.drag.is_none()
        {
            self.audio.play(Sfx::Click, 0.7, 0.);
        }
        if next == Some(Screen::Course) && self.shot.is_none() {
            self.save.store();
        }
        if !self.save.reduced_motion {
            hangar.menu_motion(dt);
        }
        for h in 0..l.players() {
            let id = self.save.craft[h];
            let bars = sheet(&CRAFTS[id], self.save.tune[h]).bars;
            hangar.display[h].update(id, bars, dt, self.save.reduced_motion || l.tuning);
        }
        next
    }
}
