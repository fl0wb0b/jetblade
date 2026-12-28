use super::*;
use egui::InputState;
use gilrs::{Axis, Button, EventType};

#[derive(Default, Clone, Copy)]
pub(super) struct Control {
    pub nav: Nav,
    pub reset: bool,
    pub pick: Option<usize>,
    pub fraction: Option<f32>,
}

fn keyboard(i: &InputState, duel: bool, h: usize) -> Control {
    use Key::*;
    let key = |a, b| {
        (!duel || h == 0) && options::pressed(i, a) || (!duel || h == 1) && options::pressed(i, b)
    };
    let held = |a, b| {
        ((!duel || h == 0) && i.key_pressed(a) || (!duel || h == 1) && i.key_pressed(b)) as i32
    };
    Control {
        nav: Nav {
            dx: held(D, ArrowRight) - held(A, ArrowLeft),
            dy: held(S, ArrowDown) - held(W, ArrowUp),
            ok: key(Space, Enter),
            back: key(Escape, Backspace),
            tab: h == 0 && options::pressed(i, Tab),
            ..Default::default()
        },
        reset: key(F, Minus),
        ..Default::default()
    }
}

pub(super) fn player(duel: bool, count: usize, index: usize) -> Option<usize> {
    if index >= count || index >= 2 || (!duel && index != 0) {
        return None;
    }
    Some(if duel && count == 1 { 1 } else { index })
}

impl Control {
    pub(super) fn button(&mut self, b: Button) {
        self.nav.pad(b);
        self.reset |= b == Button::West;
    }
}

impl Hangar {
    pub(in crate::app) fn poll(
        &mut self,
        ctx: &egui::Context,
        pads: &mut Option<gilrs::Gilrs>,
        duel: bool,
    ) {
        self.keys = ctx.input(|i| std::array::from_fn(|h| keyboard(i, duel, h)));
        if let Some(g) = pads {
            while let Some(e) = g.next_event() {
                if let EventType::ButtonPressed(b, _) = e.event {
                    let count = g.gamepads().count();
                    if let Some(h) = g
                        .gamepads()
                        .position(|(id, _)| id == e.id)
                        .and_then(|i| player(duel, count, i))
                    {
                        self.keys[h].button(b);
                    }
                }
            }
            let mut sticks = [(0, 0); 2];
            let count = g.gamepads().count();
            for (i, (_, pad)) in g.gamepads().take(2).enumerate() {
                let Some(h) = player(duel, count, i) else {
                    continue;
                };
                let q = |x: f32| (x > 0.6) as i32 - (x < -0.6) as i32;
                let v = (
                    q(pad.value(Axis::LeftStickX)),
                    -q(pad.value(Axis::LeftStickY)),
                );
                if v.0 != 0 && v.0 != self.sticks[h].0 {
                    self.keys[h].nav.dx = v.0;
                }
                if v.1 != 0 && v.1 != self.sticks[h].1 {
                    self.keys[h].nav.dy = v.1;
                }
                sticks[h] = v;
            }
            self.sticks = sticks;
        }
        if !ctx.input(|i| i.focused) {
            self.keys = Default::default();
            self.drag = None;
        }
    }

    pub(super) fn pointer(&mut self, i: &InputState, l: Layout) {
        if !i.focused {
            return;
        }
        let p = &i.pointer;
        let click =
            |r: Rect| p.primary_clicked() && p.interact_pos().is_some_and(|at| r.contains(at));
        if click(l.back()) {
            self.keys[self.mouse].nav.back = true;
        }
        for h in 0..l.players() {
            if click(l.confirm(h)) {
                if self.ready[h] {
                    self.keys[h].nav.back = true;
                } else {
                    self.keys[h].nav.ok = true;
                }
            }
            if l.tuning {
                if !self.ready[h]
                    && p.primary_pressed()
                    && p.press_origin()
                        .or_else(|| p.interact_pos())
                        .is_some_and(|at| l.slider(h).contains(at))
                {
                    self.drag = Some(h);
                    self.mouse = h;
                }
                if click(l.reset(h)) {
                    self.keys[h].reset = true;
                }
            } else if l.duel && click(l.mouse(h)) {
                self.mouse = h;
            }
        }
        if let Some(h) = self.drag {
            if let Some(at) = p.interact_pos() {
                self.keys[h].fraction = Some(egui::remap_clamp(at.x, l.rail(h), 0.0..=1.0));
            }
            if !p.primary_down() {
                self.drag = None;
            }
        } else if !l.tuning {
            self.keys[self.mouse].pick = (0..30).find(|&id| click(l.cell(id)));
        }
    }
}

pub(super) fn moved(id: usize, dx: i32, dy: i32) -> usize {
    let col = (id as i32 % 10 + dx.signum()).rem_euclid(10);
    let row = (id as i32 / 10 + dy.signum()).rem_euclid(3);
    (row * 10 + col) as usize
}
