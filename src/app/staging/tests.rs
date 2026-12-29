use super::*;

pub(super) fn field(mode: Mode) -> Race {
    let n = if mode == Mode::Time { 1 } else { 30 };
    let humans = if mode == Mode::Duel { 2 } else { 1 };
    let grid = (0..n)
        .map(|i| Entry {
            craft: if mode == Mode::Duel && i == 28 { 29 } else { i },
            human: (i >= n - humans).then(|| i - (n - humans)),
            skill: 0.6,
            tune: i as f32 / 30.,
        })
        .collect::<Vec<_>>();
    Race::new(Arc::new(track::track(0)), mode, 3, 0, &grid, 173)
}
pub(super) fn cup() -> Cup {
    let mut c = Cup::new(0);
    let save = Save { craft: [29, 0], ..Save::default() };
    grid::build(&mut Rng(0), Mode::Cup, false, &save, 1, Some(&mut c));
    c
}

#[test]
fn profiles_timing_and_individual_steps() {
    let r = field(Mode::Single);
    for (profile, seconds) in [(0, 10.), (1, 2.7), (2, 0.)] {
        let cfg = Presentation::preset(profile);
        assert_eq!(cfg.profile(), profile);
        let mut stage = Stage::start(&r, cfg, true);
        let mut t = 0.;
        let mut shots = vec![];
        while let Some(shot) = stage.shot() {
            if shots.last() != Some(&shot) {
                shots.push(shot);
            }
            stage.advance(DT, false, false);
            t += DT;
            assert!(t < 12.);
        }
        assert!((t - seconds).abs() < 2. * DT);
        if seconds > 0. {
            assert_eq!(
                shots,
                [Shot::Track, Shot::Grid, Shot::Drivers, Shot::Cockpit]
            );
        }
    }
    let mut cfg = Presentation::default();
    cfg.grid = Length::Minimal;
    let mut stage = Stage::start(&r, cfg, true);
    assert_eq!(stage.shot(), Some(Shot::Track));
    stage.advance(0.1, false, true);
    assert_eq!(stage.shot(), Some(Shot::Drivers));
    stage.advance(0.1, true, true);
    assert!(!stage.intro());
    assert_eq!(r.time, -4.);
    assert!(r.events.is_empty());
    assert!(!Stage::start(&r, cfg, false).intro());
}

#[test]
fn start_lamps_close_inwards_and_all_turn_green_at_go() {
    let lit = |t: f32| crate::app::start_lamps_lit(t).iter().filter(|x| **x).count();
    assert_eq!([-3.9, -2.9, -1.9, -0.9, 0.0, 0.5].map(lit), [0, 2, 4, 5, 5, 5]);
}

#[test]
fn countdown_edges_are_single_and_shared() {
    for mode in [Mode::Time, Mode::Duel] {
        let mut r = field(mode);
        let mut events = vec![];
        let mut step = 0;
        while step < 610 {
            step += 1;
            r.step(
                &[Input {
                    gas: 1.,
                    ..Default::default()
                }; 2],
                false,
            );
            if r.time < 0. {
                assert!(r.ships.iter().all(|s| s.vs == 0.));
            }
            for e in r.events.drain(..) {
                if let Event::Countdown(c) = e {
                    assert_eq!(c, (-r.time).ceil().max(0.) as i32);
                    assert_eq!(c == 0, r.time >= 0.);
                    if c == 0 {
                        assert!((480..=481).contains(&step));
                    }
                    events.push(c);
                }
            }
        }
        assert_eq!(events, [3, 2, 1, 0]);
        assert!(
            r.ships
                .iter()
                .filter(|s| s.human.is_some())
                .all(|s| s.vs > 0.)
        );
    }
}

#[test]
fn same_craft_and_separate_finishes() {
    let mut r = field(Mode::Duel);
    let mut t = Telemetry::new(&r);
    assert_eq!((t.0[0].start, t.0[1].start), (29, 30));
    assert_ne!(r.ships[28].tune, r.ships[29].tune);
    r.time = 33.;
    r.ships[28].finish = Some(33.);
    r.ships[28].vs = 250.;
    t.observe(&r);
    assert!(!complete(&r));
    r.ships[28].vs = 400.;
    r.ships[29].vs = 200.;
    t.observe(&r);
    r.ships[29].state = State::Falling;
    assert!(!complete(&r));
    r.ships[29].state = State::Out;
    assert!(complete(&r));
    assert_eq!(t.0[0].peak, Some(900.));
    assert_eq!(t.0[1].peak, Some(720.));
    assert_eq!(outcome(r.mode, &r.ships[29], false).0, "Ausgeschieden");
    assert_eq!(Telemetry::new(&field(Mode::Duel)).0[0].peak, None);
}

#[test]
fn peak_is_per_step_not_per_frame() {
    let run = |steps: usize| {
        let mut r = field(Mode::Time);
        let mut stats = Telemetry::new(&r);
        for _ in 0..(1800 / steps) {
            for _ in 0..steps {
                r.step(&[Input::default(); 2], true);
                stats.observe(&r);
            }
        }
        (stats.0, r.time, r.ships[0].s, r.ships[0].energy)
    };
    let a = run(1);
    assert!(a.0[0].peak.unwrap() > 0.);
    for n in [2, 3, 4, 10, 30] {
        assert_eq!(a, run(n));
    }
}
#[test]
fn outcome_and_missing_records() {
    let mut r = field(Mode::Time);
    let s = &mut r.ships[0];
    assert_eq!(clock(best(s)), "—");
    s.finish = Some(43.);
    for (place, want) in [(1, "Sieg"), (2, "Podium"), (3, "Podium"), (4, "Im Ziel")] {
        s.place = place;
        assert_eq!(outcome(Mode::Single, s, false).0, want);
    }
    assert_eq!(outcome(Mode::Time, s, true).0, "Neue Bestzeit");
    assert_eq!(outcome(Mode::Time, s, false).0, "Im Ziel");
}
#[test]
fn knockout_ends_when_the_player_is_out_or_alone() {
    let mut r = field(Mode::Knockout);
    r.time = 900.;
    let me = r.ships.iter().position(|s| s.human.is_some()).unwrap();
    assert!(!complete(&r));
    r.ships[me].state = State::Out;
    assert!(complete(&r));
    assert_eq!(outcome(Mode::Knockout, &r.ships[me], false).0, "Ausgeschieden");
    r.ships[me].state = State::Racing;
    for (i, s) in r.ships.iter_mut().enumerate() {
        if i != me {
            s.state = State::Out;
        }
    }
    r.update_order();
    assert!(complete(&r));
    assert_eq!(outcome(Mode::Knockout, &r.ships[me], false).0, "Sieg");
}
#[test]
fn cup_history_ties_retries_and_final_cut() {
    let mut c = cup();
    let mut r = field(Mode::Cup);
    r.ships[29].state = State::Out;
    assert!(!c.award(&r));
    assert!(c.history.is_empty());
    assert_eq!(c.next_track(false), None);
    assert_eq!(c.next_track(true), Some(0));
    assert_eq!(c.tries, 2);
    r.ships[29].state = State::Racing;
    r.ships[29].finish = Some(91.);
    r.ships[0].finish = Some(90.);
    r.ships[1].state = State::Out;
    r.update_order();
    assert!(c.award(&r));
    assert!(!c.award(&r));
    assert_eq!(c.points[1], 0);
    assert_eq!(c.points[0], 60);
    assert_eq!(c.points[29], 52);
    assert_eq!(c.delta(0), None);
    assert_eq!(c.next_track(true), None);
    assert_eq!(c.next_track(false), Some(1));
    r.ships[29].finish = Some(88.);
    r.update_order();
    assert!(c.award(&r));
    assert_eq!(c.points[29], c.points[0]);
    assert_eq!(c.position(0), 1);
    assert_eq!(c.position(29), 2);
    assert_eq!(c.delta(0), Some(0));
    assert_eq!(c.next_track(false), Some(2));
    assert!(c.award(&r));
    assert_eq!(c.delta(0), Some(-1));
    assert_eq!(c.delta(29), Some(1));
    assert_eq!(c.next_track(false), Some(3));
    assert!(c.last());
    assert!(c.award(&r));
    assert_eq!(c.next_track(false), None);
    assert_eq!(c.history.len(), 4);
    for id in 0..30 {
        assert_eq!(c.history.iter().map(|h| h[id]).sum::<u32>(), c.points[id]);
    }
}
#[test]
fn malformed_options_cannot_discard_records() {
    let mut old: Save = serde_json::from_str(r#"{"records":{"A":{"race":27.0}}}"#).unwrap();
    assert_eq!(old.presentation, Presentation::default());
    old.reduced_motion = true;
    for v in [
        serde_json::json!(42),
        serde_json::json!(null),
        serde_json::json!({"finish":"fast","track":false,"hybrid":"true","grid":2}),
    ] {
        let mut value = serde_json::to_value(&old).unwrap();
        value["presentation"] = v;
        let s: Save = serde_json::from_value(value).unwrap();
        assert_eq!(s.records["A"].race, Some(27.));
        assert_eq!(s.presentation, Presentation::default());
        assert!(s.reduced_motion);
    }
    old.presentation.hybrid = false;
    assert_eq!(old.presentation.profile(), 3);
    let s: Save = serde_json::from_slice(&serde_json::to_vec(&old).unwrap()).unwrap();
    assert_eq!(old.presentation, s.presentation);
    assert!(s.reduced_motion);
}

mod rc;
