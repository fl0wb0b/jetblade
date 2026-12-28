//! Ohne eigene Versionsmigration. Einzelne fehlerhafte Felder bleiben durch
//! das bestehende Recovery-Verfahren der Save-Struktur geschützt.
use super::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MenuQuality {
    #[default]
    Full,
    Compact,
    Minimal,
}

impl MenuQuality {
    pub const ALL: [Self; 3] = [Self::Full, Self::Compact, Self::Minimal];
    pub fn label(self) -> &'static str {
        ["Vollständig", "Kompakt", "Minimal"][self as usize]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ArcadeSettings {
    pub quality: MenuQuality,
    pub attract: bool,
    #[serde(deserialize_with = "delay")]
    pub delay: u8,
}

pub const DELAYS: [u8; 4] = [15, 30, 60, 120];

fn delay<'de, D: serde::Deserializer<'de>>(d: D) -> Result<u8, D::Error> {
    let v = i64::deserialize(d)?;
    Ok(DELAYS
        .into_iter()
        .find(|&n| i64::from(n) == v)
        .unwrap_or(30))
}

impl Default for ArcadeSettings {
    fn default() -> Self {
        Self {
            quality: MenuQuality::Full,
            attract: true,
            delay: 30,
        }
    }
}
