use super::*;
use crate::save::{Effects, FxLevel};
use crate::sim::{DT, Entry, Mode, Race, State};
use crate::track::track;
use std::sync::Arc;

fn ship() -> Ship {
    Race::new(
        Arc::new(track(0)),
        Mode::Time,
        3,
        0,
        &[Entry {
            craft: 0,
            human: Some(0),
            tune: 0.5,
            skill: 0.5,
        }],
        73,
    )
    .ships
    .pop()
    .unwrap()
}

fn pose(z: f32) -> Pose {
    Pose {
        pos: Vec3::new(0.002 * z * z, 0., z),
        fwd: Vec3::Z,
        up: Vec3::Y,
        right: Vec3::X,
        shove: Vec3::ZERO,
    }
}

#[test]
fn projection_is_bounded_and_boost_is_distinct_from_pad() {
    let mut s = ship();
    let f = |s: &Ship| Signals::read(s, false).fov();
    assert_eq!(f(&s), 68.);
    s.vs = 140.;
    let mid = f(&s);
    s.vs = 280.;
    let fast = f(&s);
    assert!(68. < mid && mid < fast);
    s.pad_t = 0.1;
    let pad = f(&s);
    s.boost_t = 0.01;
    assert!(fast < pad && pad < f(&s));
    s.vs = 450.;
    assert_eq!(f(&s), 83.);
}

#[test]
fn projection_response_is_exponential_at_different_frame_rates() {
    let mut s = ship();
    let response = |hz: u32, s: &mut Ship| {
        s.vs = 0.;
        s.boost_t = 0.;
        let mut fx = Motion::new(s);
        s.vs = 310.;
        s.boost_t = 1.;
        for _ in 0..hz / 2 {
            fx.step(s, 1. / hz as f32);
        }
        let peak = fx.fov;
        s.boost_t = 0.;
        for _ in 0..hz / 2 {
            fx.step(s, 1. / hz as f32);
        }
        (peak, fx.fov)
    };
    let (a, b) = response(30, &mut s);
    assert!(a > b && a < 83. && b > 78.);
    for hz in [60, 120, 144, 240] {
        let (x, y) = response(hz, &mut s);
        assert!((x - a).abs() < 0.0002 && (y - b).abs() < 0.0002);
    }
}

#[test]
fn reduced_motion_and_independent_toggles_apply_without_advancing_time() {
    let mut s = ship();
    s.vs = 320.;
    s.boost_t = 1.;
    s.draft = true;
    s.drift = 0.12;
    s.slip = 25.;
    let fx = Motion::new(&s);
    let mut save = Save::default();
    let flow = fx.camera(&save, true).flow;
    assert!(flow.x > 1. && flow.y > 0. && flow.z > 0.);
    save.effects.dynamic_fov = false;
    assert_eq!(fx.fov(&save), 68.);
    assert_eq!(fx.camera(&save, true).flow, flow);
    save.effects.dynamic_fov = true;
    save.reduced_motion = true;
    let calm = fx.camera(&save, true);
    assert_eq!(
        (fx.fov(&save), calm.flow, calm.pitch, calm.bank),
        (68., Vec3::ZERO, 0., 0.)
    );
    save.reduced_motion = false;
    save.effects.speed = FxLevel::Off;
    assert_eq!(fx.camera(&save, true).flow, Vec3::ZERO);
    assert!(fx.fov(&save) > 80.);
    for l in [FxLevel::Subtle, FxLevel::Normal, FxLevel::Strong] {
        save.effects.speed = l;
        assert_eq!(fx.camera(&save, true).flow, flow * l.gain());
        assert_eq!(fx.camera(&save, false).flow, Vec3::ZERO);
    }
}

#[test]
fn identical_craft_have_independent_motion_and_wake_decay() {
    let mut s = ship();
    let save = Save::default();
    let (mut a, mut b) = (Motion::new(&s), Motion::new(&s));
    s.vs = 320.;
    s.boost_t = 1.;
    s.draft = true;
    for _ in 0..48 {
        a.step(&s, DT);
    }
    s.vs = 25.;
    s.boost_t = 0.;
    s.draft = false;
    for _ in 0..48 {
        b.step(&s, DT);
    }
    let before = a.camera(&save, true).flow;
    assert!(before.z > 0.9 && before.y > 0.9 && a.fov > b.fov);
    assert_eq!(b.camera(&save, true).flow, Vec3::ZERO);
    a.step(&s, DT);
    let next = a.camera(&save, true).flow;
    assert!(next.z < before.z && next.z > 0.8 && next.y < before.y && next.y > 0.8);
    for _ in 0..120 {
        a.step(&s, DT);
    }
    assert!(a.camera(&save, true).flow.length() < 0.001);
}

#[test]
fn engine_ramps_with_gas_speed_and_boost() {
    let mut s = ship();
    let mut fx = Motion::new(&s);
    let idle = fx.state;
    s.gas = 1.;
    fx.step(&s, DT);
    let first = fx.state;
    s.vs = 260.;
    for _ in 0..120 {
        fx.step(&s, DT);
    }
    let fast = fx.state;
    s.boost_t = 0.8;
    fx.step(&s, DT);
    let start = fx.state;
    for _ in 0..45 {
        fx.step(&s, DT);
    }
    let boost = fx.state;
    assert!(idle.power() < first.power() && first.power() < fast.power());
    assert!(fast.power() < start.power() && start.power() < boost.power());
    assert!(idle.length() == 0. && fast.length() > 10. && boost.length() > fast.length() + 12.);
    assert!(fx.engine(&s, &Save::default()).light <= 6.5);
}

#[test]
fn landing_timer_alone_never_signals_a_drift_kick() {
    let mut s = ship();
    let mut fx = Motion::new(&s);
    s.kick_t = 0.55;
    fx.step(&s, DT);
    assert_eq!(fx.state.kick, 0.);
    s.drift = 0.2;
    s.slip = -25.;
    fx.step(&s, DT);
    assert!(fx.state.drift > 0. && fx.state.slip < 0. && fx.state.kick == 0.);
    s.drift = 0.;
    fx.kick();
    fx.step(&s, DT);
    assert!(fx.state.kick > 0. && fx.state.boost == 0.);
    s.kick_t = 0.;
    for _ in 0..120 {
        fx.step(&s, DT);
    }
    s.kick_t = 0.55;
    fx.step(&s, DT);
    assert!(fx.state.kick < 0.001 && !fx.kick);
}

#[test]
fn ribbons_follow_curves_and_expire_on_exit_or_standstill() {
    let mut s = ship();
    s.vs = 280.;
    s.gas = 1.;
    s.boost_t = 1.;
    let mut fx = Motion::new(&s);
    for n in 0..=50_000 {
        let z = (n % 100) as f32 * 2.5;
        fx.record(&pose(z), n as f32 * DT, true);
        assert!(fx.path.len() <= SAMPLES);
        assert_eq!(fx.path.capacity(), SAMPLES);
    }
    fx.record(&pose(0.), 501., true);
    assert_eq!(fx.path.len(), 1);
    for n in 1..=12 {
        fx.record(&pose(n as f32 * 3.), 501. + n as f32 * DT, true);
    }
    let mut save = Save::default();
    let draw = |save: &Save, cam: Vec3| {
        let mut batch = vec![];
        let view = ViewFx::new(save, cam, Vec3::Z);
        fx.draw(
            &view,
            &pose(36.),
            &[(Vec3::new(1.0, 0., -2.), 0.4)],
            fx.engine(&s, save),
            0.,
            2.,
            &mut batch,
        );
        batch
    };
    let cam = Vec3::new(0., 5., 22.);
    let batch = draw(&save, cam);
    assert!(batch.len() > 30);
    let mid = |i: usize| (Vec3::from(batch[i].p) + Vec3::from(batch[i + 1].p)) * 0.5;
    assert!((mid(18) - Vec3::new(3.592, 0., 34.)).length() < 0.001);
    assert!(mid(18).x > mid(30).x);
    assert!(draw(&save, Vec3::Z * 950.).is_empty());
    save.effects.trails = FxLevel::Off;
    assert_eq!(draw(&save, cam).len(), 18);
    s.state = State::Out;
    fx.step(&s, DT);
    assert!(fx.path.is_empty());
}

#[test]
fn persistent_contacts_are_quiet_and_budgets_leave_room_for_explosions() {
    let mut contacts = Contacts::default();
    assert!(contacts.admit(2, 7, 0.) && contacts.admit(2, 2, 0.));
    for n in 1..=1000 {
        assert!(!contacts.admit(7, 2, n as f32 * 0.12));
        assert!(!contacts.admit(2, 2, n as f32 * 0.12));
    }
    assert!(contacts.admit(7, 2, 121.));
    let (mut on, mut off) = (Vec::with_capacity(PARTICLES), vec![]);
    let (mut a, mut b) = (Rng(73), Rng(73));
    for _ in 0..100 {
        Burst::Bump.emit(&mut on, &mut a, Vec3::ZERO, Vec3::Z, true);
        Burst::Bump.emit(&mut off, &mut b, Vec3::ZERO, Vec3::Z, false);
    }
    assert!(off.is_empty() && on.len() == CONTACT_LIMIT);
    assert_eq!(a.0, b.0);
    for _ in 0..31 {
        Burst::Fire.emit(&mut on, &mut a, Vec3::ZERO, Vec3::ZERO, true);
        Burst::Debris.emit(&mut on, &mut a, Vec3::ZERO, Vec3::ZERO, true);
    }
    assert_eq!((on.len(), on.capacity()), (PARTICLES, PARTICLES));
    advance(&mut on, 0.33);
    assert!(!on.is_empty() && on.iter().all(|p| !p.contact));
    advance(&mut on, 1.);
    assert!(on.is_empty() && on.capacity() == PARTICLES);
}

#[test]
fn legacy_and_partial_saves_keep_records_and_controls() {
    let old: Save = serde_json::from_str(
        r#"{"music":0.2,"reduced_motion":true,"records":{"R":{"race":10.2}}}"#,
    )
    .unwrap();
    assert_eq!(old.effects, Effects::default());
    assert_eq!(old.records["R"].race, Some(10.2));
    assert!(old.reduced_motion && old.music == 0.2);
    let new: Save = serde_json::from_str(
        r#"{"effects":{"speed":"subtle","trails":"future","collisions":false}}"#,
    )
    .unwrap();
    assert_eq!(new.effects.speed, FxLevel::Subtle);
    assert_eq!(new.effects.trails, FxLevel::Normal);
    assert!(new.effects.dynamic_fov && !new.effects.collisions);
}

#[test]
fn attack_edge_lights_the_right_side_and_fades() {
    let mut s = ship();
    s.vs = 200.;
    let mut fx = Motion::new(&s);
    assert_eq!(fx.edge(), [Vec3::ZERO; 2]);
    s.lean = 1.;
    for _ in 0..12 {
        fx.step(&s, DT);
    }
    let [l, r] = fx.edge();
    assert!(l == Vec3::ZERO && r.x > 2., "{l} {r}");
    let brake = r;
    s.lean = 0.;
    s.spin_t = 0.5;
    for _ in 0..24 {
        fx.step(&s, DT);
    }
    let [l, r] = fx.edge();
    assert!(l.z > 4. && r.z > 4. && l.z > brake.z, "rundum und andere Farbe: {l} {r}");
    s.spin_t = 0.;
    for _ in 0..120 {
        fx.step(&s, DT);
    }
    assert_eq!(fx.edge(), [Vec3::ZERO; 2]);
}
