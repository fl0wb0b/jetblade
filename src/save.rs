//! Spielstand: Bestzeiten, Geister, Einstellungen.
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

const FILE: &str = "spielstand.json";

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct Record {
    pub race: Option<f32>,
    pub lap: Option<f32>,
    /// Strecke, Querlage, Höhe, Gierwinkel mit 30 Bildern je Sekunde
    pub ghost: Vec<[f32; 4]>,
    pub ghost_craft: usize,
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Save {
    pub music: f32,
    pub sfx: f32,
    pub quality: usize,
    pub style: usize,
    pub level: usize,
    pub fullscreen: bool,
    pub craft: [usize; 2],
    pub tune: [f32; 2],
    pub cam: usize,
    pub records: BTreeMap<String, Record>,
    /// Beste Cup-Platzierung je Cup und Schwierigkeit
    pub cups: BTreeMap<String, usize>,
}

impl Default for Save {
    fn default() -> Self {
        Save { music: 0.6, sfx: 0.8, quality: 2, style: 0, level: 0, fullscreen: false, craft: [0, 10], tune: [0.5; 2], cam: 0, records: BTreeMap::new(), cups: BTreeMap::new() }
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
    ["Jetblade", "Glassturm"].iter().find_map(|f| serde_json::from_str(&std::fs::read_to_string(base.join(f).join(FILE)).ok()?).ok())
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
        s
    }
    pub fn store(&self) {
        if let (Some(p), Ok(t)) = (base().map(|b| b.join("Jetblade").join(FILE)), serde_json::to_string(self)) {
            if let Some(d) = p.parent() {
                let _ = std::fs::create_dir_all(d);
            }
            let _ = std::fs::write(p, t);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
