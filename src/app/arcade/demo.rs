//! Die Demo besitzt ihre Race exklusiv. Kein Zugriff auf App, Spielstand,
//! Cup, Ghost, Telemetrie, Fahrereingaben oder den Audio-Mixer.
use super::*;

pub(super) const DURATION: f64 = 45.;
#[derive(Clone, Copy, PartialEq, Debug)]
enum Angle {
    Follow,
    Outside,
    Trackside,
}
#[derive(Clone, Copy)]
struct Pass {
    slot: usize,
    lead: bool,
    time: f32,
}

struct Director {
    subject: usize,
    angle: Angle,
    anchor: Option<Vec3>,
    held: f32,
    side: f32,
    pass: Option<Pass>,
    order: Vec<usize>,
    calm: bool,
    cuts: usize,
}
fn valid(r: &Race, i: usize) -> bool {
    r.ships
        .get(i)
        .is_some_and(|s| s.active() && s.finish.is_none() && s.s.is_finite() && s.x.is_finite())
}

impl Director {
    fn new(r: &Race, calm: bool) -> Self {
        Self {
            subject: r.order[0],
            angle: Angle::Follow,
            anchor: None,
            side: 1.,
            held: 0.,
            pass: None,
            order: r.order.clone(),
            calm,
            cuts: 0,
        }
    }
    // Nur ein Tausch zweier weiterhin fahrender Gegner gilt als Überholung.
    // Ein Ausfall davor oder das Überqueren der Ziellinie reicht nicht.
    fn observe(&mut self, r: &Race) {
        if self.calm || self.order == r.order {
            return;
        }
        for (place, &slot) in r.order.iter().enumerate() {
            if !valid(r, slot) {
                continue;
            }
            if self.order.iter().take_while(|&&s| s != slot).any(|&s| {
                valid(r, s)
                    && r.ships[s].place > place + 1
                    && r.ships[slot].progress(r.track.len) > r.ships[s].progress(r.track.len)
            }) {
                if place == 0 || self.pass.is_none_or(|p| !p.lead || r.time - p.time > 1.8) {
                    self.pass = Some(Pass {
                        slot,
                        lead: place == 0,
                        time: r.time,
                    });
                }
                break;
            }
        }
        self.order.clone_from(&r.order);
    }
    fn update(&mut self, r: &Race, dt: f32) -> bool {
        self.held += dt;
        let active = |i: usize| valid(r, i);
        let Some(first) = r.order.iter().copied().find(|&i| active(i)) else {
            return false;
        };
        let current = active(self.subject);
        let event = self
            .pass
            .filter(|p| active(p.slot) && r.time - p.time < 1.8);
        let duration = match self.angle {
            Angle::Follow => 4.8,
            Angle::Outside => 3.8,
            Angle::Trackside => 1.15,
        };
        if current
            && (self.calm
                || (self.held < duration
                    && !event.is_some_and(|e| self.held > if e.lead { 1.8 } else { 3.1 })))
        {
            return true;
        }
        self.cuts += 1;
        // Bei ruhigem Rennverlauf ein dichtes Paar aus der Spitzengruppe suchen.
        self.subject = event.map(|p| p.slot).unwrap_or_else(|| {
            r.order
                .windows(2)
                .take(10)
                .filter(|pair| pair[0] != self.subject && active(pair[0]) && active(pair[1]))
                .min_by(|a, b| {
                    let gap = |pair: &[usize]| {
                        r.ships[pair[0]].progress(r.track.len)
                            - r.ships[pair[1]].progress(r.track.len)
                    };
                    gap(a).total_cmp(&gap(b))
                })
                .map_or(first, |pair| pair[0])
        });
        self.pass = None;
        self.held = 0.;
        let s = &r.ships[self.subject];
        // Die Aufnahme bleibt auf derselben Seite, auch beim Spurwechsel.
        self.side = if s.x > 0. { -1. } else { 1. };
        self.anchor = None;
        self.angle = if self.calm {
            Angle::Follow
        } else {
            match self.cuts % 3 {
                1 => Angle::Outside,
                2 if s.vs > 60. => {
                    let q = r.track.at(s.s + s.vs * 0.68);
                    if q.isle == 0.
                        && !q.gap
                        && q.k.abs() < 0.01
                        && q.t.dot(r.track.at(s.s).t) > 0.88
                    {
                        self.anchor = Some(q.pos + q.r * (q.half * 0.78) + q.u * 5.8);
                        Angle::Trackside
                    } else {
                        Angle::Outside
                    }
                }
                _ => Angle::Follow,
            }
        };
        true
    }
    fn view(&self, r: &Race, rect: [i32; 4]) -> View {
        let s = &r.ships[self.subject];
        let q = r.track.at(s.s + s.vs * r.lag);
        let target = r.pose(self.subject).pos;
        let focus = target + q.u * 0.55;
        let side = self.side;
        let width = (q.half - 1.4 - s.x * side).clamp(0., 9.5);
        let (_, _, normal, _) = surface(&r.track, s.s, s.x, 0.);
        let follow = target - q.t * 14. + normal * 4.3;
        let (cam, aim, fov) = match (self.angle, self.anchor) {
            (Angle::Outside, _) => (
                target
                    + q.r * side * width
                    + q.t * (7.5 - self.held * 2.7)
                    + q.u * (3.1 + (9.5 - width) * 0.45),
                focus,
                53.,
            ),
            (Angle::Trackside, Some(pos)) if (focus - pos).cross(q.u).length() > 4. => {
                (pos, focus, 54.)
            }
            _ => (follow, focus + q.t * 4., if self.calm { 63. } else { 57. }),
        };
        scene::camera(
            cam,
            aim,
            if self.angle == Angle::Follow {
                normal
            } else {
                q.u
            },
            fov,
            rect,
        )
    }
}

pub(super) struct Demo {
    pub(super) race: Race,
    elapsed: f64,
    director: Director,
}
impl Demo {
    pub(super) fn new(t: Arc<Track>, rng: &mut Rng, calm: bool) -> Self {
        let grid = grid::build(rng, Mode::Single, true, &Save::default(), 0, None);
        let mut race = Race::new(t, Mode::Single, LAPS, 2, &grid, (rng.next() * 1e6) as u32);
        race.rolling(0.);
        let director = Director::new(&race, calm);
        Self {
            race,
            elapsed: 0.,
            director,
        }
    }
    pub(super) fn subject(&self) -> usize {
        self.director.subject
    }
    pub(super) fn advance(&mut self, delta: f64) -> bool {
        self.elapsed += delta;
        if self.elapsed >= DURATION {
            return true;
        }
        let dt = simulation_delta(delta as f32);
        let r = &mut self.race;
        r.lag += dt;
        while r.lag >= DT {
            r.lag -= DT;
            r.step(&[Input::default(); 2], true);
            r.events.clear();
            self.director.observe(r);
        }
        !self.director.update(r, dt)
            || r.order
                .first()
                .is_some_and(|&i| r.ships[i].finish.is_some())
    }
    pub(super) fn scene(&self, sc: &mut Scene, rect: [i32; 4], nozzles: &[Vec<(Vec3, f32)>]) {
        let r = &self.race;
        let view = self.director.view(r, rect);
        sc.time = r.time + r.lag;
        if self.director.calm {
            sc.quality = 0;
        }
        for (i, s) in r.ships.iter().enumerate() {
            if s.state == State::Out {
                continue;
            }
            let p = r.pose(i);
            let m = model(p.right, p.up, p.fwd, p.pos);
            let lit =
                !self.director.calm && s.active() && p.pos.distance_squared(view.cam) < 140. * 140.;
            scene::ship(
                sc,
                s.craft,
                m,
                view.cam,
                if lit { &nozzles[s.craft] } else { &[] },
                0.45 + s.gas * 0.46,
            );
        }
        sc.views.push(view);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn real_pass_has_priority_and_retirement_is_not_a_pass() {
        let mut d = Demo::new(Arc::new(track::track(0)), &mut Rng(123), false);
        let r = &mut d.race;
        r.ships[1].s = r.ships[0].s + 1.;
        r.update_order();
        d.director.observe(r);
        assert!(d.director.pass.is_some_and(|p| p.lead && p.slot == 1));
        d.director.update(r, 2.);
        assert_eq!(d.director.subject, 1);
        r.ships[1].state = State::Out;
        r.update_order();
        d.director.observe(r);
        assert!(d.director.pass.is_none());
        assert!(d.director.update(r, 0.));
        assert_ne!(d.director.subject, 1);
        for s in &mut r.ships {
            s.state = State::Out;
        }
        assert!(!d.director.update(r, 0.));
    }
}

#[cfg(test)]
#[test]
fn calm_camera_never_cuts_away_from_a_valid_target() {
    let mut d = Demo::new(Arc::new(track::track(2)), &mut Rng(1234), true);
    for _ in 0..180 {
        let before = d.subject();
        if d.advance(0.125) {
            break;
        }
        if valid(&d.race, before) {
            assert_eq!(d.subject(), before);
        }
        assert_eq!(d.director.angle, Angle::Follow);
        let v = d.director.view(&d.race, [0, 0, 1280, 720]);
        assert!(v.cam.is_finite() && v.fwd.is_normalized());
    }
}

#[cfg(test)]
#[test]
fn director_covers_tracks_and_cannot_change_results() {
    for j in 0..TRACKS.len() {
        let t = Arc::new(track::track(j));
        let mut a = Demo::new(t.clone(), &mut Rng(750 + j as u32), false);
        let mut b = Demo::new(t, &mut Rng(750 + j as u32), true);
        for _ in 0..100 {
            assert_eq!(a.advance(0.125), b.advance(0.125));
            let v = a.director.view(&a.race, [0, 0, 1920, 1080]);
            assert!(
                v.cam.is_finite()
                    && v.focus.is_finite()
                    && v.fwd.is_normalized()
                    && v.up.is_normalized()
            );
            assert!(v.up.dot(v.fwd).abs() < 0.001);
            assert!(valid(&a.race, a.subject()));
            assert_eq!(a.race.order, b.race.order);
            for (p, q) in a.race.ships.iter().zip(&b.race.ships) {
                assert_eq!(
                    (p.craft, p.s, p.x, p.energy, p.vs, p.place),
                    (q.craft, q.s, q.x, q.energy, q.vs, q.place)
                );
            }
        }
        assert!(a.director.cuts >= 2);
    }
}
