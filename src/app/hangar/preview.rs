use super::*;

/// Um die Hochachse rotierender Hüllzylinder. Die Kamera hält über die
/// ganze Umdrehung dieselbe Distanz, auch bei asymmetrischen Gleitern.
#[derive(Clone, Copy)]
pub(super) struct Bounds {
    center: Vec3,
    radius: f32,
    half: f32,
}
impl Bounds {
    pub(super) fn measure(mesh: &craft::Mesh) -> Self {
        let (lo, hi) = mesh.v.iter().fold((Vec3::MAX, Vec3::MIN), |(lo, hi), v| {
            let p = Vec3::from(v.p);
            (lo.min(p), hi.max(p))
        });
        let center = (hi + lo) * 0.5;
        let radius = mesh
            .v
            .iter()
            .map(|v| {
                let p = Vec3::from(v.p) - center;
                p.x.hypot(p.z)
            })
            .fold(0., f32::max);
        Self {
            center,
            radius,
            half: (hi.y - lo.y) * 0.5,
        }
    }

    pub(super) fn camera(self, aspect: f32) -> (Vec3, Vec3, f32) {
        let fov = 23_f32;
        let slope = (fov.to_radians() * 0.5).tan() * 0.93;
        let (s, c) = (0.62 / aspect.sqrt()).clamp(0.31, 0.5).sin_cos();
        // Abstand zur vorderen, oberen und unteren Grenze des Sichtkegels.
        let x = self.radius * c.hypot(1. / (slope * aspect)) + self.half * s;
        let y = |k: f32| self.radius * (c - s * k).abs() + self.half * (s + c * k).abs();
        let distance = x.max(y(1. / slope)).max(y(-1. / slope));
        let focus = Vec3::Y * (self.half + 0.52);
        (focus + Vec3::new(0., s, c) * distance, focus, fov)
    }
}

impl Hangar {
    pub(in crate::app) fn scene(
        &self,
        sc: &mut Scene,
        px: [u32; 2],
        save: &Save,
        duel: bool,
        tuning: bool,
        nozzles: &[Vec<(Vec3, f32)>],
    ) {
        let l = Layout::new(
            Rect::from_min_size(Pos2::ZERO, vec2(px[0] as f32, px[1] as f32)),
            duel,
            tuning,
        );
        sc.showroom = true;
        sc.flash = 0.;
        sc.fade = 1.;
        for h in 0..l.players() {
            let id = save.craft[h];
            let rect = l.preview(h);
            let w = rect.width().round().max(1.) as i32;
            let height = rect.height().round().max(1.) as i32;
            let bounds = self.bounds[id];
            let (cam, focus, fov) = bounds.camera(w as f32 / height as f32);
            let (sin, cos) = self.angle.sin_cos();
            let f = Vec3::new(sin, 0., cos);
            let r = f.cross(Vec3::Y);
            let origin =
                focus - r * bounds.center.x - Vec3::Y * bounds.center.y - f * bounds.center.z;
            let m = model(r, Vec3::Y, f, origin);
            sc.ships.push(ShipDraw {
                edge: Default::default(),
                craft: id,
                model: m,
                hurt: 0.,
                visible: true,
            });
            let glow = Vec3::from(CRAFTS[id].glow);
            sc.glows.push((origin - f * 3.5, 4., glow * 0.75));
            if sc.sparks.len() <= h {
                sc.sparks.push(Vec::new());
            }
            for &(n, rad) in &nozzles[id] {
                flame(
                    &mut sc.sparks[h],
                    cam,
                    m.transform_point3(n),
                    -f,
                    rad,
                    0.48,
                    glow,
                );
            }
            sc.views.push(View {
                cam,
                focus,
                up: Vec3::Y,
                fwd: (focus - cam).normalize(),
                fov,
                rect: [
                    rect.left().round() as i32,
                    px[1] as i32 - rect.bottom().round() as i32,
                    w,
                    height,
                ],
                flow: Vec3::ZERO,
                warn: 0.,
                skip: None,
            });
        }
    }
}
