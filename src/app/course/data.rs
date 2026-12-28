//! Daten für die Streckenwahl. Reihenfolge ist gleichzeitig die Cup-Reihenfolge.
use super::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Mark {
    Rock,
    Prism,
    Wind,
}
pub(super) struct Series {
    pub mark: Mark,
    pub light: Color32,
    pub dark: Color32,
    pub tracks: &'static [usize],
}
pub(super) const SERIES: [Series; CUPS.len()] = [
    Series {
        mark: Mark::Rock,
        light: Color32::from_rgb(255, 195, 94),
        dark: Color32::from_rgb(181, 92, 42),
        tracks: &[0, 1, 2, 3],
    },
    Series {
        mark: Mark::Prism,
        light: Color32::from_rgb(119, 242, 235),
        dark: Color32::from_rgb(117, 93, 222),
        tracks: &[4, 5, 6, 7],
    },
    Series {
        mark: Mark::Wind,
        light: Color32::from_rgb(255, 115, 102),
        dark: Color32::from_rgb(175, 46, 99),
        tracks: &[8, 9, 10, 11],
    },
];
macro_rules! shot {
    ($id:literal) => {
        include_bytes!(concat!("../../../assets/courses/", $id, ".jpg"))
    };
}
pub(super) const SHOTS: [&[u8]; TRACKS.len()] = [
    shot!("00"),
    shot!("01"),
    shot!("02"),
    shot!("03"),
    shot!("04"),
    shot!("05"),
    shot!("06"),
    shot!("07"),
    shot!("08"),
    shot!("09"),
    shot!("10"),
    shot!("11"),
];
pub(super) const BLURBS: [&str; TRACKS.len()] = [
    "Weite Bögen ziehen sich dicht über das offene Meer.",
    "Zwischen Hochhäusern geht es durch den Tunnel ans Wasser.",
    "Roter Fels rahmt den Looping vor der Schlucht ein.",
    "Über der Startgeraden kreuzt die beleuchtete Hochbahn.",
    "Eine lange Wendel führt hoch über das Bernsteinmeer.",
    "Enge Wechselkurven führen ins Eis und in die Röhre.",
    "Hinter den Wellen verschwindet die Bahn in der Röhre.",
    "Über roten Schluchten reißt die Fahrbahn zweimal ab.",
    "Rechte Winkel und ein Looping zwischen den Hafenkränen.",
    "Die Bahn schraubt sich durch die Gewitterfront.",
    "Weite Eisbögen führen auf eine offene Sprungkante zu.",
    "Die Wendel führt mitten ins Auge des Sturms.",
];
pub(super) fn km(m: f32) -> String {
    format!("{:.2} km", m / 1000.).replace('.', ",")
}
pub(super) fn laps(mode: Mode) -> Option<i32> {
    (mode != Mode::Knockout).then_some(LAPS)
}
pub(super) fn record(t: Option<f32>, estimate: bool) -> String {
    match t.filter(|v| v.is_finite() && *v > 0.) {
        Some(t) => format!("{}{}", if estimate { "~" } else { "" }, time(t)),
        None => "—".into(),
    }
}
pub(super) fn best(save: &Save, id: usize, trial: bool) -> [String; 2] {
    let rec = TRACKS
        .get(id)
        .and_then(|d| save.records.get(&rec_key(d.name)));
    let race = rec.and_then(|r| if trial { r.time_trial_best() } else { r.race });
    [
        record(race, trial && rec.is_some_and(|r| r.time_trial.is_none())),
        record(rec.and_then(|r| r.lap), false),
    ]
}

pub(super) struct Route {
    pub tr: Arc<Track>,
    pub map: std::cell::RefCell<Option<(Rect, f32, hud::map::Projection)>>,
    pub low: f32,
    pub high: f32,
    pub rank: &'static str,
    pub character: String,
}
impl Route {
    pub fn new(tr: Track) -> Self {
        let s = &tr.samples;
        let (mut low, mut high) = (f32::MAX, f32::MIN);
        let mut bend = 0.;
        let mut narrow = 0;
        let mut exposed = 0;
        let mut inverted = false;
        for q in s {
            low = low.min(q.pos.y);
            high = high.max(q.pos.y);
            bend += q.kv.length() * tr.step;
            narrow += (q.half < 15.25) as usize;
            exposed += (!q.rail || q.gap) as usize;
            inverted |= q.u.y < 0.;
        }
        let n = s.len() as f32;
        let turns = bend * 1000. / tr.len;
        let score = turns
            + 2. * narrow as f32 / n
            + 4. * exposed as f32 / n
            + if inverted { 0.6 } else { 0. };
        let rank = if score < 2.6 {
            "Leicht"
        } else if score < 4.2 {
            "Mittel"
        } else {
            "Schwer"
        };
        let mut tags = vec![if turns < 1.6 {
            "Weite Bögen"
        } else if turns < 2.6 {
            "Kurvig"
        } else {
            "Technisch"
        }];
        for (on, label) in [
            (s.iter().any(|q| q.t.y.abs() > 0.95), "Looping"),
            (s.iter().any(|q| q.gap), "Sprunglücke"),
            (s.iter().any(|q| q.k * q.half > 3.), "Röhre"),
            (s.iter().any(|q| q.k < 0.), "Säule"),
            (s.iter().any(|q| q.tunnel), "Tunnel"),
            (inverted, "Überkopf"),
            (s.iter().any(|q| q.isle > 0.), "Gabelung"),
            (narrow > 0, "Engstellen"),
        ] {
            if on && tags.len() < 3 {
                tags.push(label);
            }
        }
        Self {
            map: Default::default(),
            low,
            high,
            rank,
            character: tags.join("  ·  "),
            tr: Arc::new(tr),
        }
    }
    pub fn distance(&self, mode: Mode) -> String {
        laps(mode).map_or_else(|| format!("max. {LIMIT} s"), |n| km(self.tr.len * n as f32))
    }
}
