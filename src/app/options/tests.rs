use super::*;

#[derive(Default)]
struct Menu {
    ctx: egui::Context,
    state: Interaction,
    save: Save,
    sel: usize,
}

fn button(x: f32, y: f32, pressed: bool) -> Event {
    Event::PointerButton {
        pos: pos2(x, y),
        button: PointerButton::Primary,
        pressed,
        modifiers: Default::default(),
    }
}

impl Menu {
    fn frame(&mut self, events: Vec<Event>, nav: Nav) -> bool {
        let rows = std::array::from_fn(|i| Row::new(Pos2::ZERO, 1.0, i));
        let raw = egui::RawInput {
            events,
            ..Default::default()
        };
        let mut back = false;
        let mut output = self.ctx.run_ui(raw, |ui| {
            back = ui.input(|i| {
                self.state
                    .input(&rows, &mut self.sel, &mut self.save, i, nav)
            });
        });
        output.textures_delta.clear();
        back
    }

    fn click(&mut self, x: f32, y: f32) {
        self.frame(
            vec![button(x, y, true), button(x, y, false)],
            Nav::default(),
        );
    }
}

#[test]
fn slider_percentages_and_hitboxes_scale_together() {
    for (w, h) in [
        (900., 560.),
        (1280., 800.),
        (1024., 1024.),
        (1920., 1080.),
        (3440., 1440.),
    ] {
        let z = (w / 1180.0_f32).min(h / 800.0);
        let full = Rect::from_min_size(pos2(7.5, 23.), vec2(w, h));
        for (i, (setting, _)) in ROWS.into_iter().enumerate() {
            let r = Row::new(full.min, z, i);
            assert!(full.contains_rect(r.area));
            assert_eq!(
                r.hit(setting, r.area.left_center() + vec2(50.0 * z, 0.0)),
                None
            );
            if i >= 5 {
                assert_eq!(r.hit(setting, r.switch.center()), Some(Control::Switch));
                assert_eq!(r.hit(setting, r.less.center()), None);
            } else {
                assert_eq!(r.hit(setting, r.less.center()), Some(Control::Less));
                assert_eq!(r.hit(setting, r.less.left_top()), None);
                assert_eq!(r.hit(setting, r.more.center()), Some(Control::More));
                assert_eq!(
                    r.hit(setting, r.slider.center()),
                    (i < 2).then_some(Control::Slider)
                );
            }
            if i < 2 {
                for p in 0..=100 {
                    let x = egui::lerp(r.rail(), p as f32 / 100.0);
                    assert_eq!(percent(r.fraction(x)), p);
                }
            }
        }
    }
}

#[test]
fn click_and_drag_keep_one_channel_and_ignore_navigation() {
    let mut m = Menu::default();
    m.click(524., 170.);
    assert_eq!(m.save.music, 0.5);
    m.frame(vec![button(524., 242., true)], Nav::default());
    assert_eq!(m.save.sfx, 0.5);
    assert_eq!(m.state.held, Some(Control::Slider));
    m.frame(
        vec![Event::PointerMoved(pos2(0., 170.))],
        Nav {
            dx: 1,
            dy: 1,
            ok: true,
            ..Default::default()
        },
    );
    assert_eq!((m.sel, m.save.music, m.save.sfx), (1, 0.5, 0.0));
    m.frame(vec![button(756., 314., false)], Nav::default());
    assert_eq!((m.save.sfx, m.save.quality), (1.0, 2));
    assert!(m.state.held.is_none());
    m.frame(vec![Event::PointerMoved(pos2(524., 242.))], Nav::default());
    assert_eq!(m.save.sfx, 1.0);
}

#[test]
fn focus_loss_pointer_exit_and_back_end_drag() {
    for (events, back) in [
        (vec![Event::WindowFocused(false)], false),
        (vec![Event::PointerGone], false),
        (vec![], true),
    ] {
        let mut m = Menu::default();
        m.frame(vec![button(524., 170., true)], Nav::default());
        m.frame(
            events,
            Nav {
                back,
                ..Default::default()
            },
        );
        assert!(m.state.held.is_none() && m.state.dirty);
        m.frame(
            vec![
                Event::PointerMoved(pos2(620., 170.)),
                button(620., 170., false),
            ],
            Nav::default(),
        );
        assert_eq!(m.save.music, 0.5);
    }
}

#[test]
fn buttons_require_matching_release_and_step_once() {
    let mut m = Menu::default();
    m.click(100., 170.);
    m.click(677., 170.);
    m.frame(
        vec![button(380., 170., true), button(756., 170., false)],
        Nav::default(),
    );
    assert!(!m.state.dirty);
    m.frame(vec![button(756., 170., true)], Nav::default());
    m.frame(vec![], Nav::default());
    assert_eq!(m.save.music, 0.6);
    m.frame(vec![button(756., 170., false)], Nav::default());
    assert_eq!(m.save.music, 0.65);
    m.save.sfx = 0.03;
    m.click(380., 242.);
    assert_eq!(m.save.sfx, 0.0);
    m.save.music = 0.98;
    m.click(756., 170.);
    assert_eq!(m.save.music, 1.0);
    assert!(!Music.step(&mut m.save, 1));
    assert!(!Effects.step(&mut m.save, -1));
}

#[test]
fn choices_wrap_and_switches_round_trip_with_old_save() {
    let mut m = Menu::default();
    m.save =
        serde_json::from_str(r#"{"music":0.37,"records":{"Test":{"race":81.5}},"cups":{"Cup":2}}"#)
            .unwrap();
    m.click(756., 314.);
    m.click(380., 386.);
    m.click(380., 458.);
    m.click(736., 530.);
    m.click(736., 602.);
    let s: Save = serde_json::from_slice(&serde_json::to_vec(&m.save).unwrap()).unwrap();
    assert_eq!((s.quality, s.style, s.cam), (0, 3, 2));
    assert!(s.fullscreen && s.reduced_motion);
    assert_eq!(
        (s.music, s.records["Test"].race, s.cups["Cup"]),
        (0.37, Some(81.5), 2)
    );
    m.click(380., 314.);
    m.click(756., 386.);
    m.click(756., 458.);
    m.click(736., 530.);
    m.click(736., 602.);
    assert_eq!((m.save.quality, m.save.style, m.save.cam), (2, 0, 0));
    assert!(!m.save.fullscreen && !m.save.reduced_motion);
}

#[test]
fn navigation_preserves_selection_and_combines_simultaneous_inputs() {
    let mut m = Menu::default();
    m.frame(
        vec![],
        Nav {
            dy: -1,
            ..Default::default()
        },
    );
    assert_eq!(m.sel, 6);
    m.frame(
        vec![],
        Nav {
            ok: true,
            ..Default::default()
        },
    );
    assert!(m.save.reduced_motion);
    m.frame(
        vec![],
        Nav {
            dy: 1,
            ..Default::default()
        },
    );
    m.frame(
        vec![Event::PointerMoved(pos2(736., 530.))],
        Nav {
            dx: 2,
            ok: true,
            ..Default::default()
        },
    );
    assert_eq!((m.sel, m.save.music, m.save.fullscreen), (0, 0.65, false));
    m.frame(
        vec![],
        Nav {
            dx: -1,
            ..Default::default()
        },
    );
    assert_eq!(m.save.music, 0.6);
}

#[test]
fn holding_confirm_does_not_repeat() {
    let ctx = egui::Context::default();
    let key = egui::Key::Enter;
    for expected in [true, false, false] {
        let raw = egui::RawInput {
            events: vec![Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Default::default(),
            }],
            ..Default::default()
        };
        let mut output = ctx.run_ui(raw, |ui| {
            assert_eq!(ui.input(|i| pressed(i, key)), expected)
        });
        output.textures_delta.clear();
    }
}

#[test]
fn escape_while_holding_slider_does_not_click_through_to_main() {
    // Der linke Rand des zweiten Reglers überlappt den ersten Hauptmenüeintrag.
    let mut m = Menu::default();
    let down = button(420., 242., true);
    let up = button(420., 242., false);
    m.frame(vec![down.clone()], Nav::default());
    m.frame(
        vec![],
        Nav {
            back: true,
            ..Default::default()
        },
    );
    for (events, allowed) in [(vec![up.clone()], false), (vec![down, up], true)] {
        let raw = egui::RawInput {
            events,
            ..Default::default()
        };
        let mut output = m.ctx.run_ui(raw, |ui| {
            ui.input(|i| {
                m.state.begin_frame(i);
                assert!(i.pointer.primary_clicked());
                assert_eq!(m.state.allows_click(i), allowed);
            })
        });
        output.textures_delta.clear();
    }
}

#[test]
fn hud_page_reuses_controls_without_touching_audio() {
    let mut m = Menu::default();
    m.click(720., 71.);
    assert!(m.state.page == Page::Hud);
    m.click(756., 170.);
    assert_eq!(m.save.hud.style, HudStyle::Minimal);
    m.click(756., 170.);
    assert_eq!(m.save.hud.style, HudStyle::Classic);
    m.click(420., 242.);
    assert_eq!(m.save.hud.size, 80);
    m.click(756., 242.);
    assert_eq!(m.save.hud.size, 85);
    m.click(628., 242.);
    assert_eq!(m.save.hud.size, 120);
    m.click(524., 314.);
    assert_eq!(m.save.hud.background_opacity, 50);
    m.click(524., 386.);
    assert_eq!(m.save.hud.text_opacity, 75);
    for y in [458., 530., 602.] {
        m.click(736., y);
    }
    let hud = m.save.hud;
    assert!(!hud.minimap && !hud.messages && !hud.animations);
    assert_eq!((m.save.music, m.save.sfx), (0.6, 0.8));
    let loaded: Save = serde_json::from_slice(&serde_json::to_vec(&m.save).unwrap()).unwrap();
    assert_eq!(loaded.hud, hud);
    m.frame(
        vec![],
        Nav {
            tab: true,
            ..Default::default()
        },
    );
    assert_eq!(m.state.page, Page::Visuals);
    assert_eq!(m.sel, 0);
}

#[test]
fn hud_drag_locks_page_and_respects_limits() {
    let mut m = Menu::default();
    m.save.hud.size = 100;
    let tab = Nav {
        tab: true,
        ..Default::default()
    };
    m.frame(vec![], tab);
    m.frame(vec![button(524., 314., true)], Nav::default());
    m.frame(vec![Event::PointerMoved(pos2(-100., 71.))], tab);
    assert_eq!(m.save.hud.background_opacity, 0);
    assert!(m.state.page == Page::Hud && m.state.dirty);
    m.frame(vec![button(900., 71., false)], Nav::default());
    assert_eq!(m.save.hud.background_opacity, 100);
    assert!(m.state.held.is_none());
    m.frame(
        vec![],
        Nav {
            dy: -1,
            ..Default::default()
        },
    );
    m.frame(
        vec![],
        Nav {
            dx: -1,
            ..Default::default()
        },
    );
    assert_eq!(m.save.hud.size, 95);
    m.click(550., 71.);
    assert_eq!(m.state.page, Page::Game);
}

#[test]
fn back_button_requires_matching_release_on_both_pages() {
    let mut m = Menu::default();
    for hud in [false, true] {
        m.state.page = if hud { Page::Hud } else { Page::Game };
        assert!(!m.frame(vec![button(710., 690., true)], Nav::default()));
        assert!(!m.frame(vec![button(420., 314., false)], Nav::default()));
        assert!(!m.frame(vec![button(420., 314., true)], Nav::default()));
        assert!(!m.frame(vec![button(710., 690., false)], Nav::default()));
        assert!(m.frame(
            vec![button(710., 690., true), button(710., 690., false)],
            Nav::default()
        ));
        assert!(m.state.held.is_none());
    }
}

#[test]
fn gamepad_pages_sliders_and_back() {
    use gilrs::Button::*;
    let mut m = Menu::default();
    let nav = |b| {
        let mut n = Nav::default();
        n.pad(b);
        n
    };
    assert!(nav(Start).start);
    for b in [North, DPadDown, DPadDown, DPadLeft, DPadDown, DPadLeft] {
        assert!(!m.frame(vec![], nav(b)));
    }
    assert!(m.state.page == Page::Hud);
    assert_eq!(
        (m.save.hud.background_opacity, m.save.hud.text_opacity),
        (45, 95)
    );
    m.frame(vec![], nav(South));
    assert_eq!(m.save.hud.text_opacity, 100);
    assert!(m.frame(vec![], nav(East)));
}

#[test]
fn independent_hud_sliders_clamp_and_round() {
    let mut m = Menu::default();
    m.click(720., 71.);
    for (x, y, bg, fg) in [
        (420., 314., 0, 100),
        (420., 386., 0, 50),
        (625., 314., 100, 50),
        (524., 386., 100, 75),
        (380., 314., 95, 75),
        (756., 386., 95, 80),
    ] {
        m.click(x, y);
        assert_eq!(
            (m.save.hud.background_opacity, m.save.hud.text_opacity),
            (bg, fg)
        );
    }
    assert_eq!(m.save.hud.size, 80);
    assert_eq!((m.save.music, m.save.sfx), (0.6, 0.8));
}

#[test]
fn effects_page_cycles_with_pad_and_persists_all_four_rows() {
    use crate::save::FxLevel;
    let mut m = Menu::default();
    m.click(880., 71.);
    assert_eq!(m.state.page, Page::Visuals);
    m.click(756., 170.);
    m.click(736., 242.);
    m.click(380., 314.);
    m.click(736., 386.);
    let fx = m.save.effects;
    assert_eq!((fx.speed, fx.trails), (FxLevel::Strong, FxLevel::Subtle));
    assert!(!fx.dynamic_fov && !fx.collisions && m.state.dirty);
    m.frame(
        vec![],
        Nav {
            dy: 1,
            ..Default::default()
        },
    );
    assert_eq!(m.sel, 0);
    m.frame(
        vec![],
        Nav {
            dx: 1,
            ..Default::default()
        },
    );
    assert_eq!(m.save.effects.speed, FxLevel::Off);
    let mut n = Nav::default();
    n.pad(gilrs::Button::North);
    for page in [Page::Staging, Page::Game, Page::Hud, Page::Visuals] {
        m.frame(vec![], n);
        assert_eq!(m.state.page, page);
    }
    let fresh: Save = serde_json::from_slice(&serde_json::to_vec(&m.save).unwrap()).unwrap();
    assert_eq!(fresh.effects, m.save.effects);
    assert_eq!(fresh.hud, Save::default().hud);
}

#[test]
fn presentation_page_supports_mouse_pad_and_custom_settings() {
    let mut m = Menu::default();
    m.click(1040., 71.);
    assert_eq!(m.state.page, Page::Staging);
    m.click(756., 170.);
    assert_eq!(m.save.presentation.profile(), 1);
    let mut n = Nav::default();
    n.pad(gilrs::Button::DPadDown);
    m.frame(vec![], n);
    let mut n = Nav::default();
    n.pad(gilrs::Button::South);
    m.frame(vec![], n);
    assert_eq!(m.save.presentation.profile(), 3);
    for row in 2..7 {
        m.click(756., 170. + row as f32 * 72.);
    }
    assert_eq!(m.save.presentation.profile(), 2);
    m.click(756., 170.);
    assert_eq!(m.save.presentation.profile(), 0);
}

#[test]
fn arcade_controls_share_mouse_keyboard_pad_and_persist_safely() {
    let mut m = Menu::default();
    m.click(472., 688.);
    assert_eq!(m.state.page, Page::Arcade);
    m.click(756., 170.);
    assert_eq!(m.save.arcade.quality, MenuQuality::Compact);
    m.click(736., 242.);
    assert!(!m.save.arcade.attract);
    for value in [60, 120, 15, 30] {
        m.click(756., 314.);
        assert_eq!(m.save.arcade.delay, value);
    }
    let mut n = Nav::default();
    n.pad(gilrs::Button::West);
    m.frame(vec![], n);
    assert_eq!(m.state.page, Page::Game);
    m.frame(
        vec![Event::Key {
            key: egui::Key::M,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        }],
        Nav::default(),
    );
    assert_eq!(m.state.page, Page::Arcade);
    m.frame(
        vec![],
        Nav {
            dx: 1,
            ..Default::default()
        },
    );
    assert_eq!(m.save.arcade.quality, MenuQuality::Minimal);
    let saved: Save = serde_json::from_slice(&serde_json::to_vec(&m.save).unwrap()).unwrap();
    assert_eq!(saved.arcade, m.save.arcade);
    assert_eq!(saved.presentation, Save::default().presentation);
    assert_eq!(saved.quality, Save::default().quality);
}
