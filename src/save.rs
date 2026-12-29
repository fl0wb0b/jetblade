//! Spielstand: Bestzeiten, Geister, Einstellungen.
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

mod arcade;
pub use arcade::{ArcadeSettings, DELAYS, MenuQuality};
mod presentation;
pub use presentation::{Length, Presentation};

const FILE: &str = "spielstand.json";
pub const MAX_GHOST_FRAMES: usize = 20_000;

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct Record {
    pub race: Option<f32>,
    pub lap: Option<f32>,
    /// Exakte Zeitfahr-Bestzeit, unabhängig von Rennen gegen Gegner.
    pub time_trial: Option<f32>,
    /// Strecke, Querlage, Höhe, Gierwinkel mit 30 Bildern je Sekunde
    pub ghost: Vec<[f32; 4]>,
    pub ghost_craft: usize,
}

impl Record {
    pub fn time_trial_best(&self) -> Option<f32> {
        // Alte Spielstände haben nur den 30-Hz-Geist. Dessen Länge liefert
        // eine Näherung (auf rund 1/30 s), bis eine neue Bestzeit entsteht.
        self.time_trial.or_else(|| {
            (self.ghost.len() >= 2 && self.ghost.len() < MAX_GHOST_FRAMES)
                .then(|| self.ghost.len() as f32 / 30.0)
        })
    }

    pub fn record_time_trial(&mut self, time: f32, craft: usize, ghost: Vec<[f32; 4]>) -> bool {
        if !time.is_finite() || time <= 0.0 || self.time_trial_best().is_some_and(|best| time >= best) {
            return false;
        }
        self.time_trial = Some(time);
        self.ghost_craft = craft.min(29);
        self.ghost = if ghost.len() >= 2 && ghost.len() < MAX_GHOST_FRAMES { ghost } else { vec![] };
        true
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HudStyle {
    Classic,
    Minimal,
    #[default]
    #[serde(other)]
    Modern,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(from = "StoredHud")]
pub struct HudSettings {
    pub style: HudStyle,
    pub size: u8,
    pub background_opacity: u8,
    pub text_opacity: u8,
    pub minimap: bool,
    pub messages: bool,
    pub animations: bool,
}

impl Default for HudSettings {
    fn default() -> Self {
        Self {
            style: HudStyle::Modern,
            size: 80,
            background_opacity: 50,
            text_opacity: 100,
            minimap: true,
            messages: true,
            animations: true,
        }
    }
}

impl HudSettings {
    pub const SIZE: (u8, u8) = (80, 120);
    pub const BACKGROUND: (u8, u8) = (0, 100);
    pub const TEXT: (u8, u8) = (50, 100);
}

// Ein alter Regler beeinflusst nur die Flächen. Ausdrücklich gespeicherte
// neue Felder haben auch bei gemischten Dateien Vorrang.
#[derive(Deserialize)]
struct StoredHud {
    style: Option<HudStyle>,
    size: Option<i64>,
    opacity: Option<i64>,
    background_opacity: Option<i64>,
    text_opacity: Option<i64>,
    minimap: Option<bool>,
    messages: Option<bool>,
    animations: Option<bool>,
}

impl From<StoredHud> for HudSettings {
    fn from(hud: StoredHud) -> Self {
        let d = Self::default();
        let limit = |v: Option<i64>, fallback: u8, (min, max): (u8, u8)| {
            v.map_or(fallback, |x| x.clamp(min.into(), max.into()) as u8)
        };
        Self {
            style: hud.style.unwrap_or(d.style),
            size: limit(hud.size, d.size, Self::SIZE),
            background_opacity: limit(
                hud.background_opacity.or(hud.opacity),
                d.background_opacity,
                Self::BACKGROUND,
            ),
            text_opacity: limit(hud.text_opacity, d.text_opacity, Self::TEXT),
            minimap: hud.minimap.unwrap_or(d.minimap),
            messages: hud.messages.unwrap_or(d.messages),
            animations: hud.animations.unwrap_or(d.animations),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FxLevel {
    Off,
    Subtle,
    Strong,
    #[default]
    #[serde(other)]
    Normal,
}

impl FxLevel {
    pub fn gain(self) -> f32 {
        match self {
            Self::Off => 0.0,
            Self::Subtle => 0.50,
            Self::Normal => 1.0,
            Self::Strong => 1.45,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Effects {
    pub speed: FxLevel,
    pub dynamic_fov: bool,
    pub trails: FxLevel,
    pub collisions: bool,
}

impl Default for Effects {
    fn default() -> Self {
        Self {
            speed: FxLevel::Normal,
            dynamic_fov: true,
            trails: FxLevel::Normal,
            collisions: true,
        }
    }
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Save {
    /// Nur für diese Sitzung. Bei fehlgeschlagenem Laden die Quelldatei
    /// vor dem ersten Ersetzen schützen. Kein neues Feld im Spielstand.
    #[serde(skip)]
    pub(crate) preserve_source: bool,
    pub music: f32,
    pub sfx: f32,
    pub quality: usize,
    pub style: usize,
    pub level: usize,
    pub fullscreen: bool,
    pub reduced_motion: bool,
    pub arcade: ArcadeSettings,
    pub hud: HudSettings,
    pub effects: Effects,
    pub presentation: Presentation,
    pub craft: [usize; 2],
    pub tune: [f32; 2],
    pub cam: usize,
    /// Name in der Lobby und zuletzt eingegebene Adresse
    pub pilot: String,
    pub table: String,
    pub records: BTreeMap<String, Record>,
    /// Beste Cup-Platzierung je Cup und Schwierigkeit
    pub cups: BTreeMap<String, usize>,
}

impl Default for Save {
    fn default() -> Self {
        Save { preserve_source: false, music: 0.6, sfx: 0.8, quality: 2, style: 0, level: 0, fullscreen: false, reduced_motion: false, arcade: ArcadeSettings::default(), hud: HudSettings::default(), effects: Effects::default(), presentation: Presentation::default(), craft: [0, 10], tune: [0.5; 2], cam: 0, pilot: String::new(), table: String::new(), records: BTreeMap::new(), cups: BTreeMap::new() }
    }
}

fn base() -> Option<PathBuf> {
    Some(if cfg!(target_os = "windows") {
        PathBuf::from(std::env::var_os("APPDATA")?)
    } else if cfg!(target_os = "macos") {
        PathBuf::from(std::env::var_os("HOME")?).join("Library/Application Support")
    } else {
        PathBuf::from(std::env::var_os("HOME")?).join(".local/share")
    })
}

/// Liest den Spielstand. Gibt es noch keinen, gilt der aus der Zeit, als das Spiel Glassturm hieß.
fn read(base: &Path) -> Option<Save> {
    let path = base.join("Jetblade").join(FILE);
    let preserve;
    match std::fs::read(path) {
        Ok(bytes) => {
            if let Ok(save) = serde_json::from_slice(&bytes) {
                return Some(save);
            }
            preserve = true;
            // Einzelne defekte Felder dürfen gültige Rekorde nicht verdrängen.
            if let Ok(serde_json::Value::Object(mut fields)) = serde_json::from_slice(&bytes) {
                if let Some(serde_json::Value::Object(records)) = fields.get_mut("records") {
                    records.retain(|_, v| Record::deserialize(&*v).is_ok());
                }
                fields.retain(|key, v| {
                    let one = serde_json::json!({ (key): &*v });
                    Save::deserialize(one).is_ok()
                });
                if let Ok(mut save) = Save::deserialize(serde_json::Value::Object(fields)) {
                    save.preserve_source = true;
                    return Some(save);
                }
            }
        }
        Err(e) => preserve = e.kind() != std::io::ErrorKind::NotFound,
    }
    let old = std::fs::read(base.join("Glassturm").join(FILE)).ok()
        .and_then(|bytes| serde_json::from_slice::<Save>(&bytes).ok());
    if !preserve { return old; }
    Some(Save { preserve_source: true, ..old.unwrap_or_default() })
}

fn protect_invalid(path: &Path, stamp: u128) -> std::io::Result<()> {
    use std::io::Write;
    let bytes = match std::fs::read(path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        result => result?,
    };
    if serde_json::from_slice::<Save>(&bytes).is_err() {
        let backup = path.with_extension(format!("{stamp}.bak"));
        let mut file = std::fs::OpenOptions::new().write(true).create_new(true).open(&backup)?;
        file.write_all(&bytes)?;
        file.sync_all()?;
        eprintln!("Jetblade: beschädigter Spielstand gesichert unter {}", backup.display());
    }
    Ok(())
}

impl Save {
    pub fn load() -> Save {
        let mut s = base().and_then(|b| read(&b)).unwrap_or_default();
        for c in &mut s.craft {
            *c = (*c).min(29);
        }
        s.level = s.level.min(2);
        s.quality = s.quality.min(2);
        s.style = s.style.min(3);
        s.cam = s.cam.min(2);
        s.pilot = s.pilot.chars().take(crate::net::NAME).collect();
        s.table = s.table.chars().take(80).collect();
        s.music = s.music.clamp(0.0, 1.0);
        s.sfx = s.sfx.clamp(0.0, 1.0);
        for tune in &mut s.tune {
            *tune = tune.clamp(0.0, 1.0);
        }
        s
    }

    pub fn store(&self) {
        if let Some(p) = base().map(|b| b.join("Jetblade").join(FILE)) {
            if let Err(e) = write_atomic(&p, self) {
                eprintln!("Jetblade: Spielstand konnte nicht gespeichert werden: {e}");
            }
        }
    }
}

/// Nie den bestehenden Spielstand abschneiden, bevor der neue vollständig
/// geschrieben wurde. Temporärdatei im selben Verzeichnis erlaubt Rename.
fn write_atomic(path: &Path, save: &Save) -> std::io::Result<()> {
    use std::io::Write;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos();
    if save.preserve_source {
        protect_invalid(path, stamp)?;
    }
    let tmp = path.with_extension(format!("{}.{}.tmp", std::process::id(), stamp));
    let mut file = std::fs::OpenOptions::new().write(true).create_new(true).open(&tmp)?;
    let result = (|| {
        serde_json::to_writer(&mut file, save).map_err(std::io::Error::other)?;
        file.flush()?;
        file.sync_all()?;
        drop(file);
        std::fs::rename(&tmp, path)
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(tmp);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hud_defaults_and_migration_keep_progress() {
        let d = Save::default().hud;
        assert_eq!((d.style, d.size, d.background_opacity, d.text_opacity), (HudStyle::Modern, 80, 50, 100));
        let old = r#"{
            "music":0.21, "fullscreen":true, "cups":{"Cup":3},
            "hud":{"size":117,"opacity":63,"style":"classic","minimap":false,"messages":false,"animations":false},
            "records":{"Weite See II":{"race":82.0,"lap":25.0,"time_trial":79.5,"ghost":[[1,2,3,4],[5,6,7,8]]}}
        }"#;
        let save: Save = serde_json::from_str(old).unwrap();
        let h = save.hud;
        assert_eq!((h.style, h.size, h.background_opacity, h.text_opacity), (HudStyle::Classic, 117, 63, 100));
        assert!(!h.minimap && !h.messages && !h.animations);
        let data = serde_json::to_value(&save).unwrap();
        assert!(data["hud"].get("opacity").is_none());
        let again: Save = serde_json::from_value(data).unwrap();
        let r = &again.records["Weite See II"];
        assert_eq!(again.hud, h);
        assert_eq!((r.race, r.lap, r.time_trial), (Some(82.), Some(25.), Some(79.5)));
        assert_eq!(r.ghost[1], [5., 6., 7., 8.]);
        assert_eq!((again.music, again.fullscreen, again.cups["Cup"]), (0.21, true, 3));
    }

    #[test]
    fn mixed_hud_fields_prefer_explicit_values_and_clamp() {
        let h: HudSettings = serde_json::from_str(
            r#"{"opacity":77,"background_opacity":0,"text_opacity":-10,"size":500}"#,
        ).unwrap();
        assert_eq!((h.background_opacity, h.text_opacity, h.size), (0, 50, 120));
        let h: HudSettings = serde_json::from_str(
            r#"{"background_opacity":300,"text_opacity":150}"#,
        ).unwrap();
        assert_eq!((h.background_opacity, h.text_opacity, h.size), (100, 100, 80));
    }

    #[test]
    fn exact_time_trial_record_is_independent_of_race_and_ghost_length() {
        let ghost = vec![[0.0; 4]; 3000];
        let mut r = Record { race: Some(87.0), ..Default::default() };
        assert_eq!(r.time_trial_best(), None);
        assert!(r.record_time_trial(100.01, 2, ghost.clone()));
        assert!(r.record_time_trial(100.001, 3, ghost.clone()));
        assert!(!r.record_time_trial(100.02, 4, ghost));
        assert_eq!(r.race, Some(87.0));
        assert_eq!(r.time_trial_best(), Some(100.001));
        assert_eq!(r.ghost_craft, 3);
    }

    #[test]
    fn legacy_ghost_estimates_best_time() {
        let r = Record { ghost: vec![[0.0; 4]; 2700], ..Default::default() };
        assert_eq!(r.time_trial_best(), Some(90.0));
        let old: Save = serde_json::from_str("{\"music\":0.2}").unwrap();
        assert!(!old.reduced_motion);
        assert_eq!(old.music, 0.2);
    }

    #[test]
    fn atomic_write_replaces_complete_save() {
        let dir = std::env::temp_dir().join(format!("jetblade_atomic_test_{}", std::process::id()));
        let path = dir.join(FILE);
        let mut s = Save::default();
        write_atomic(&path, &s).unwrap();
        s.reduced_motion = true;
        s.hud.style = HudStyle::Minimal;
        s.hud.background_opacity = 0;
        s.hud.text_opacity = 67;
        s.hud.size = 107;
        s.hud.minimap = false;
        write_atomic(&path, &s).unwrap();
        let loaded: Save = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        assert!(loaded.reduced_motion);
        assert_eq!(loaded.hud, s.hud);
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn old_name_keeps_records() {
        let base = std::env::temp_dir().join(format!("jetblade_test_{}", std::process::id()));
        let put = |folder: &str, style: usize| {
            let mut s = Save { style, ..Default::default() };
            s.records.insert("Weite See II".into(), Record { race: Some(83.4), ..Default::default() });
            std::fs::create_dir_all(base.join(folder)).unwrap();
            std::fs::write(base.join(folder).join(FILE), serde_json::to_string(&s).unwrap()).unwrap();
        };
        assert!(read(&base).is_none());
        put("Glassturm", 1);
        let s = read(&base).unwrap();
        assert_eq!((s.style, s.records["Weite See II"].race), (1, Some(83.4)));
        put("Jetblade", 2);
        assert_eq!(read(&base).unwrap().style, 2);
        let _ = std::fs::remove_dir_all(&base);
    }
}

#[cfg(test)]
mod recovery_tests;
