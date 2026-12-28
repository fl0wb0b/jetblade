//! Datenblatt für Auswahl und Setup. Nur der unmodifizierte menschliche
//! Antrieb bei Vollgas, keine Zusagen über Geschwindigkeit im Rennen.
use super::{CRAFTS, Craft};
use std::sync::LazyLock;

pub(super) const N: usize = 5;
pub(super) const LABELS: [&str; N] = [
    "Zieltempo",
    "Beschleunigung",
    "Boost",
    "Haftung",
    "Panzerung",
];
pub(super) const FACTORY: f32 = 0.5;

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) struct Sheet {
    pub values: [f32; N],
    pub bars: [f32; N],
}

fn drive(c: &Craft, tune: f32) -> [f32; 2] {
    let [top, acc] = c.drive(tune);
    [top * 3.6, acc]
}

static RANGE: LazyLock<[[f32; 2]; 2]> = LazyLock::new(|| {
    let mut bounds = [[f32::MAX, f32::MIN]; 2];
    for c in &CRAFTS {
        for t in [0., 1.] {
            for (b, v) in bounds.iter_mut().zip(drive(c, t)) {
                b[0] = b[0].min(v);
                b[1] = b[1].max(v);
            }
        }
    }
    bounds
});

pub(super) fn normalize(v: f32, [min, max]: [f32; 2]) -> f32 {
    if max > min && v.is_finite() {
        ((v - min) / (max - min)).clamp(0., 1.)
    } else {
        0.5
    }
}

pub(super) fn sheet(c: &Craft, tune: f32) -> Sheet {
    let [top, acc] = drive(c, tune.clamp(0., 1.));
    let values = [top, acc, c.boost, c.grip, c.armor];
    let bars =
        std::array::from_fn(|i| normalize(values[i], RANGE.get(i).copied().unwrap_or([0., 1.])));
    Sheet { values, bars }
}
