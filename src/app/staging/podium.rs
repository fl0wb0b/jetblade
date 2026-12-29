use super::*;
use crate::craft::{M_GLOW, M_METAL, M_PAINT};

fn base(rank: usize) -> Vec3 {
    // Reihenfolge der Daten 1, 2, 3. Im Kamerabild steht der Sieger in der Mitte.
    [
        Vec3::new(0., 3.2, 0.),
        Vec3::new(-8.6, 1.8, 0.),
        Vec3::new(8.6, 1., 0.),
    ][rank]
}
fn stage_world(count: usize, col: Color32) -> World {
    let mut room = world::showroom();
    let m = &mut room.solid;
    let [r, g, b, _] = col.to_array();
    let light = Vec3::new(r as f32, g as f32, b as f32) / 255.;
    let rim = light * light;
    room.look.acc_a = rim;
    room.look.fog = 0.005;
    let black = Vec3::new(0.018, 0.038, 0.073);
    for rank in 0..count {
        let v = base(rank);
        let glow = if rank == 0 { rim * 1.6 } else { rim * 0.68 };
        m.boxed(
            v - Vec3::Y * (v.y + 0.5) * 0.5,
            Vec3::new(4.14, (v.y + 0.5) * 0.5, 4.1),
            black,
            M_METAL,
        );
        for (height, depth, paint, mat) in [
            (0., 0.07, glow, M_GLOW),
            (0.14, 0.065, black, M_PAINT),
            (0.24, 0.03, glow, M_GLOW),
        ] {
            m.boxed(
                v + Vec3::Y * height,
                Vec3::new(4.18, depth, 4.13),
                paint,
                mat,
            );
        }
        m.boxed(
            v + Vec3::Y * 0.29,
            Vec3::new(4.06, 0.04, 4.),
            Vec3::new(0.065, 0.1, 0.15),
            M_PAINT,
        );
        for j in 0..64 {
            let (s, c) = (j as f32 * std::f32::consts::TAU / 64.).sin_cos();
            let d = Vec3::new(s, 0., c);
            m.oriented_box(
                v + d * 3.67 + Vec3::Y * 0.35,
                d.cross(Vec3::Y) * 0.15,
                Vec3::Y * 0.014,
                d * if j % 4 == 0 { 0.24 } else { 0.06 },
                glow,
                M_GLOW,
            );
        }
        for j in 0..=rank {
            m.boxed(
                v + Vec3::new((j as f32 - rank as f32 * 0.5) * 0.49, -0.6, 4.12),
                Vec3::new(0.15, 0.36, 0.025),
                glow,
                M_GLOW,
            );
        }
    }
    for i in -17i32..=17 {
        let p = Vec3::new(i as f32 * 1.26, 4., -13.);
        let h = 2. + (i as f32 * 0.7).cos() * 1.7;
        m.boxed(p, Vec3::new(0.59, 8., 0.26), black, M_METAL);
        m.boxed(
            p + Vec3::Z * 0.28,
            Vec3::new(0.06, h, 0.015),
            rim * 0.68,
            M_GLOW,
        );
    }
    room
}
impl App {
    fn winners(&self) -> Vec<usize> {
        if let Some(c) = &self.cup {
            ranking(&c.points)[..3].to_vec()
        } else {
            let r = self.race.as_ref().unwrap();
            vec![r.ships[r.order[0]].craft]
        }
    }
    pub(super) fn open_awards(&mut self) {
        self.stage.show(Page::Awards);
        // Die Ergebnistafeln ersetzen die geladene Welt nicht. Bei einer
        // Wiederholung derselben Ehrung bleibt das Podium auf der GPU.
        if !self.stage.seen {
            self.gpu.lock().unwrap().pending = Some(stage_world(self.winners().len(), self.accent()));
        }
    }
    pub(in crate::app) fn award_scene(&self, sc: &mut Scene, px: [u32; 2]) {
        let ids = self.winners();
        let single = ids.len() == 1;
        let t = if self.save.reduced_motion || self.save.presentation.awards == Length::Minimal {
            0.
        } else {
            self.stage.elapsed
        };
        sc.fade = 1.;
        sc.time = t;
        sc.flash = 0.;
        let aspect = px[0] as f32 / px[1].max(1) as f32;
        let distance = if single { 17. } else { 32. } * (1.71 / aspect.max(0.1)).max(1.);
        let focus = Vec3::Y * if single { 3.4 } else { 2.8 };
        let cam = focus
            + Vec3::new(
                1.6 * (t * 0.55).sin(),
                distance * 0.29,
                distance + (t * 0.6).cos(),
            );
        sc.views.push(View {
            cam,
            focus,
            fwd: (focus - cam).normalize(),
            up: Vec3::Y,
            fov: 32.,
            rect: [0, 0, px[0] as i32, px[1] as i32],
            flow: Vec3::ZERO,
            warn: 0.,
            skip: None,
        });
        if sc.sparks.is_empty() {
            sc.sparks.push(Vec::new());
        }
        for (rank, id) in ids.into_iter().enumerate() {
            let angle = if rank == 2 { 0.7 } else { -0.7 } + 0.2 * (t * 0.6).sin();
            let (s, c) = angle.sin_cos();
            let f = Vec3::new(s, 0., c);
            let origin = base(rank) + Vec3::Y * (1.48 + 0.09 * (t * 1.4).sin());
            let m = model(f.cross(Vec3::Y), Vec3::Y, f, origin);
            sc.ships.push(ShipDraw {
                edge: Default::default(),
                craft: id,
                model: m,
                hurt: 0.,
                visible: true,
            });
            let glow = Vec3::from(CRAFTS[id].glow);
            sc.glows.push((origin - f * 2.7, 4., glow * 0.75));
            for &(n, rad) in &self.nozzles[id] {
                flame(
                    &mut sc.sparks[0],
                    cam,
                    m.transform_point3(n),
                    -f,
                    rad,
                    0.36,
                    glow,
                );
            }
        }
    }
    pub(super) fn award_overlay(&self, k: &Ink, l: Layout, full: Rect) {
        let Some(r) = &self.race else { return };
        k.fade_y(full.split_top_bottom_at_fraction(0.3).0, BASE, a(BASE, 0.));
        k.fade_y(full.split_top_bottom_at_fraction(0.60).1, a(BASE, 0.), BASE);
        self.banner(
            k,
            l,
            if self.cup.is_some() {
                "Siegerehrung"
            } else {
                "Rennsieg"
            },
            if self.cup.is_some() {
                "Meisterschaft"
            } else {
                &r.track.name
            },
        );
        let w = l.width();
        for (rank, id) in self.winners().into_iter().enumerate() {
            let x = w * 0.5 + base(rank).x * w * 0.031;
            let col = if rank == 0 { GOLD } else { self.accent() };
            let y = if rank == 0 { 482. } else { 517. };
            let rect = l.rect(x - 171., y, 342., 116.);
            panel(k, rect, col);
            self.hangar
                .portrait(k, id, l.rect(x - 161., y + 8., 100., 100.));
            let p = |v| xy(l, x - 49., y + v);
            let sub = self.cup.as_ref().map_or_else(
                || clock(r.ships[r.order[0]].finish),
                |c| format!("{} Punkte", c.points[id]),
            );
            text(
                k,
                p(24.),
                LEFT,
                &format!("Platz {}    /    {sub}", rank + 1),
                18.,
                col,
            );
            let guest = self.online.name(r.ships[r.order[0]].seat);
            name(k, p(58.), LEFT, guest.unwrap_or(CRAFTS[id].pilot), 28., 207., PAPER);
            fit_text(k, p(91.), LEFT, CRAFTS[id].name, 19., 206., STEEL);
        }
        for h in 0..if r.mode == Mode::Duel { 2 } else { 1 } {
            let s = &r.ships[self.me(h)];
            let result = if let Some(c) = &self.cup {
                format!(
                    "Cup-Platz {}   ·   {} Punkte",
                    c.position(s.craft),
                    c.points[s.craft]
                )
            } else if s.finish.is_none() {
                "Ausgeschieden".into()
            } else {
                format!("Platz {}", s.place)
            };
            text(
                k,
                xy(l, 25. + h as f32 * 317., 680.),
                LEFT,
                &format!("P{}    /    {result}", h + 1),
                21.,
                PLAYER[h],
            );
        }
        text(
            k,
            xy(l, w - 24., 680.),
            RIGHT,
            "Enter / A / Klick    Zur Wertung",
            19.,
            PAPER,
        );
    }
}

#[test]
fn podium_mesh_and_rank_mapping() {
    assert!(base(1).x < base(0).x && base(2).x > base(0).x);
    assert!(base(0).y > base(1).y && base(1).y > base(2).y);
    for cup in 0..CUPS.len() {
        let w = stage_world(3, course::color(cup));
        assert!(w.solid.v.iter().all(|v| Vec3::from(v.p).is_finite()));
        assert!(w.solid.i.iter().all(|&i| (i as usize) < w.solid.v.len()));
    }
}
