//! Pause und Rückkehr zum Rennen. Der Optionsbildschirm lässt die Pause aktiv.
use super::{App, Nav, Screen};
use crate::sim::Input;
use crate::ui::*;
use eframe::egui::{self, Align2, Rect, pos2};

pub(super) const SETTINGS: usize = 1;

// Pro Fahrer und Achse nur das unterdrücken, was beim Fortsetzen noch
// anlag. Andere Achsen und ein Richtungswechsel bleiben sofort verfügbar.
#[derive(Default)]
pub(super) struct Held {
    steer: f32,
    pitch: f32,
    lean: f32,
    gas: bool,
    brake: bool,
}

impl Held {
    pub fn capture(input: Input) -> Self {
        Self {
            steer: input.steer,
            pitch: input.pitch,
            lean: input.lean,
            gas: input.gas > 0.0,
            brake: input.brake,
        }
    }

    pub fn filter(&mut self, input: &mut Input) {
        for (held, axis) in [
            (&mut self.steer, &mut input.steer),
            (&mut self.pitch, &mut input.pitch),
            (&mut self.lean, &mut input.lean),
        ] {
            if *held * *axis > 0.0 {
                *axis = 0.0;
            } else {
                *held = 0.0;
            }
        }
        self.gas &= input.gas > 0.0;
        self.brake &= input.brake;
        if self.gas {
            input.gas = 0.0;
        }
        if self.brake {
            input.brake = false;
        }
    }
}

impl App {
    fn resume(&mut self, ctx: &egui::Context) {
        self.reset_input();
        // Noch im Pausenstatus nur den Istzustand erfassen.
        self.drive_input(ctx);
        self.paused = false;
    }

    pub(super) fn pause(&mut self, ctx: &egui::Context, k: &Ink, full: Rect, input: Option<Nav>) {
        let z = k.k;
        k.p.rect_filled(full, 0.0, a(INK, 0.7));
        let x = full.left() + 56.0 * z;
        k.slant(
            pos2(x, full.top() + 130.0 * z),
            Align2::LEFT_TOP,
            if self.online.on() { "Menü" } else { "Pause" },
            W::Black,
            96.0,
            PAPER,
        );
        let mut items = vec!["Weiterfahren".into(), "Einstellungen".into(), "Neu starten".into(), "Rennen verlassen".into()];
        if self.online.on() {
            items.remove(2);
            k.text(
                pos2(x, full.top() + 480.0 * z),
                Align2::LEFT_TOP,
                "Das Rennen läuft weiter. Wer es verlässt, verlässt auch die Lobby.",
                W::Medium,
                26.0,
                PAPER,
            );
        }
        let cup = self.cup.as_ref().map(|c| c.tries);
        if let Some(t) = cup {
            k.text(
                pos2(x, full.top() + 520.0 * z),
                Align2::LEFT_TOP,
                &format!("Ein Neustart kostet im Cup einen Versuch. Übrig: {t}"),
                W::Medium,
                26.0,
                PAPER,
            );
        }
        let hit = self.list(
            ctx,
            k,
            pos2(x - 14.0 * z, full.top() + 260.0 * z),
            400.0,
            &items,
            input.unwrap_or_default(),
            44.0,
        );
        let Some(n) = input.filter(|_| ctx.input(|i| i.focused)) else {
            return;
        };
        if n.back {
            self.resume(ctx);
            return;
        }
        match hit {
            Some(0) => self.resume(ctx),
            Some(SETTINGS) => self.go(Screen::Options),
            Some(2) if self.online.on() => self.leave_online(None),
            Some(2) if cup != Some(0) => {
                if let Some(c) = &mut self.cup {
                    c.tries -= 1;
                }
                self.launch(self.track_id);
            }
            Some(3) => self.to_menu(),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn held_controls_need_release_but_other_inputs_work() {
        let menu = Input {
            steer: 0.7,
            pitch: -1.,
            lean: -1.,
            gas: 1.,
            brake: true,
            ..Default::default()
        };
        let mut gate = Held::capture(menu);
        for _ in 0..3 {
            let mut input = Input {
                steer: 0.2,
                gas: 0.6,
                ..menu
            };
            gate.filter(&mut input);
            assert_eq!(
                (input.steer, input.pitch, input.lean, input.gas),
                (0., 0., 0., 0.)
            );
            assert!(!input.brake);
        }
        let mut opposite = Input {
            steer: -0.5,
            ..Default::default()
        };
        gate.filter(&mut opposite);
        assert_eq!(opposite.steer, -0.5);
        let mut fresh = menu;
        gate.filter(&mut fresh);
        assert_eq!(
            (fresh.steer, fresh.lean, fresh.pitch, fresh.gas),
            (0.7, -1., -1., 1.)
        );
        assert!(fresh.brake);
    }
}
