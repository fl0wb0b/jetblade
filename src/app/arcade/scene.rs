use super::*;

pub(super) fn camera(cam: Vec3, focus: Vec3, up: Vec3, fov: f32, rect: [i32; 4]) -> View {
    let fwd = (focus - cam).normalize_or(Vec3::Z);
    let right = fwd.cross(up).normalize_or(fwd.any_orthonormal_vector());
    View {
        cam,
        focus,
        up: right.cross(fwd),
        fwd,
        fov,
        rect,
        flow: Vec3::ZERO,
        warn: 0.,
        skip: None,
    }
}

pub(super) fn ship(
    sc: &mut Scene,
    craft: usize,
    m: Mat4,
    eye: Vec3,
    nozzles: &[(Vec3, f32)],
    power: f32,
) {
    sc.ships.push(ShipDraw {
        edge: Default::default(),
        craft,
        model: m,
        hurt: 0.,
        visible: true,
    });
    if nozzles.is_empty() {
        return;
    }
    let glow = Vec3::from(CRAFTS[craft].glow);
    let back = -m.z_axis.truncate();
    sc.glows.push((
        m.transform_point3(Vec3::new(0., 0.4, -3.6)),
        4.,
        glow * power,
    ));
    if sc.sparks.is_empty() {
        sc.sparks.push(Vec::with_capacity(1024));
    }
    for &(p, rad) in nozzles {
        flame(
            &mut sc.sparks[0],
            eye,
            m.transform_point3(p),
            back,
            rad,
            power,
            glow,
        );
    }
}
fn offset(view: &mut View, main: f32) {
    let aspect = view.rect[2] as f32 / view.rect[3].max(1) as f32;
    let across = view.fwd.cross(view.up);
    let scale = (0.5 * view.fov.to_radians()).tan();
    let shift = (view.up * 0.16).lerp(across * -0.31 * aspect.min(2.2), main);
    view.fwd = (view.fwd + shift * scale).normalize_or(view.fwd);
}

impl Arcade {
    pub(in crate::app) fn scene(
        &self,
        sc: &mut Scene,
        px: [u32; 2],
        browser: &course::Browser,
        nozzles: &[Vec<(Vec3, f32)>],
        save: &Save,
    ) {
        sc.time = self.clock;
        sc.flash = 0.;
        sc.fade = 1.;
        let rect = [0, 0, px[0] as i32, px[1] as i32];
        if let Some(d) = &self.demo {
            d.scene(sc, rect, nozzles);
            return;
        }
        if self.still(save) || self.preview.active != Some(self.route) {
            return;
        }
        let compact = save.arcade.quality == MenuQuality::Compact;
        if compact {
            sc.quality = sc.quality.min(1);
        }
        let tr = browser.track(self.route);
        let t = self.reel.seconds * if compact { 0.52 } else { 1. };
        let hero = (self.hero
            + match self.reel.live {
                Solo => 15,
                Hangar => 2,
                Pair => 5,
                Chase => 4,
                Pack => 8,
                _ => 0,
            })
            % CRAFTS.len();
        let kind = self.reel.live;
        let ease = track::smooth(0., 1., self.entry);
        let framing = if self.main { ease } else { 1. - ease };
        if kind == Hangar {
            sc.showroom = true;
            let a = 0.73 + t * 0.16;
            let f = Vec3::new(a.sin(), 0., a.cos());
            let m = model(f.cross(Vec3::Y), Vec3::Y, f, Vec3::Y * 1.35);
            let mut view = camera(Vec3::new(0., 5.2, 14.4), Vec3::Y * 1.2, Vec3::Y, 32., rect);
            offset(&mut view, framing);
            ship(sc, hero, m, view.cam, &nozzles[hero], 0.42);
            sc.views.push(view);
            return;
        }
        if kind == Fly {
            sc.views
                .push(course::fly(tr, Some(self.route), t * 0.5, rect));
            return;
        }
        let (s, x, back, side, high, fov, count) = match kind {
            Hero => (
                42. + t * 9.,
                0.,
                -7.5,
                5.9 - 0.42 * t.min(8.),
                2.1 + 0.55 * (t * 0.6).sin(),
                34.,
                1,
            ),
            Traffic => (115. + t * 8., 0., 5., -10., 3.1, 52., 8),
            Grid if compact => (
                -14. - 9. * (3.5 + 2. * (t * 0.32).sin()),
                0.,
                24.,
                2.2,
                7.5,
                50.,
                8,
            ),
            Grid => (
                -14. - 9. * (7. + 4. * (t * 0.32).sin()),
                0.,
                24.,
                2.2,
                7.5,
                50.,
                16,
            ),
            Pair => (t * 112., 0., 19.4, 0., 5.6, 49., 2),
            Solo => (t * 135., 0., 9.2, 3.8, 2.7, 43., 1),
            Pack => (t * 131., -1., 12., -2., 4., 53., 12),
            _ => (t * 146., -1.4, 10.5, 3.6, 3.3, 50., 7),
        };
        let (at, f, u, r) = surface(tr, s, x, 0.72);
        let aspect = px[0] as f32 / px[1].max(1) as f32;
        let distance = (1.55 / aspect).clamp(1., 1.45);
        let eye = at + (-f * back + r * side) * distance + u * high;
        let mut view = camera(eye, at + u * 0.38, u, fov, rect);
        offset(&mut view, framing);
        let count = if compact {
            count.min(if kind == Grid { 8 } else { 4 })
        } else {
            count
        };
        for j in 0..count {
            let k = j as f32;
            let (metres, lane) = match kind {
                Grid => {
                    // Feste Zuordnung auch beim Schwenk im kompakten Profil.
                    let slot = j;
                    let m = -14. - slot as f32 * 9.;
                    (m, if slot % 2 == 0 { -0.42 } else { 0.42 } * tr.at(m).half)
                }
                Traffic => (
                    s + ((t * 103. + k * 31.).rem_euclid(248.) - 124.),
                    [-4., 1., 6.][j % 3],
                ),
                Pair => (s, if j == 0 { -3.6 } else { 3.6 }),
                Hero | Solo => (s, x),
                _ if j == 0 => (s, x),
                _ => {
                    let step = if kind == Pack { 5.5 } else { 10. };
                    (
                        s + k * step + 3.3 * (t * 1.6 + k).sin(),
                        [1., 6.4, -5.7][j % 3] + (t + k).sin(),
                    )
                }
            };
            let q = tr.at(metres);
            let lane = if q.isle > 0. {
                (q.isle + 2.5).max(lane.abs()).copysign(lane)
            } else {
                lane
            };
            let (p, f, u, r) = surface(tr, metres, lane, 0.7 + 0.06 * (t * 2. + k).sin());
            let id = (hero + j * 7) % CRAFTS.len();
            let power = if matches!(kind, Hero | Grid) {
                0.44
            } else {
                0.96
            };
            ship(sc, id, model(r, u, f, p), eye, &nozzles[id], power);
        }
        sc.views.push(view);
    }
}
