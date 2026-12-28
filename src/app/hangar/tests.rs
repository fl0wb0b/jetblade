use super::*;
use egui::{Event, Modifiers, PointerButton};

fn layout(duel: bool, tuning: bool) -> Layout {
    Layout::new(
        Rect::from_min_size(Pos2::ZERO, vec2(1280., 720.)),
        duel,
        tuning,
    )
}

#[test]
fn roster_and_embedded_images_are_one_to_one() {
    let roster = [
        ("Ivy Brandt", "White Heron"),
        ("Viktor Kane", "Steel Shark"),
        ("Suna Reyes", "Dawn Manta"),
        ("Jax Quinn", "Jade Viper"),
        ("Baran Volk", "Burning Comet"),
        ("Mara Frost", "Arctic Trident"),
        ("Theo Lark", "Neon Mantis"),
        ("Greta Stone", "Heavy Rhino"),
        ("Aino Vale", "Polar Ghost"),
        ("Doc Riley", "Desert Cobra"),
        ("Zoya Marsh", "Silver Halo"),
        ("Nico Thorne", "Night Scorpion"),
        ("Vera Crow", "Black Raven"),
        ("Boss Okoro", "Iron Mammoth"),
        ("Rui Mori", "Crimson Moth"),
        ("Lou & Lee", "Twin Lynx"),
        ("Otto Rusk", "Copper Saturn"),
        ("Cara Bishop", "Yellow Hornet"),
        ("Joon Seo", "Blue Marlin"),
        ("Mack Dolan", "Grand Bison"),
        ("Noor Shade", "Silent Puma"),
        ("Rhea Lund", "Red Jackal"),
        ("Sol Aurel", "Golden Eclipse"),
        ("Captain Moss", "Deep Kraken"),
        ("Ximena Rook", "Toxic Gecko"),
        ("Rocko Dane", "Storm Coyote"),
        ("Yara Dune", "Sand Condor"),
        ("Florin Slate", "Midnight Owl"),
        ("Hedda Grim", "Green Titan"),
        ("Unbekannt", "Final Omen"),
    ];
    let mut distinct = std::collections::HashSet::new();
    for (i, c) in CRAFTS.iter().enumerate() {
        assert_eq!(c.no as usize, i + 1);
        assert_eq!(roster[i], (c.pilot, c.name));
        let pair = portraits::public(c.no).unwrap();
        assert!(distinct.insert(pair[0]));
        for (bytes, side) in pair.iter().zip([512, 128]) {
            assert!(portraits::decode(bytes, side).is_some());
        }
    }
    assert!(portraits::public(0).is_none());
    assert!(portraits::public(31).is_none());
}

#[test]
fn originals_present_and_reserved_image_outside_public_set() {
    let read = |path: String| {
        image::open(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("assets/pilots")
                .join(path),
        )
        .unwrap()
        .into_rgb8()
    };
    for i in 1..=30 {
        let im = read(format!("Pilot_{i:02}.png"));
        assert_eq!(im.dimensions(), (1024, 1024));
        // Der öffentliche Checkout enthält nur die 30 freigegebenen Originale.
        // Beide eingebetteten Größen müssen exakt aus der richtigen PNG stammen.
        for (index, side) in [512, 128].into_iter().enumerate() {
            let small =
                image::imageops::resize(&im, side, side, image::imageops::FilterType::Triangle);
            let mut expected = Vec::new();
            image::codecs::jpeg::JpegEncoder::new_with_quality(&mut expected, 96)
                .encode_image(&small)
                .unwrap();
            assert!(
                portraits::public(i).unwrap()[index] == expected,
                "Pilot {i}, {side} px"
            );
        }
    }
    // Bei lokal vorhandener Reserve zusätzlich den ursprünglichen Negativtest ausführen.
    let reserve = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("assets/pilots/reserved/Pilot_30_2.png");
    if !reserve.try_exists().unwrap() {
        return;
    }
    let helmet = read("Pilot_30.png".into());
    let future = read("reserved/Pilot_30_2.png".into());
    assert_eq!(future.dimensions(), (1024, 1024));
    let live = portraits::decode(portraits::public(30).unwrap()[0], 512).unwrap();
    let distance = |src: &image::RgbImage| {
        let small = image::imageops::resize(src, 512, 512, image::imageops::FilterType::Triangle);
        live.pixels()
            .iter()
            .zip(small.pixels())
            .map(|(p, q)| {
                [p.r(), p.g(), p.b()]
                    .into_iter()
                    .zip(q.0)
                    .map(|(a, b)| a.abs_diff(b) as u64)
                    .sum::<u64>()
            })
            .sum::<u64>()
    };
    assert!(distance(&helmet) * 3 < distance(&future));
}

#[test]
fn bad_image_is_a_placeholder() {
    for bytes in [
        &[][..],
        b"bad jpeg",
        &portraits::public(1).unwrap()[0][..18],
    ] {
        assert!(portraits::decode(bytes, 512).is_none());
    }
    assert!(portraits::decode(portraits::public(1).unwrap()[1], 512).is_none());
}

#[test]
fn grades_and_extremes() {
    assert_eq!(performance::normalize(0., [0., 0.]), 0.5);
    assert_eq!(performance::normalize(-1., [0., 1.]), 0.);
    assert_eq!(performance::normalize(2., [0., 1.]), 1.);
    assert_eq!(performance::normalize(f32::NAN, [0., 1.]), 0.5);
    for (v, g) in [
        (0., "E"),
        (0.2, "D"),
        (0.4, "C"),
        (0.6, "B"),
        (0.8, "A"),
        (1., "A"),
    ] {
        assert_eq!(Craft::grade(v), g);
    }
    let heavy = &CRAFTS[7];
    let light = &CRAFTS[24];
    assert_eq!(sheet(heavy, 0.).bars[0], 0.);
    assert_eq!(sheet(light, 1.).bars[0], 1.);
    assert_eq!(sheet(heavy, 1.).bars[1], 0.);
    assert_eq!(sheet(light, 0.).bars[1], 1.);
}

#[test]
fn all_tunes_match_unmodified_drive_and_only_change_two_rows() {
    for c in &CRAFTS {
        let mut last: Option<[f32; 2]> = None;
        for i in 0..=100 {
            let t = i as f32 / 100.;
            let s = sheet(c, t);
            assert_eq!(s, sheet(c, t));
            assert!(s.bars.iter().all(|v| (0.0..=1.0).contains(v)));
            let mass = c.weight as f64 - 1300.;
            let top = (252. + 26. * t as f64 - mass * 0.002) * 3.6;
            let acc = 0.62 - 0.26 * t as f64 - 0.00006 * mass;
            assert!((s.values[0] as f64 - top).abs() < 0.0003);
            assert!((s.values[1] as f64 - acc).abs() < 0.000001);
            assert_eq!(s.bars[2..], [c.boost, c.grip, c.armor]);
            if let Some([v, a]) = last {
                assert!(s.bars[0] > v && s.bars[1] < a);
            }
            last = Some([s.bars[0], s.bars[1]]);
        }
    }
    assert_eq!(
        sheet(&CRAFTS[0], 0.5).bars[2],
        sheet(&CRAFTS[15], 0.5).bars[2]
    );
}

#[test]
fn grid_wraps_both_axes_and_fast_input_replaces_the_transition() {
    assert_eq!(input::moved(0, -1, 0), 9);
    assert_eq!(input::moved(0, 0, -1), 20);
    assert_eq!(input::moved(29, 1, 1), 0);
    let mut a = Animation::default();
    for _ in 0..30 {
        for (id, c) in CRAFTS.iter().enumerate() {
            let mut cursor = 0;
            for _ in 0..id % 10 {
                cursor = input::moved(cursor, 1, 0);
            }
            for _ in 0..id / 10 {
                cursor = input::moved(cursor, 0, 1);
            }
            assert_eq!(id, cursor);
            a.update(id, sheet(c, FACTORY).bars, 0.008, false);
            assert_eq!(a.last, Some(id));
        }
    }
    let bars = sheet(&CRAFTS[29], FACTORY).bars;
    a.update(29, bars, 0.16, false);
    assert_eq!(a.bars, bars);
    assert_eq!(a.previous, None);
    a.update(0, [0.; N], 0.01, true);
    assert_eq!(a.blend, 1.);
}

#[test]
fn duel_locks_separately_and_allows_identical_ships() {
    let mut ui = Hangar::default();
    let mut s = Save::default();
    let grid = layout(true, false);
    let setup = layout(true, true);
    ui.keys[0].nav.ok = true;
    ui.keys[1].nav.dy = -1;
    assert!(ui.apply(grid, &mut s).is_none());
    assert_eq!(s.craft, [0, 0]);
    assert_eq!(ui.ready, [true, false]);
    ui.keys[0].nav.dx = 1;
    ui.keys[1].nav = Nav {
        ok: true,
        ..Default::default()
    };
    assert!(ui.apply(grid, &mut s) == Some(Screen::Tune));
    assert_eq!(s.craft, [0, 0]);
    ui.enter(false);
    ui.keys[0].nav.dx = 1;
    ui.keys[1].nav.dx = -1;
    ui.keys[1].nav.ok = true;
    assert!(ui.apply(setup, &mut s).is_none());
    assert_eq!(s.tune, [0.75, 0.25]);
    ui.keys[0].reset = true;
    ui.keys[1].reset = true;
    ui.apply(setup, &mut s);
    assert_eq!(s.tune, [FACTORY, 0.25]);
    ui.keys = Default::default();
    ui.keys[1].nav.back = true;
    assert!(ui.apply(setup, &mut s).is_none());
    assert!(ui.apply(setup, &mut s) == Some(Screen::Craft));
    ui.enter(false);
    ui.keys[1].pick = Some(29);
    for key in &mut ui.keys {
        key.nav.ok = true;
    }
    assert!(ui.apply(grid, &mut s) == Some(Screen::Tune));
    ui.enter(false);
    for key in &mut ui.keys {
        key.nav.ok = true;
    }
    assert!(ui.apply(setup, &mut s) == Some(Screen::Course));
    assert_eq!(s.craft, [0, 29]);
    assert_eq!(s.tune, [0.5, 0.25]);
}

#[test]
fn devices_follow_race_order_and_pad_uses_existing_nav() {
    use gilrs::Button::*;
    assert_eq!(input::player(true, 0, 0), None);
    assert_eq!(input::player(false, 1, 0), Some(0));
    assert_eq!(input::player(true, 1, 0), Some(1));
    assert_eq!(input::player(true, 2, 0), Some(0));
    assert_eq!(input::player(true, 2, 1), Some(1));
    assert_eq!(input::player(true, 3, 2), None);
    let mut key = Control::default();
    for b in [DPadLeft, DPadDown, North, West, South, East] {
        key.button(b);
    }
    assert_eq!((key.nav.dx, key.nav.dy), (-1, 1));
    assert!(key.nav.ok && key.nav.back && key.reset && key.nav.tab);
}

#[test]
fn mouse_player_switch_slider_drag_and_hitboxes_at_all_resolutions() {
    let ctx = egui::Context::default();
    for (w, h) in [
        (900., 560.),
        (1280., 720.),
        (1920., 1080.),
        (2560., 1440.),
        (3440., 1440.),
        (1024., 768.),
    ] {
        let full = Rect::from_min_size(Pos2::ZERO, vec2(w, h));
        for duel in [false, true] {
            let g = Layout::new(full, duel, false);
            let t = Layout::new(full, duel, true);
            let mut s = Save::default();
            let mut ui = Hangar::default();
            let who = duel as usize;
            let press = |pos, pressed| Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            };
            let click = |pos| {
                vec![
                    Event::PointerMoved(pos),
                    press(pos, true),
                    press(pos, false),
                ]
            };
            let mut send = |l: Layout, events| {
                let mut next = None;
                let mut output = ctx.run_ui(
                    egui::RawInput {
                        screen_rect: Some(full),
                        events,
                        ..Default::default()
                    },
                    |root| {
                        ui.poll(root.ctx(), &mut None, duel);
                        root.input(|i| ui.pointer(i, l));
                        next = ui.apply(l, &mut s);
                    },
                );
                output.textures_delta.clear();
                next
            };
            if duel {
                assert!(send(g, click(g.mouse(1).center())).is_none());
            }
            for id in 0..30 {
                let r = g.cell(id);
                assert!(full.contains_rect(r));
                assert_eq!(r.width().round(), r.height().round());
                assert!(r.top() > g.panel(0).bottom() && r.bottom() < g.back().top());
                assert!(send(g, click(r.center())).is_none());
            }
            assert!(send(g, click(g.cell(29).center())).is_none());
            let start = t.slider(who).center();
            let drag = t.slider(who).right_center() + vec2(4., 0.);
            send(t, vec![Event::PointerMoved(start), press(start, true)]);
            send(t, vec![Event::PointerMoved(drag)]);
            send(t, vec![press(drag, false)]);
            assert_eq!(s.craft[who], 29);
            assert_eq!(s.tune[who], 1.);
            assert_eq!(s.tune[1 - who], FACTORY);
            if duel {
                assert_eq!(s.craft[0], 0);
            }
            assert!(ui.drag.is_none());
            for l in [g, t] {
                for p in 0..l.players() {
                    assert!(l.panel(p).contains_rect(l.preview(p)));
                    if l.tuning {
                        assert!(!l.slider(p).intersects(l.reset(p)));
                    } else {
                        assert!(!l.portrait(p).intersects(l.preview(p)));
                    }
                    assert!(full.contains_rect(l.confirm(p)));
                }
                if duel {
                    assert!(!l.panel(0).intersects(l.panel(1)));
                }
            }
        }
    }
}

#[test]
fn keyboard_isolated_and_enter_does_not_repeat() {
    let ctx = egui::Context::default();
    let mut ui = Hangar::default();
    let mut save = Save::default();
    for (j, keys) in [
        vec![Key::D, Key::ArrowDown, Key::Enter],
        vec![Key::Enter],
        vec![Key::Space],
    ]
    .into_iter()
    .enumerate()
    {
        let events = keys
            .into_iter()
            .map(|key| Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            })
            .collect();
        let mut output = ctx.run_ui(
            egui::RawInput {
                events,
                ..Default::default()
            },
            |root| {
                ui.poll(root.ctx(), &mut None, true);
                if j == 1 {
                    assert!(!ui.keys[1].nav.ok);
                }
                assert_eq!(
                    ui.apply(layout(true, false), &mut save) == Some(Screen::Tune),
                    j == 2
                );
            },
        );
        output.textures_delta.clear();
    }
    assert_eq!(save.craft, [1, 20]);
}

#[test]
fn all_meshes_fit_a_full_rotation_with_separate_views() {
    let mut ui = Hangar::default();
    let mut save = Save::default();
    let mut nozzles = Vec::new();
    let meshes: Vec<_> = CRAFTS
        .iter()
        .map(|c| {
            let v = craft::build(c);
            ui.register(&v.mesh);
            nozzles.push(v.nozzles);
            v.mesh
        })
        .collect();
    for (px, duel, tune) in [
        ([900, 560], false, false),
        ([1280, 720], true, false),
        ([1920, 1080], false, true),
        ([2560, 1440], true, true),
        ([3440, 1440], false, false),
    ] {
        for id in 0..30 {
            save.craft = [id, (id + 1) % 30];
            for step in 0..36 {
                ui.angle = step as f32 * std::f32::consts::TAU / 36.;
                let mut sc = Scene::default();
                ui.scene(&mut sc, px, &save, duel, tune, &nozzles);
                assert_eq!(sc.views.len(), 1 + duel as usize);
                assert_eq!(sc.views.len(), sc.ships.len());
                for (i, v) in sc.views.iter().enumerate() {
                    assert_eq!(sc.ships[i].craft, save.craft[i]);
                    let side = v.fwd.cross(v.up).normalize();
                    let up = side.cross(v.fwd);
                    let slope = (v.fov.to_radians() * 0.5).tan();
                    let aspect = v.rect[2] as f32 / v.rect[3] as f32;
                    for vertex in &meshes[sc.ships[i].craft].v {
                        let p = sc.ships[i].model.transform_point3(Vec3::from(vertex.p));
                        assert!(p.y > 0.);
                        let ray = p - v.cam;
                        let bound = ray.dot(v.fwd) * slope;
                        assert!(ray.dot(side).abs() < bound * aspect && ray.dot(up).abs() < bound);
                    }
                }
            }
        }
    }
}

#[test]
fn solo_tuning_keeps_quarter_steps_continuous_mouse_and_factory() {
    let mut ui = Hangar::default();
    let mut s = Save::default();
    let tuning = layout(false, true);
    ui.keys[0].nav.tab = true;
    for value in [0.75, 1., 0., 0.25, 0.5] {
        assert!(ui.apply(tuning, &mut s).is_none());
        assert_eq!(s.tune, [value, FACTORY]);
    }
    ui.keys[0] = Control {
        fraction: Some(0.135),
        ..Default::default()
    };
    ui.apply(tuning, &mut s);
    assert_eq!(s.tune, [0.135, FACTORY]);
    ui.keys[0].button(gilrs::Button::West);
    ui.apply(tuning, &mut s);
    assert_eq!(s.tune, [FACTORY; 2]);
    ui.keys[0].button(gilrs::Button::East);
    assert!(ui.apply(tuning, &mut s) == Some(Screen::Craft));
    assert!(ui.apply(layout(false, false), &mut s) == Some(Screen::Main));
}
