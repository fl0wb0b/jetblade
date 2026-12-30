//! Ein Streckenband pro Viewport. Höhenreihenfolge und Projektion ändern
//! sich nur bei einer neuen Strecke oder einer Größenänderung.
use crate::sim::{Race, State};
use crate::track::Track;
use crate::ui::{GOLD, INK, MINT, PAPER, RED, W, a};
use eframe::egui::{self, Color32, Mesh, Pos2, Rect, Shape, Stroke, Vec2, pos2, vec2};
use std::sync::Arc;

const N: usize = 256;
const GHOST: Color32 = Color32::from_rgb(157, 198, 255);

pub(in crate::app) struct Projection {
    rect: Rect,
    origin: Pos2,
    scale: f32,
    band: Arc<Mesh>,
    start: [Pos2; 2],
}

fn flat(t: &Track, s: f32) -> Vec2 {
    let p = t.at(s).pos;
    vec2(p.x, p.z)
}

impl Projection {
    pub(in crate::app) fn new(t: &Track, rect: Rect, z: f32) -> Self {
        let step = t.len / N as f32;
        let pts: Vec<_> = (0..N).map(|i| t.at(i as f32 * step).pos).collect();
        let mut bounds = Rect::NOTHING;
        for p in &pts {
            bounds.extend_with(pos2(p.x, p.z));
        }
        let scale =
            (rect.width() / bounds.width().max(1.0)).min(rect.height() / bounds.height().max(1.0));
        let origin = rect.center() - bounds.center().to_vec2() * scale;
        let point = |i: usize| {
            let p = pts[i % N];
            origin + vec2(p.x, p.z) * scale
        };
        let normal = |i: usize| (point(i + 1) - point(i + N - 1)).normalized().rot90();
        let mut band = Mesh::default();
        for i in 0..N {
            let n = normal(i);
            // Dunkler Rand trennt Brücken und Unterführungen. Äußere Kante ausblenden.
            for (offset, c) in [
                (-4.8, Color32::TRANSPARENT),
                (-3.7, INK),
                (-2.6, INK),
                (-1.6, PAPER),
                (1.6, PAPER),
                (2.6, INK),
                (3.7, INK),
                (4.8, Color32::TRANSPARENT),
            ] {
                band.colored_vertex(point(i) + n * offset * z, c);
            }
        }
        let mut order: Vec<_> = (0..N).collect();
        let height = |i: usize| pts[i].y + pts[(i + 1) % N].y;
        order.sort_unstable_by(|&i, &j| height(i).total_cmp(&height(j)));
        for i in order {
            let (a, b) = ((i * 8) as u32, (((i + 1) % N) * 8) as u32);
            for k in 0..7 {
                band.add_triangle(a + k, b + k, a + k + 1);
                band.add_triangle(a + k + 1, b + k, b + k + 1);
            }
        }
        let mark = normal(0) * 10.0 * z;
        Self {
            rect,
            origin,
            scale,
            band: Arc::new(band),
            start: [point(0) - mark, point(0) + mark],
        }
    }

    /// Vorschau ohne Race. Tangente in positiver Streckenrichtung.
    pub(in crate::app) fn preview(
        &self,
        k: &crate::ui::Ink,
        t: &Track,
        phase: f32,
        accent: Color32,
    ) {
        k.p.add(Shape::Mesh(self.band.clone()));
        k.p.line_segment(self.start, Stroke::new(7. * k.k, INK));
        k.p.line_segment(self.start, Stroke::new(3. * k.k, accent));
        let s = phase * t.len;
        let p = self.pos(t, s);
        let mut d = self.pos(t, s + 16.) - self.pos(t, s - 16.);
        if d.length_sq() < 0.001 {
            d = self.pos(t, s + 55.) - p;
        }
        let dir = d.normalized() * k.k;
        let side = dir.rot90() * 7.;
        k.p.add(Shape::convex_polygon(
            vec![p + dir * 11., p - dir * 8. + side, p - dir * 8. - side],
            accent,
            Stroke::new(2. * k.k, INK),
        ));
    }

    fn pos(&self, t: &Track, s: f32) -> Pos2 {
        self.origin + flat(t, s) * self.scale
    }
}

#[derive(Default)]
pub(super) struct Map(Option<Projection>);

impl Map {
    pub fn draw(
        &mut self,
        labels: super::Labels,
        rect: Rect,
        r: &Race,
        player: usize,
        ghost: Option<f32>,
    ) {
        let k = labels.ink;
        let z = k.k;
        let t = &r.track;
        if self.0.as_ref().is_none_or(|q| q.rect != rect) {
            self.0 = Some(Projection::new(t, rect, z));
        }
        let map = self.0.as_ref().unwrap();
        k.p.add(Shape::Mesh(map.band.clone()));
        k.p.line_segment(map.start, Stroke::new(6. * z, INK));
        k.p.line_segment(map.start, Stroke::new(3. * z, RED));
        let own = r
            .ships
            .iter()
            .find(|s| s.human == Some(player) && s.state != State::Out)
            .map(|s| map.pos(t, s.s));
        let mut packed = 0;
        for &idx in r.order.iter().rev() {
            let s = &r.ships[idx];
            if s.human.is_none() && s.state != State::Out {
                let lead = s.place == 1 && r.mode != crate::sim::Mode::Knockout;
                let pos = map.pos(t, s.s);
                // Mitspieler aus dem Netz
                if s.seat.is_some() {
                    k.p.circle(pos, 6.5 * z, MINT, Stroke::new(2. * z, INK));
                    continue;
                }
                if own.is_some_and(|c| c.distance_sq(pos) < (10. * z).powi(2)) {
                    packed += 1;
                }
                k.p.circle(
                    pos,
                    if lead { 4.8 } else { 3.4 } * z,
                    if lead { GOLD } else { a(PAPER, 0.96) },
                    Stroke::new(1.6 * z, INK),
                );
            }
        }
        // Im Pulk bleiben die echten Koordinaten erhalten. Das Schild zählt
        // nur KI-Marker innerhalb des eigenen Symbols, keine entfernten Fahrer.
        if packed >= 4
            && let Some(c) = own
        {
            let sign = if c.x < rect.center().x { 1.0 } else { -1.0 };
            let at = c + vec2(sign * 36., 0.) * z;
            k.p.line_segment([c, at], Stroke::new(z, INK));
            k.skew(
                Rect::from_center_size(at, vec2(43., 23.) * z),
                a(INK, labels.opacity),
            );
            labels.draw(
                at,
                egui::Align2::CENTER_CENTER,
                &format!("×{packed}"),
                W::Bold,
                18.,
                PAPER,
            );
        }
        // Beide Marker bleiben bei identischen Gleitern unterscheidbar.
        for own in [false, true] {
            for s in &r.ships {
                let Some(h) = s.human else { continue };
                if (h == player) != own || s.state == State::Out {
                    continue;
                }
                let center = map.pos(t, s.s);
                let col = if h == 0 { RED } else { MINT };
                if own {
                    let dir = (flat(t, s.s + 2.0) - flat(t, s.s - 2.0)).normalized() * z;
                    let wing = dir.rot90() * 8.0;
                    k.p.add(Shape::convex_polygon(
                        vec![
                            center + dir * 12.,
                            center - dir * 8. + wing,
                            center - dir * 8. - wing,
                        ],
                        col,
                        Stroke::new(2. * z, INK),
                    ));
                } else {
                    k.p.circle(center, 8.5 * z, col, Stroke::new(2. * z, INK));
                }
            }
        }
        if let Some(s) = ghost {
            let c = map.pos(t, s);
            let d = 12. * z;
            let diamond = [
                c + vec2(0., -d),
                c + vec2(d, 0.),
                c + vec2(0., d),
                c - vec2(d, 0.),
            ];
            for (w, color) in [(5., INK), (2.8, GHOST)] {
                k.p.add(Shape::closed_line(
                    diamond.to_vec(),
                    Stroke::new(w * z, color),
                ));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn projection_closes_at_the_start_on_every_course() {
        for i in 0..crate::track::TRACKS.len() {
            let t = crate::track::track(i);
            let area = Rect::from_min_size(pos2(33., 71.), vec2(180., 128.));
            let map = Projection::new(&t, area, 1.);
            assert!(map.band.is_valid());
            assert!(
                map.pos(&t, t.len)
                    .distance(map.start[0].lerp(map.start[1], 0.5))
                    < 0.01
            );
            for j in 0..N {
                let p = map.pos(&t, t.len * j as f32 / N as f32);
                assert!(area.expand(0.1).contains(p));
            }
        }
    }

    #[test]
    fn markers_use_driver_progress_and_reuse_only_the_static_band() {
        let mut r = super::super::tests::race(crate::sim::Mode::Duel, 30);
        let mut map = Map::default();
        let ctx = egui::Context::default();
        let rect = Rect::from_min_size(pos2(40., 40.), vec2(180., 128.));
        for (i, s) in r.ships.iter_mut().enumerate() {
            s.s = i as f32 * r.track.len / 30.;
        }
        r.ships[29].state = State::Out;
        let mut render = |race: &Race, rect| {
            let mut frame = ctx.run_ui(Default::default(), |ui| {
                let p = ui.ctx().layer_painter(egui::LayerId::background());
                let k = crate::ui::Ink { p: &p, k: 1. };
                map.draw(
                    super::super::Labels {
                        ink: &k,
                        opacity: 1.0,
                    },
                    rect,
                    race,
                    0,
                    None,
                );
            });
            frame.textures_delta.clear();
            let projection = map.0.as_ref().unwrap();
            let circles: Vec<_> = frame
                .shapes
                .iter()
                .filter_map(|s| match &s.shape {
                    Shape::Circle(c) => Some(c),
                    _ => None,
                })
                .collect();
            // Der eigene Pfeil ist kein Kreis. P2 ist auch mit gleichem Gleiter mint.
            assert_eq!(circles.len(), 28);
            for s in &race.ships[1..29] {
                assert!(
                    circles
                        .iter()
                        .any(|c| c.center.distance(projection.pos(&race.track, s.s)) < 0.001)
                );
            }
            assert_eq!(circles.last().unwrap().fill, MINT);
            projection.band.clone()
        };
        let first = render(&r, rect);
        r.ships[1].s += 250.;
        assert!(Arc::ptr_eq(&first, &render(&r, rect)));
        assert!(!Arc::ptr_eq(&first, &render(&r, rect.expand(20.))));
    }
}
