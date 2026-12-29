use super::*;
use egui::{PointerButton, RawInput};

fn frame(now: f64) -> InputFrame {
    InputFrame {
        focused: true,
        now,
        ..Default::default()
    }
}
fn key(key: Key, pressed: bool, repeat: bool) -> UiEvent {
    UiEvent::Key {
        key,
        physical_key: Some(key),
        pressed,
        repeat,
        modifiers: Default::default(),
    }
}
fn window() -> Rect {
    Rect::from_min_size(Pos2::ZERO, vec2(1280., 800.))
}
fn mouse(j: usize, pressed: bool) -> UiEvent {
    UiEvent::PointerButton {
        pos: paint::row(window(), j).center(),
        button: PointerButton::Primary,
        pressed,
        modifiers: Default::default(),
    }
}
fn read(ctx: &egui::Context, a: &mut Arcade, events: Vec<UiEvent>, focused: bool) -> InputFrame {
    let mut f = InputFrame::default();
    let mut out = ctx.run_ui(
        RawInput {
            focused,
            events,
            screen_rect: Some(window()),
            ..Default::default()
        },
        |ui| {
            f = ui.input(|i| a.gate.read(i, window(), false, false, false));
        },
    );
    out.textures_delta.clear();
    f
}
fn browser() -> course::Browser {
    course::Browser::new((0..TRACKS.len()).map(track::track).collect())
}
#[test]
fn title_responds_once_and_back_resets_the_clock() {
    let ctx = egui::Context::default();
    let mut a = Arcade::new(1);
    let mut sel = 3;
    assert!(!a.main && a.demo.is_none() && a.idle == 0.);
    let f = read(&ctx, &mut a, vec![key(Key::Enter, true, false)], true);
    let confirm = Nav {
        ok: true,
        ..Default::default()
    };
    assert!(matches!(
        a.intent(Screen::Title, &f, confirm, &mut sel),
        Some(Screen::Main)
    ));
    a.enter(Screen::Main, sel);
    let f = read(&ctx, &mut a, vec![key(Key::Enter, true, true)], true);
    assert!(!f.edge && f.held);
    assert!(
        a.intent(Screen::Main, &f, Nav::default(), &mut sel)
            .is_none()
    );
    assert!(a.activate.is_none());
    let mut n = Nav::default();
    n.pad(gilrs::Button::East);
    assert!(matches!(
        a.intent(Screen::Main, &frame(30.), n, &mut sel),
        Some(Screen::Title)
    ));
    a.enter(Screen::Title, sel);
    assert_eq!((sel, a.idle, a.last), (3, 0., None));
}
#[test]
fn title_press_cannot_click_a_menu_row_on_release() {
    let ctx = egui::Context::default();
    let mut a = Arcade::new(2);
    let mut sel = 0;
    let down = read(&ctx, &mut a, vec![mouse(8, true)], true);
    assert!(matches!(
        a.intent(Screen::Title, &down, Nav::default(), &mut sel),
        Some(Screen::Main)
    ));
    a.enter(Screen::Main, 0);
    let up = read(&ctx, &mut a, vec![mouse(8, false)], true);
    assert!(up.click.is_none());
    let drag = read(&ctx, &mut a, vec![mouse(1, true), mouse(8, false)], true);
    assert!(drag.click.is_none());
    for j in 0..ITEMS.len() {
        let hit = read(&ctx, &mut a, vec![mouse(j, true), mouse(j, false)], true);
        assert_eq!(hit.click, Some(j));
        a.intent(Screen::Main, &hit, Nav::default(), &mut sel);
        assert_eq!(sel, j);
        match (j, a.activate.take().unwrap()) {
            (0..=4, Play(m)) => assert_eq!(
                m,
                [
                    Mode::Cup,
                    Mode::Single,
                    Mode::Time,
                    Mode::Knockout,
                    Mode::Duel
                ][j]
            ),
            (5, Open(Screen::Online))
            | (6, Open(Screen::Records))
            | (7, Open(Screen::Options))
            | (8, Open(Screen::Help))
            | (9, Quit) => (),
            _ => panic!("falsche Aktion für {j}"),
        }
    }
}
#[test]
fn focus_loss_drops_capture_aborts_demo_and_eats_activation_click() {
    let ctx = egui::Context::default();
    let mut a = Arcade::new(1);
    read(&ctx, &mut a, vec![mouse(1, true)], true);
    a.demo = Some(demo::Demo::new(
        Arc::new(track::track(0)),
        &mut a.rng,
        false,
    ));
    let lost = read(&ctx, &mut a, vec![UiEvent::WindowFocused(false)], false);
    a.intent(Screen::Title, &lost, Nav::default(), &mut 0);
    assert!(a.demo.is_none() && a.discard && a.gate.captured.is_none());
    let restored = read(
        &ctx,
        &mut a,
        vec![mouse(1, false), key(Key::V, true, false)],
        true,
    );
    assert!(
        a.intent(Screen::Title, &restored, Nav::default(), &mut 0)
            .is_none()
    );
    assert!(restored.click.is_none() && !restored.focused);
    let neutral = read(&ctx, &mut a, vec![key(Key::V, false, false)], true);
    assert!(!neutral.edge && neutral.focused);
}
#[test]
fn pad_start_and_navigation_do_not_activate_twice() {
    let mut a = Arcade::new(3);
    let mut sel = 0;
    let mut n = Nav::default();
    n.pad(gilrs::Button::Start);
    assert!(matches!(
        a.intent(
            Screen::Title,
            &InputFrame {
                edge: true,
                ..frame(0.)
            },
            n,
            &mut sel
        ),
        Some(Screen::Main)
    ));
    assert!(a.activate.is_none());
    for (button, expected) in [(gilrs::Button::DPadUp, 9), (gilrs::Button::DPadDown, 0)] {
        let mut n = Nav::default();
        n.pad(button);
        a.intent(Screen::Main, &frame(1.), n, &mut sel);
        assert_eq!(sel, expected);
    }
    let mut n = Nav::default();
    n.pad(gilrs::Button::South);
    a.intent(Screen::Main, &frame(1.1), n, &mut sel);
    assert!(matches!(a.activate.take(), Some(Play(Mode::Cup))));
}
#[test]
fn all_delays_and_disabled_mode_are_exclusive_to_idle_title() {
    for delay in crate::save::DELAYS {
        let mut a = Arcade::new(9);
        let mut cfg = ArcadeSettings {
            delay,
            ..Default::default()
        };
        let mut sel = 0;
        for t in [10., 10. + delay as f64 - 0.01] {
            a.intent(Screen::Title, &frame(t), Nav::default(), &mut sel);
            assert!(!a.due(Screen::Title, cfg));
        }
        a.intent(
            Screen::Title,
            &frame(10. + delay as f64),
            Nav::default(),
            &mut sel,
        );
        assert!(a.due(Screen::Title, cfg));
        for s in [
            Screen::Main,
            Screen::Craft,
            Screen::Tune,
            Screen::Course,
            Screen::Setup,
            Screen::Race,
            Screen::Results,
            Screen::Records,
            Screen::Options,
            Screen::Help,
        ] {
            assert!(!a.due(s, cfg));
        }
        cfg.attract = false;
        assert!(!a.due(Screen::Title, cfg));
        for f in [
            InputFrame {
                held: true,
                ..frame(152.)
            },
            InputFrame {
                moved: true,
                ..frame(257.)
            },
        ] {
            a.intent(Screen::Title, &f, Nav::default(), &mut sel);
            assert_eq!(a.idle, 0.);
        }
    }
}
#[test]
fn quick_scrolling_defers_only_the_backdrop() {
    let mut a = Arcade::new(8);
    let mut sel = 0;
    let n = Nav {
        dy: 1,
        ..Default::default()
    };
    for i in 1..=1002 {
        a.intent(Screen::Main, &frame(i as f64 * 0.02), n, &mut sel);
        assert_eq!(sel, i % ITEMS.len());
        a.reel.tick(ITEMS[sel].shot, 0.02, false);
        assert_eq!(a.reel.live, Hero);
    }
    for _ in 0..35 {
        a.reel.tick(ITEMS[sel].shot, 0.02, false);
    }
    assert_eq!(a.reel.live, Solo);
    assert_eq!(a.reel.visibility, 1.);
    assert!(a.demo.is_none() && !a.preview.busy());
}
#[test]
fn scenes_follow_selection_without_mutating_the_race_or_graphics_options() {
    let b = browser();
    let nozzles = vec![vec![]; 30];
    let mut a = Arcade::new(2);
    a.main = true;
    let mut save = Save::default();
    for quality in MenuQuality::ALL {
        save.arcade.quality = quality;
        for j in 0..ITEMS.len() {
            a.preview.active = Some(a.route);
            a.reel = Transition::new(ITEMS[j].shot);
            let mut sc = Scene {
                quality: save.quality,
                ..Default::default()
            };
            a.scene(&mut sc, [1280, 720], &b, &nozzles, &save);
            if quality == MenuQuality::Minimal {
                assert!(sc.views.is_empty() && sc.ships.is_empty());
                continue;
            }
            assert_eq!(sc.views.len(), 1);
            let n = sc.ships.len();
            match j {
                0 => assert!(n >= 8),
                1 => assert!(n >= 3),
                2 => assert_eq!(n, 1),
                3 => assert!(n >= 4),
                4 => assert_eq!(n, 2),
                7 => assert!(sc.showroom),
                9 => assert_eq!(n, 0),
                _ => (),
            }
            assert!(sc.views[0].cam.is_finite() && sc.views[0].up.is_normalized());
            assert_eq!(
                sc.quality,
                if quality == MenuQuality::Compact {
                    1
                } else {
                    2
                }
            );
            assert_eq!(save.quality, 2);
        }
    }
    save.arcade.quality = MenuQuality::Full;
    save.reduced_motion = true;
    for _ in 0..300 {
        assert!(a.tick(Screen::Main, 0, 0.1, &save, &b).is_none());
    }
    assert!(
        a.preview.active.is_none() && !a.preview.busy() && a.clock == 0. && a.reel.seconds == 0.
    );
}
#[test]
fn broken_preview_falls_back_and_never_arms_a_phantom_race() {
    let b = browser();
    let mut a = Arcade::new(1);
    let save = Save::default();
    a.preview.failed = Some(a.route);
    let mut sc = Scene::default();
    a.scene(&mut sc, [1280, 720], &b, &[], &save);
    assert!(sc.views.is_empty());
    a.idle = 30.;
    assert!(a.tick(Screen::Title, 0, 0.1, &save, &b).is_none());
    assert!(a.demo.is_none() && a.idle == 0.);
}
#[test]
fn multiple_attract_cycles_release_track_and_keep_progress_and_selection() {
    let b = browser();
    let mut a = Arcade::new(77);
    let save:Save=serde_json::from_str(r#"{"craft":[3,6],"tune":[0.25,0.75],"cups":{"Kiesel-Cup":2},"records":{"Weite See II":{"race":95,"lap":33,"ghost":[[1,2,3,4],[5,6,7,8]],"ghost_craft":16,"time_trial":94}}}"#).unwrap();
    let bytes = serde_json::to_vec(&save).unwrap();
    let mut previous = Vec::new();
    let mut sel = 4;
    for cycle in 0..6 {
        let route = a.route;
        let before = Arc::strong_count(b.track(route));
        a.preview.active = Some(route);
        a.idle = 30.;
        a.last = Some(0.);
        assert!(a.tick(Screen::Title, sel, 0.016, &save, &b).is_none());
        let d = a.demo.as_ref().unwrap();
        assert_eq!(d.race.ships.len(), CRAFTS.len());
        assert!(d.race.ships.iter().all(|s| s.human.is_none()));
        let field = d.race.ships.iter().map(|s| s.craft).collect::<Vec<_>>();
        assert_ne!(field, previous);
        previous = field;
        let limit = if cycle % 2 == 0 { 180 } else { 12 };
        for j in 1..=limit {
            let f = InputFrame {
                edge: j == limit && limit < 180,
                ..frame(j as f64 * 0.25)
            };
            assert!(
                a.intent(
                    Screen::Title,
                    &f,
                    Nav {
                        ok: f.edge,
                        ..Default::default()
                    },
                    &mut sel
                )
                .is_none()
            );
            if j < limit {
                assert!(a.demo.is_some());
            }
        }
        assert!(a.demo.is_none() && a.activate.is_none() && a.discard);
        assert_eq!(Arc::strong_count(b.track(route)), before);
        assert_ne!(a.route, route);
        assert_eq!(a.idle, 0.);
        assert_eq!(sel, 4);
        assert_eq!(serde_json::to_vec(&save).unwrap(), bytes);
    }
}
#[test]
fn layouts_fit_minimum_four_three_wide_and_ultrawide() {
    for (w, h) in [
        (900., 560.),
        (1024., 768.),
        (1280., 800.),
        (1920., 1080.),
        (2560., 1080.),
        (3840., 2160.),
    ] {
        let full = Rect::from_min_size(pos2(7., 8.), vec2(w, h));
        for j in 0..ITEMS.len() {
            let r = paint::row(full, j);
            assert!(full.contains_rect(r) && skew_contains(r, r.center()));
            if j > 0 {
                assert!(!paint::row(full, j - 1).intersects(r));
            }
        }
    }
}
#[test]
fn old_save_and_invalid_delay_have_safe_defaults() {
    let old: Save = serde_json::from_str(r#"{"quality":1,"music":0.4,"craft":[5,8]}"#).unwrap();
    assert_eq!(old.arcade, ArcadeSettings::default());
    assert_eq!((old.quality, old.music, old.craft), (1, 0.4, [5, 8]));
    for n in [-1, 0, 1, 29, 150, 99999] {
        let s: Save =
            serde_json::from_value(serde_json::json!({"arcade":{"delay":n,"attract":false}}))
                .unwrap();
        assert_eq!(s.arcade.delay, 30);
        assert!(!s.arcade.attract);
    }
}

#[test]
fn still_profiles_start_their_own_demo_and_return_to_zero_views() {
    let b = browser();
    for reduced in [true, false] {
        let mut save = Save::default();
        save.reduced_motion = reduced;
        if !reduced {
            save.arcade.quality = MenuQuality::Minimal;
        }
        let mut a = Arcade::new(7);
        a.preview.active = Some(a.route);
        a.idle = 30.;
        a.tick(Screen::Title, 0, 0.1, &save, &b);
        assert!(a.demo.is_some());
        let mut sc = Scene {
            quality: 2,
            ..Default::default()
        };
        a.scene(&mut sc, [900, 560], &b, &vec![vec![]; 30], &save);
        assert_eq!((sc.views.len(), sc.quality), (1, 0));
        a.intent(
            Screen::Title,
            &InputFrame {
                edge: true,
                ..frame(1.)
            },
            Nav::default(),
            &mut 0,
        );
        let mut sc = Scene::default();
        a.scene(&mut sc, [900, 560], &b, &[], &save);
        assert!(sc.views.is_empty() && sc.ships.is_empty() && a.discard);
    }
}

#[test]
fn grid_camera_moves_but_craft_keep_their_slots_in_both_profiles() {
    let b = browser();
    let mut a = Arcade::new(8);
    a.enter(Screen::Main, 0);
    a.reel = Transition::new(Grid);
    a.preview.active = Some(a.route);
    let nozzles = vec![vec![]; 30];
    for q in [MenuQuality::Full, MenuQuality::Compact] {
        let mut save = Save::default();
        save.arcade.quality = q;
        let mut frames = [Scene::default(), Scene::default()];
        for (i, t) in [0., 8.].into_iter().enumerate() {
            a.reel.seconds = t;
            a.scene(&mut frames[i], [1280, 720], &b, &nozzles, &save);
        }
        let [one, two] = frames;
        assert_ne!(one.views[0].cam, two.views[0].cam);
        for (before, after) in one.ships.iter().zip(&two.ships) {
            assert_eq!(before.craft, after.craft);
            assert!(before.model.w_axis.distance(after.model.w_axis) < 0.13);
        }
    }
}
