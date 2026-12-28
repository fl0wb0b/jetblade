use super::*;
use std::collections::HashMap;

fn menu() -> Browser {
    Browser::new((0..TRACKS.len()).map(track::track).collect())
}
#[test]
fn roster_and_renderer_images() {
    let mut roster = Vec::new();
    for (i, s) in SERIES.iter().enumerate() {
        assert_eq!(CUPS[i].0, ["Kiesel-Cup", "Prisma-Cup", "Orkan-Cup"][i]);
        assert_eq!(s.mark, [Mark::Rock, Mark::Prism, Mark::Wind][i]);
        assert_eq!(
            s.light.to_array()[..3],
            [[255, 195, 94], [119, 242, 235], [255, 115, 102]][i]
        );
        for &id in s.tracks {
            roster.push(id);
            let img = image::load_from_memory(SHOTS[id]).unwrap();
            assert_eq!((img.width(), img.height()), (768, 432));
            assert_ne!(
                img.to_rgb8().get_pixel(50, 10),
                img.to_rgb8().get_pixel(710, 405)
            );
        }
    }
    assert_eq!(roster, (0..TRACKS.len()).collect::<Vec<_>>());
}
#[test]
fn selection_restrictions_and_cup_order() {
    for mode in [
        Mode::Cup,
        Mode::Single,
        Mode::Time,
        Mode::Duel,
        Mode::Knockout,
    ] {
        let mut c = Choice::default();
        for _ in 0..150 {
            for _ in 0..4 {
                c.navigate(
                    Nav {
                        dx: 1,
                        ..Default::default()
                    },
                    mode,
                );
                match mode {
                    Mode::Cup => assert_eq!(c.start(mode), Some(c.group * 4)),
                    Mode::Time => assert!(c.start(mode).unwrap() < TRACKS.len()),
                    _ => assert_eq!(c.start(mode).is_none(), c.random()),
                }
            }
            c.navigate(
                Nav {
                    dy: -1,
                    ..Default::default()
                },
                mode,
            );
            assert!(c.group < Choice::count(mode));
        }
        assert_eq!(
            Choice::count(mode),
            if matches!(mode, Mode::Cup | Mode::Time) {
                3
            } else {
                4
            }
        );
        assert_eq!(
            laps(mode),
            if mode == Mode::Knockout {
                None
            } else {
                Some(3)
            }
        );
    }
}
#[test]
fn measurements_match_closed_center_line_and_height_samples() {
    let b = menu();
    for (i, r) in b.routes.iter().enumerate() {
        let t = &r.tr;
        let mut m = 0.;
        let mut low = f32::MAX;
        let mut high = f32::MIN;
        for (a, b) in t.samples.iter().zip(t.samples.iter().cycle().skip(1)) {
            m += a.pos.distance(b.pos);
            low = low.min(a.pos.y);
            high = high.max(a.pos.y);
        }
        assert_eq!(t.len, m);
        assert_eq!((r.low, r.high), (low, high));
        assert_eq!(r.distance(Mode::Duel), km(m * 3.));
        assert_eq!(r.distance(Mode::Knockout), "max. 150 s");
        assert!(t.at(0.).pos.distance(t.at(t.len).pos) < 0.001);
        println!(
            "{i:02} {} | {m:.2} m | {:.2} m | {low:.2}..{high:.2} | {} | {}",
            t.name,
            m * 3.,
            r.rank,
            r.character
        );
    }
}
#[test]
fn records_are_mode_specific_and_never_written() {
    let mut s = Save::default();
    assert_eq!(best(&s, 0, true), ["—", "—"]);
    let r = crate::save::Record {
        race: Some(73.),
        lap: Some(20.75),
        ghost: vec![[0.; 4]; 2100],
        ..Default::default()
    };
    s.records.insert(rec_key(TRACKS[0].name), r);
    let before = serde_json::to_string(&s).unwrap();
    assert_eq!(best(&s, 0, true), ["~1:10.000", "0:20.750"]);
    assert_eq!(best(&s, 0, false), ["1:13.000", "0:20.750"]);
    assert_eq!(best(&s, TRACKS.len(), false), ["—", "—"]);
    assert_eq!(before, serde_json::to_string(&s).unwrap());
    s.records.values_mut().next().unwrap().time_trial = Some(68.);
    assert_eq!(best(&s, 0, true)[0], "1:08.000");
    assert_eq!(record(Some(f32::NAN), true), "—");
    assert_eq!(record(Some(-1.), false), "—");
}
#[test]
fn layouts_and_controls_keep_disjoint_hitboxes() {
    for (w, h) in [
        (900., 560.),
        (1024., 768.),
        (1280., 720.),
        (1920., 1080.),
        (2560., 1080.),
        (900., 900.),
    ] {
        let full = Rect::from_min_size(Pos2::ZERO, vec2(w, h));
        let l = Layout::new(full, false, false);
        for mode in [Mode::Cup, Mode::Time, Mode::Single] {
            let c = Choice::default();
            let mut rects = vec![paint::window(l), l.back(), l.confirm(0)];
            rects.extend(
                paint::groups(l, mode, c)
                    .chain(paint::cards(l, c))
                    .map(|(_, r)| r),
            );
            for (i, r) in rects.iter().enumerate() {
                assert!(full.contains_rect(*r));
                assert!(rects.iter().skip(i + 1).all(|s| !r.intersects(*s)));
            }
        }
        let levels: Vec<_> = (0..LEVELS.len()).map(|i| paint::level_rect(l, i)).collect();
        assert!(levels.windows(2).all(|w| w[0].bottom() < w[1].top()));
    }
}
#[test]
fn controller_navigation_and_setup_preserve_choices() {
    let mut b = menu();
    let ctx = egui::Context::default();
    let l = Layout::new(
        Rect::from_min_size(Pos2::ZERO, vec2(1280., 720.)),
        false,
        false,
    );
    let mut level = 0;
    for (button, setup) in [
        (gilrs::Button::DPadDown, false),
        (gilrs::Button::DPadRight, false),
        (gilrs::Button::South, false),
        (gilrs::Button::North, true),
        (gilrs::Button::East, true),
    ] {
        let mut n = Nav::default();
        n.pad(button);
        b.input(l, Mode::Single, setup, &mut level, &ctx, false, n);
        if button == gilrs::Button::South {
            assert!(b.action == Action::Next);
        }
    }
    assert_eq!(level, 1);
    assert!(b.action == Action::Back);
    assert_eq!(b.choice.id(), 5);
}
#[test]
fn dropped_loader_stale_result_and_reduced_motion() {
    let mut b = menu();
    let (tx, rx) = channel();
    drop(tx);
    b.preview.task = Some((0, rx));
    assert!(b.preview.poll(0, &b.routes[0].tr).is_none());
    assert_eq!(b.preview.failed, Some(0));
    let mut sc = Scene::default();
    b.scene(&mut sc, [1280, 720]);
    assert!(sc.views.is_empty());
    b.preview.active = Some(0);
    b.reduced = true;
    b.scene(&mut sc, [1280, 720]);
    assert!(sc.views.is_empty());
    b.reduced = false;
    b.scene(&mut sc, [1280, 720]);
    assert_eq!(sc.views.len(), 1);
    assert!(sc.ships.is_empty() && sc.sparks.is_empty() && sc.glows.is_empty());
    let (tx, rx) = channel();
    tx.send((b.routes[1].tr.clone(), world::build(&b.routes[1].tr)))
        .unwrap();
    b.preview.task = Some((1, rx));
    assert!(b.preview.poll(0, &b.routes[0].tr).is_none());
    assert_eq!(b.preview.active, Some(0));
    assert!(b.preview.task.is_none());
    b.release();
    assert!(b.preview.active.is_none());
}
#[test]
fn camera_wrap_and_orientation() {
    for i in 0..=TRACKS.len() {
        let tr = if i == TRACKS.len() {
            Track::random(812)
        } else {
            track::track(i)
        };
        let view = |t| camera::fly(&tr, i, t, [0, 0, 660, 370]);
        let first = view(0.);
        assert!(view(tr.len / 23.).cam.distance(first.cam) < 0.01);
        let mut last = first;
        let steps = (tr.len / 23. * 30.).ceil() as usize;
        let mut worst = 0_f32;
        for j in 1..=steps {
            let v = view(j as f32 / 30.);
            assert!(v.cam.is_finite() && v.fwd.is_normalized() && v.up.is_normalized());
            assert!(v.fwd.dot(v.up).abs() < 0.85);
            worst = worst.max(last.cam.distance(v.cam));
            assert!(
                last.fwd.dot(v.fwd) > 0.98 && last.up.dot(v.up) > 0.98,
                "{i} {j}"
            );
            last = v;
        }
        assert!(worst < 1.6, "{i} {worst}");
    }
}
// Punkt-Dreieck-Abstand für den Offline-Test gegen das echte Renderer-Mesh.
fn distance(p: Vec3, a: Vec3, b: Vec3, c: Vec3) -> f32 {
    let edge = |x: Vec3, y: Vec3| {
        let d = y - x;
        p.distance(x + d * ((p - x).dot(d) / d.length_squared().max(1e-12)).clamp(0., 1.))
    };
    let n = (b - a).cross(c - a);
    if n.length_squared() > 1e-10
        && [(a, b), (b, c), (c, a)]
            .into_iter()
            .all(|(x, y)| (y - x).cross(p - x).dot(n) >= 0.)
    {
        (p - a).dot(n.normalize()).abs()
    } else {
        edge(a, b).min(edge(b, c)).min(edge(c, a))
    }
}
#[test]
fn clearance_against_world_mesh() {
    for id in 0..=TRACKS.len() {
        let tr = if id < TRACKS.len() {
            track::track(id)
        } else {
            Track::random(812)
        };
        let m = world::build(&tr).solid;
        let mut cells: HashMap<(i32, i32), Vec<Vec3>> = HashMap::new();
        let cell = |f: f32| (f / 12.).floor() as i32;
        for j in 0..(tr.len * 2.).ceil() as usize {
            let p = camera::fly(&tr, id, j as f32 / 46., [0, 0, 850, 370]).cam;
            cells.entry((cell(p.x), cell(p.z))).or_default().push(p);
        }
        // JB-007 nutzt dieselbe Welt sowie zwei lokale Kamerafahrten.
        // P1 steht allein an 1, im Duell an 29 und sonst an 30.
        for (driver, slot, frames) in [
            (false, 0, 144),
            (true, 0, 204),
            (true, 28, 204),
            (true, 29, 204),
        ] {
            let start = tr.len - 14. - slot as f32 * 9.;
            for f in 0..=frames {
                let (p, _, _) = staging::grid_camera(&tr, start, driver, f as f32 / 60.);
                cells.entry((cell(p.x), cell(p.z))).or_default().push(p);
            }
        }
        let mut nearest = 3_f32;
        for idx in m.i.chunks_exact(3) {
            let pt = |j: usize| Vec3::from(m.v[idx[j] as usize].p);
            let (a, b, c) = (pt(0), pt(1), pt(2));
            let lo = a.min(b).min(c) - Vec3::splat(nearest);
            let hi = a.max(b).max(c) + Vec3::splat(nearest);
            for x in cell(lo.x)..=cell(hi.x) {
                for z in cell(lo.z)..=cell(hi.z) {
                    if let Some(points) = cells.get(&(x, z)) {
                        for &p in points {
                            if p.cmpge(lo).all() && p.cmple(hi).all() {
                                nearest = nearest.min(distance(p, a, b, c));
                            }
                        }
                    }
                }
            }
        }
        println!("clearance {} {nearest:.3} m (cap 3 m)", tr.name);
        assert!(nearest > 1.45, "{} {nearest}", tr.name);
    }
}
#[test]
fn fallback_ignores_outliers_and_resets_on_release() {
    let mut b = menu();
    b.preview.active = Some(0);
    for _ in 0..11 {
        b.preview.sample(0.2);
    }
    b.preview.sample(0.016);
    assert!(b.live());
    for _ in 0..12 {
        b.preview.sample(0.2);
    }
    assert!(!b.live());
    b.release();
    assert!(!b.preview.fallback);
}
