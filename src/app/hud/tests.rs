use super::*;
use crate::{
    save::{HudSettings, Save},
    sim::{Entry, State},
    track,
};
use std::sync::Arc;

pub(super) fn race(mode: Mode, count: usize) -> Race {
    let humans = if mode == Mode::Duel { 2 } else { 1 };
    let grid: Vec<_> = (0..count)
        .map(|i| Entry {
            craft: if i < humans { 0 } else { i },
            human: (i < humans).then_some(i),
            skill: 0.5,
            tune: 0.5,
        })
        .collect();
    Race::new(Arc::new(track::track(0)), mode, 3, 0, &grid, 17)
}

#[test]
fn old_partial_and_out_of_range_settings() {
    let old: Save = serde_json::from_str(
        r#"{"music":0.41,"reduced_motion":true,"records":{"Test":{"lap":61.0}}}"#,
    )
    .unwrap();
    assert_eq!(old.hud, HudSettings::default());
    assert_eq!(old.hud.style, HudStyle::Modern);
    assert!(old.reduced_motion);
    assert_eq!(old.records["Test"].lap, Some(61.0));
    let saved: Save =
        serde_json::from_str(r#"{"hud":{"style":"future","size":12,"opacity":230}}"#).unwrap();
    assert_eq!(saved.hud.size, 80);
    assert_eq!(saved.hud.background_opacity, 100);
    assert_eq!(saved.hud.style, HudStyle::Modern);
    assert!(saved.hud.messages);
}

#[test]
fn boost_threshold_and_drift_are_independent() {
    let mut r = race(Mode::Single, 1);
    let s = &mut r.ships[0];
    assert_eq!(boost(s), Boost::Locked);
    s.lap = 2;
    s.energy = BOOST_COST + 1.;
    s.drift = 0.4;
    assert_eq!(boost(s), Boost::Low);
    s.energy += 0.01;
    assert_eq!(boost(s), Boost::Ready);
    s.boost_t = 0.2;
    s.energy = 2.;
    assert_eq!(boost(s), Boost::Active);
    s.finish = Some(58.);
    assert_eq!(boost(s), Boost::Off);
    s.finish = None;
    s.state = State::Out;
    assert_eq!(boost(s), Boost::Off);
}

#[test]
fn speed_scale_and_energy_changes_are_visual_only() {
    let mut r = race(Mode::Single, 1);
    let s = &mut r.ships[0];
    s.vs = 240.;
    s.vx = 180.;
    let mut player = Player::default();
    player.update(s, Mode::Single, 1.);
    assert_eq!(s.kmh().round(), 1080.);
    let base = speed_fraction(s);
    s.tune = 1.;
    assert!(speed_fraction(s) < base);
    s.energy = 72.;
    s.vs = 560.;
    player.update(s, Mode::Single, 1.016);
    assert_eq!(speed_fraction(s), 1.);
    assert!(player.speed < 1. && player.energy_delta < 0.);
    s.energy = 80.;
    player.update(s, Mode::Single, 1.032);
    assert!(player.energy_delta > 0.);
    assert_eq!((s.energy, s.vs, s.vx), (80., 560., 180.));
}

#[test]
fn only_valid_lap_times_are_used() {
    let mut r = race(Mode::Time, 1);
    let s = &mut r.ships[0];
    assert_eq!(lap_time(s, 3.), None);
    s.lap_start = 30.25;
    assert_eq!(lap_time(s, 33.5), Some(3.25));
    s.finish = Some(33.5);
    assert_eq!(lap_time(s, 100.), None);
    assert!(s.laps.is_empty());
}

#[test]
fn ghost_delta_interpolates_first_crossing_without_extrapolation() {
    let g = [90., 100., 100., 80., 120.].map(|p| [p, 0., 0., 0.]);
    let index = Reference::from_samples(&g);
    for (p, frame) in [(90., 0.), (95., 0.5), (100., 1.), (110., 3.75), (120., 4.)] {
        assert!(index.delta(&g, p, frame / 30.).unwrap().abs() < 1e-6);
    }
    assert!(index.delta(&g, 95., 0.).unwrap() < 0.);
    assert!(index.delta(&g, 95., 0.2).unwrap() > 0.);
    for p in [89., 121., f32::NAN] {
        assert!(index.delta(&g, p, 0.).is_none());
    }
    assert!(index.delta(&g, 100., -1.).is_none());
    assert!(Reference::default().delta(&[], 90., 0.).is_none());
}

#[test]
fn alerts_have_hysteresis_priority_and_independent_cooldowns() {
    let mut r = race(Mode::Duel, 30);
    let mut pilots = [Player::default(), Player::default()];
    for (i, p) in pilots.iter_mut().enumerate() {
        p.update(&r.ships[i], Mode::Duel, 4.);
    }
    let s = &mut r.ships[0];
    s.drift = 0.4;
    assert_eq!(pilots[0].update(s, Mode::Duel, 4.1), None);
    s.drift = 0.41;
    s.energy = 24.;
    assert_eq!(pilots[0].update(s, Mode::Duel, 4.2), Some(Alert::Critical));
    for e in [25., 24., 26., 24.] {
        s.energy = e;
        assert_eq!(pilots[0].update(s, Mode::Duel, 5.), None);
    }
    let s = &mut r.ships[1];
    s.drift = 0.41;
    assert_eq!(pilots[1].update(s, Mode::Duel, 4.2), Some(Alert::Drift));
    assert_eq!(pilots[1].update(s, Mode::Duel, 9.), None);
    let alert = Note {
        text: "Test".into(),
        sub: String::new(),
        t: 0.1,
        col: RED,
        priority: 4,
    };
    assert!(!accept(Some(&alert), 1));
    assert!(accept(Some(&alert), 5));
}

#[test]
fn position_jitter_and_noncompetitive_modes_stay_quiet() {
    let mut r = race(Mode::Single, 30);
    let s = &mut r.ships[0];
    for mode in [Mode::Single, Mode::Time, Mode::Knockout] {
        let mut p = Player::default();
        for (t, place) in [
            (3., 5),
            (3.1, 2),
            (3.2, 6),
            (3.25, 4),
            (3.5, 5),
            (4.5, 5),
            (4.6, 2),
        ] {
            s.place = place;
            assert_eq!(p.update(s, mode, t), None);
        }
        assert_eq!(
            p.update(s, mode, 5.6),
            (mode == Mode::Single).then_some(Alert::Places(3))
        );
        s.place = 8;
        assert_eq!(p.update(s, mode, 5.7), None);
        assert_eq!(p.update(s, mode, 6.8), None);
    }
}

#[test]
fn labels_and_speed_fit_each_viewport_with_identical_craft() {
    let ctx = egui::Context::default();
    fonts(&ctx);
    let mut r = race(Mode::Duel, 30);
    r.time = 52.;
    for (i, s) in r.ships[..2].iter_mut().enumerate() {
        s.vs = if i == 0 { 300. } else { 200. };
        s.lap = 2;
        s.laps.push(30.);
        s.lap_start = 31.;
        s.place = i + 12;
        s.energy = if i == 0 { 12. } else { 91. };
    }
    for (w, h) in [
        (900., 560.),
        (1280., 720.),
        (1920., 1080.),
        (2560., 1440.),
        (3440., 1440.),
    ] {
        for size in [80, 100, 120] {
            for split in [true, false] {
                let full = Rect::from_min_size(Pos2::ZERO, vec2(w, h));
                let mut out = ctx.run_ui(
                    egui::RawInput {
                        screen_rect: Some(full),
                        ..Default::default()
                    },
                    |ui| {
                        for i in 0..if split { 2 } else { 1 } {
                            let frame = if split {
                                Rect::from_min_size(
                                    pos2(0., i as f32 * h / 2.),
                                    vec2(w, h / 2. - 1.),
                                )
                            } else {
                                full
                            };
                            let d = Layout::new(frame, split, size);
                            let painter = ui
                                .ctx()
                                .layer_painter(egui::LayerId::background())
                                .with_clip_rect(frame);
                            let k = Ink {
                                p: &painter,
                                k: d.z,
                            };
                            let panel = Panel {
                                k: &k,
                                labels: Labels {
                                    ink: &k,
                                    opacity: 1.,
                                },
                                background: 0.5,
                                dim: d,
                                minimal: false,
                                animated: true,
                                drift_kick: false,
                            };
                            let state = Player::default();
                            let s = &r.ships[i];
                            panel.standing(&r, s, &state, i, None);
                            panel.timing(&r, s);
                            panel.speed(&r, s, &state);
                            panel.power(&r, s, &state);
                            panel.rear(&r, s);
                            let rect = panel.map_box();
                            assert!(frame.contains_rect(rect));
                        }
                    },
                );
                out.textures_delta.clear();
                let mut found = [false; 2];
                for item in out.shapes {
                    if let egui::Shape::Text(t) = item.shape {
                        let rect = t.visual_bounding_rect();
                        assert!(
                            item.clip_rect.expand(1.).contains_rect(rect),
                            "{:?} {rect:?}",
                            t.galley.text()
                        );
                        let i = usize::from(split && rect.center().y >= h * 0.5);
                        found[i] |= t.galley.text() == ["1.080", "720"][i];
                        assert_ne!(t.galley.text(), ["720", "1.080"][i]);
                    }
                }
                assert!(found[0] && (!split || found[1]));
            }
        }
    }
}

#[test]
fn opacity_layers_keep_gauges_and_scale_only_letters() {
    let ctx = egui::Context::default();
    fonts(&ctx);
    let r = race(Mode::Single, 1);
    let mut player = Player::default();
    player.update(&r.ships[0], r.mode, r.time);
    let full = Rect::from_min_size(Pos2::ZERO, vec2(1280., 720.));
    let render = |background, opacity| {
        let mut out = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(full),
                ..Default::default()
            },
            |ui| {
                let p = ui.ctx().layer_painter(egui::LayerId::background());
                let k = Ink { p: &p, k: 0.8 };
                let panel = Panel {
                    k: &k,
                    labels: Labels { ink: &k, opacity },
                    background,
                    dim: Layout::new(full, false, 80),
                    minimal: false,
                    animated: true,
                    drift_kick: false,
                };
                panel.power(&r, &r.ships[0], &player);
                panel.speed(&r, &r.ships[0], &player);
                panel.map_box();
            },
        );
        out.textures_delta.clear();
        let mut text = Vec::new();
        let mut graphics = Vec::new();
        let mut segments = 0;
        for s in out.shapes {
            match s.shape {
                egui::Shape::Text(t) => {
                    assert_eq!(t.opacity_factor, opacity);
                    text.push(t.galley.text().to_owned());
                }
                egui::Shape::Path(p) => graphics.push(p.fill),
                egui::Shape::Mesh(m) => segments += m.indices.len() / 6,
                _ => {}
            }
        }
        assert!(text.iter().any(|s| s == "ENERGIE"));
        assert!(graphics.contains(&MINT));
        assert_eq!(segments, 22);
        (text, graphics)
    };
    let clear = render(0., 1.);
    assert_eq!(clear, render(0., 0.5));
    let opaque = render(1., 1.);
    assert_eq!(clear.0, opaque.0);
    assert!(opaque.1.len() > clear.1.len());
}

#[test]
fn ready_note_ends_with_the_drift_without_clearing_other_messages() {
    let mut r = race(Mode::Single, 1);
    let s = &mut r.ships[0];
    let make = |text: &str| {
        Some(Note {
            text: text.into(),
            sub: String::new(),
            t: 0.1,
            col: GOLD,
            priority: 2,
        })
    };
    let mut note = make(DRIFT_HINT);
    s.drift = 0.43;
    expire_drift_hint(&mut note, s);
    assert!(note.is_some());
    s.drift = 0.;
    s.kick_t = 0.56;
    expire_drift_hint(&mut note, s);
    assert!(note.is_none());
    let mut other = make("Energie kritisch");
    expire_drift_hint(&mut other, s);
    assert!(other.is_some());
}
