//! Regressionsfälle für die Wertungsgrenze und beide lokalen Spieler.
use super::*;

fn start(c: &mut Cup, seed: u32, players: usize) -> Race {
    let save = Save {
        craft: [7, 7],
        tune: [0.2, 0.9],
        ..Save::default()
    };
    let entries = grid::build(&mut Rng(seed), Mode::Cup, false, &save, players, Some(c));
    Race::new(
        Arc::new(track::track(c.race)),
        Mode::Cup,
        3,
        0,
        &entries,
        101,
    )
}

fn ids(r: &Race, slots: impl Iterator<Item = usize>) -> Vec<(Option<usize>, usize)> {
    slots
        .map(|i| (r.ships[i].human, r.ships[i].craft))
        .collect()
}

fn initial(r: &Race) -> Vec<(Option<usize>, usize)> {
    ids(r, 0..r.ships.len())
}

fn official(r: &Race) -> Vec<(Option<usize>, usize)> {
    ids(r, r.order.iter().copied())
}

fn reverse(r: &mut Race) {
    for (i, s) in r.ships.iter_mut().enumerate() {
        s.finish = Some(120. - i as f32);
    }
    r.update_order();
}

#[test]
fn first_cup_grid_matches_original_and_all_30_slots() {
    let r = start(&mut Cup::new(0), 8425, 1);
    let mut list = initial(&r);
    assert_eq!(list.len(), 30);
    assert_eq!(list[29], (Some(0), 7));
    list.sort();
    list.dedup();
    assert_eq!(list.len(), 30);
    let mut rng = Rng(8425);
    let save = Save {
        craft: [7, 7],
        tune: [0.2, 0.9],
        ..Save::default()
    };
    let single = grid::build(&mut rng, Mode::Single, false, &save, 1, None);
    for (e, s) in single.iter().zip(&r.ships) {
        assert_eq!((e.human, e.craft, e.tune), (s.human, s.craft, s.tune));
    }
}

#[test]
fn three_transitions_carry_every_driver_once() {
    let mut c = Cup::new(0);
    let mut r = start(&mut c, 41, 1);
    for round in 1..=4 {
        for (i, s) in r.ships.iter_mut().enumerate() {
            s.finish = Some(80. + ((i * 7 + round) % 30) as f32);
        }
        r.update_order();
        let wanted = official(&r);
        assert!(c.award(&r));
        assert_eq!(c.history.len(), round);
        if round < 4 {
            assert_eq!(c.next_track(false), Some(round));
            r = start(&mut c, 113 + round as u32, 1);
            assert_eq!(initial(&r), wanted);
        } else {
            assert_eq!(c.next_track(false), None);
        }
    }
}

#[test]
fn last_result_beats_championship_leader() {
    let mut c = Cup::new(0);
    let mut r = start(&mut c, 72, 1);
    reverse(&mut r);
    assert!(c.award(&r));
    c.next_track(false).unwrap();
    let mut r = start(&mut c, 93, 1);
    for (i, s) in r.ships.iter_mut().enumerate() {
        s.finish = Some(100. + i as f32);
    }
    r.ships[29].finish = Some(91.);
    r.update_order();
    assert!(c.award(&r));
    assert_eq!(c.position(7), 1);
    assert_ne!(r.ships[r.order[0]].craft, 7);
    c.next_track(false).unwrap();
    let next = start(&mut c, 33, 1);
    assert_eq!(initial(&next), official(&r));
    assert_eq!(next.ships[1].human, Some(0));
}

#[test]
fn equal_times_and_retirements_keep_the_official_stable_order() {
    let mut c = Cup::new(0);
    let mut r = start(&mut c, 48, 1);
    r.order.reverse();
    for s in &mut r.ships {
        s.finish = Some(91.);
    }
    for i in [3, 11, 26] {
        let s = &mut r.ships[i];
        s.finish = None;
        s.gone_t = if i == 3 { 9. } else { 4. };
        s.state = State::Out;
    }
    r.update_order();
    assert_eq!(&r.order[27..], &[26, 11, 3]);
    assert!(c.award(&r));
    for i in [3, 11, 26] {
        assert_eq!(c.points[r.ships[i].craft], 0);
    }
    c.next_track(false).unwrap();
    assert_eq!(initial(&start(&mut c, 57, 1)), official(&r));
}

#[test]
fn two_players_same_craft_remain_distinct_even_with_reserve_ai() {
    let mut c = Cup::new(0);
    let mut r = start(&mut c, 445, 2);
    assert_eq!(r.ships[28].craft, r.ships[29].craft);
    r.ships[28].finish = Some(100.);
    assert!(!c.award(&r));
    r.ships[29].finish = Some(99.);
    r.update_order();
    assert!(c.award(&r));
    c.next_track(false).unwrap();
    for seed in [11, 333, 91827] {
        let next = start(&mut c, seed, 2);
        assert_eq!(initial(&next), official(&r));
        assert_eq!((next.ships[0].human, next.ships[0].tune), (Some(1), 0.9));
        assert_eq!((next.ships[1].human, next.ships[1].tune), (Some(0), 0.2));
        let t = Telemetry::new(&next);
        assert_eq!((t.0[0].start, t.0[1].start), (2, 1));
    }
}

#[test]
fn restart_and_failed_attempt_keep_initial_or_inherited_grid() {
    let mut c = Cup::new(0);
    for round in [0, 1] {
        let mut r = start(&mut c, 113, 1);
        let wanted = initial(&r);
        assert_eq!(initial(&start(&mut c, 214, 1)), wanted);
        let me = r.ships.iter_mut().find(|s| s.human == Some(0)).unwrap();
        me.state = State::Out;
        r.update_order();
        assert!(!c.award(&r));
        assert_eq!(c.next_track(true), Some(round));
        let mut retry = start(&mut c, 7123, 1);
        assert_eq!(initial(&retry), wanted);
        reverse(&mut retry);
        assert!(c.award(&retry));
        c.next_track(false).unwrap();
    }
}

#[test]
fn abandoned_grid_is_local_to_one_cup() {
    let mut c = Cup::new(0);
    let mut r = start(&mut c, 21, 1);
    reverse(&mut r);
    assert!(c.award(&r));
    c.next_track(false).unwrap();
    let carried = initial(&start(&mut c, 21, 1));
    drop(c);
    let fresh = initial(&start(&mut Cup::new(0), 21, 1));
    assert_eq!(fresh, initial(&r));
    assert_ne!(carried, fresh);
}

#[test]
fn non_cup_modes_and_demo_ignore_cup_state() {
    let mut c = Cup::new(0);
    let mut r = start(&mut c, 111, 1);
    reverse(&mut r);
    assert!(c.award(&r));
    c.next_track(false).unwrap();
    for mode in [
        Mode::Time,
        Mode::Single,
        Mode::Knockout,
        Mode::Duel,
        Mode::Cup,
    ] {
        let demo = mode == Mode::Cup;
        let humans = if demo {
            0
        } else if mode == Mode::Duel {
            2
        } else {
            1
        };
        let draw = |cup| {
            let mut rng = Rng(44);
            let v = grid::build(&mut rng, mode, demo, &Save::default(), humans, cup);
            assert_eq!(v.len(), if mode == Mode::Time { 1 } else { 30 });
            (
                rng.0,
                v.into_iter()
                    .map(|e| (e.craft, e.human, e.tune, e.skill))
                    .collect::<Vec<_>>(),
            )
        };
        assert_eq!(draw(None), draw(Some(&mut c)));
    }
}

#[test]
fn intro_placement_physical_row_and_analysis_agree() {
    let mut c = Cup::new(0);
    let mut r = start(&mut c, 61, 1);
    reverse(&mut r);
    r.ships[29].finish = Some(94.5);
    r.update_order();
    let place = r.ships[29].place;
    assert_eq!(place, 4);
    assert!(c.award(&r));
    c.next_track(false).unwrap();
    let mut next = start(&mut c, 74, 1);
    for profile in 0..3 {
        let stage = Stage::start(&next, Presentation::preset(profile), true);
        let slot = next.ships.iter().position(|s| s.human == Some(0)).unwrap();
        let s = &next.ships[slot];
        assert_eq!(slot + 1, place);
        assert_eq!(s.s, next.track.len - 14. - 9. * slot as f32);
        let stat = stage.telemetry.0[0];
        assert_eq!(stat.start, slot + 1);
        assert_eq!(signed(stat.start as i32 - 1), "+3");
        assert_eq!(signed(stat.start as i32 - 7), "-3");
    }
    next.update_order();
    assert_eq!(next.ships[place - 1].place, place);
}

#[test]
fn incomplete_duplicate_and_invalid_results_never_score() {
    let mut c = Cup::new(0);
    let mut r = start(&mut c, 19, 1);
    reverse(&mut r);
    let good = r.order.clone();
    r.order.pop();
    assert!(!c.award(&r));
    r.order.push(88);
    assert!(!c.award(&r));
    r.order[29] = r.order[0];
    assert!(!c.award(&r));
    assert!(c.history.is_empty());
    assert_eq!(c.points, [0; 30]);
    r.order = good;
    assert!(c.award(&r));
    let points = c.points;
    for _ in 0..4 {
        assert!(!c.award(&r));
    }
    assert_eq!(c.points, points);
    assert_eq!(c.history.len(), 1);
}

fn camera_case(h: usize, finished: bool) {
    for reduced in [true, false] {
        let mut r = field(Mode::Duel);
        let (me, other) = (28 + h, 29 - h);
        if finished {
            r.ships[me].finish = Some(85.);
        } else {
            r.ships[me].state = State::Falling;
        }
        let mut cam = Cam::new();
        cam.shake = 1.;
        for _ in 0..240 {
            assert!(cam.spectate(&r, h, reduced, DT));
            assert!(cam.pos.is_finite() && cam.up.cross(cam.fwd).length() > 0.9);
            assert_eq!(cam.shake, 0.);
            let p = r.pose(other).pos;
            assert!((cam.pos - p).length() < 20.);
            assert!(cam.fwd.dot((p - cam.pos).normalize()) > 0.95);
            if !finished {
                r.ships[me].state = State::Out;
            }
            r.ships[me].s = f32::NAN;
            r.ships[other].s += 1.2;
            r.ships[other].spin_t = 0.4;
        }
        let last = (cam.pos, cam.up, cam.fwd, cam.fov);
        r.ships[other].finish = Some(95.);
        assert!(complete(&r));
        for _ in 0..500 {
            assert!(cam.spectate(&r, h, reduced, DT));
        }
        assert_eq!((cam.pos, cam.up, cam.fwd, cam.fov), last);
    }
}

#[test]
fn player_one_out_watches_player_two() {
    camera_case(0, false);
}
#[test]
fn player_two_out_watches_player_one() {
    camera_case(1, false);
}
#[test]
fn both_finish_sequences_use_only_the_active_target() {
    camera_case(0, true);
    camera_case(1, true);
}

#[test]
fn no_target_never_selects_an_ai_or_drifts() {
    let mut r = field(Mode::Duel);
    for s in &mut r.ships[28..] {
        s.state = State::Out;
    }
    for h in [0, 1] {
        let mut cam = Cam::new();
        assert!(cam.spectate(&r, h, false, 0.));
        let at = cam.pos;
        assert!(at.is_finite() && at != Vec3::ZERO);
        for _ in 0..720 {
            assert!(cam.spectate(&r, h, false, DT));
        }
        assert_eq!(cam.pos, at);
        let restarted = Cam::new();
        assert!(!restarted.watching);
    }
}

#[test]
fn active_camera_is_untouched() {
    for h in [0, 1] {
        let mut r = field(Mode::Duel);
        r.ships[29 - h].state = State::Out;
        let mut c = Cam::new();
        c.shake = 0.6;
        c.pos = Vec3::new(3., 4., 5.);
        let original = (c.pos, c.fwd, c.up, c.shake, c.fov, c.fresh);
        assert!(!c.spectate(&r, h, false, DT));
        assert_eq!(original, (c.pos, c.fwd, c.up, c.shake, c.fov, c.fresh));
        assert!(!c.watching);
    }
}
