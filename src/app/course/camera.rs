//! Die Kamera folgt dem lokalen Bahnrahmen auch in Röhren und Loopings.
//! Vollständige Runde ohne Schnitt. Keine Abhängigkeit von Race oder Spiel-RNG.
use crate::{render::View, track::Track};
use std::f32::consts::TAU;

pub(super) fn fly(tr: &Track, id: usize, seconds: f32, rect: [i32; 4]) -> View {
    // Einstieg in Metern, danach periodische Wechsel von Höhe und Seite.
    let starts = [
        515., 1030., 570., 680., 175., 480., 680., 925., 995., 135., 1280., 1210.,
    ];
    let start = starts.get(id).copied().unwrap_or(180.);
    let s = (start + seconds * 23.).rem_euclid(tr.len);
    let phase = TAU * s / tr.len;
    let q = tr.at(s);
    // Über dem Wegweiser (Oberkante 6,8 m), unter den Querträgern (9,98 m).
    // Weiche Rampe vor und hinter Inseln, unabhängig vom Öffnungswinkel.
    let mut high = 0_f32;
    for j in -8..=8 {
        let d = j as f32 * 15.;
        let island = crate::track::smooth(0., 0.4, tr.at(s + d).isle);
        high = high.max(island * (1. - crate::track::smooth(30., 120., d.abs())));
    }
    // Treibinsel: im Auslauf des Loopings mehr Abstand zum querenden Mesh halten.
    let lift = if id == 4 {
        1.45 * (1. - crate::track::smooth(18., 105., (s - 767.).abs()))
    } else {
        0.
    };
    let base = 6.4 + 1.6 * (phase * 7.).cos() + lift;
    let height = base + (8.38 - base) * high;
    let lateral = 2.8 * (phase * 5.).sin() * (1. - high);
    let cam = q.pos + q.u * height + q.r * lateral;
    let focus = tr.at(s + 54.).pos + q.u * 2.7;
    let fwd = (focus - cam).normalize();
    View {
        cam,
        focus,
        fwd,
        up: q.u,
        fov: 57. + 3. * (phase * 3.).sin(),
        rect,
        flow: glam::Vec3::ZERO,
        warn: 0.,
        skip: None,
    }
}
