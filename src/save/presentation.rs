//! Fehlende und fremde Felder bleiben lokal. Auch eine beschädigte Option
//! darf die übrigen Einstellungen und Rekorde nicht unlesbar machen.
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Length {
    #[default]
    Full,
    Short,
    Minimal,
}

impl Length {
    pub fn label(self, minimal: &'static str) -> &'static str {
        match self {
            Self::Full => "Vollständig",
            Self::Short => "Kurz",
            Self::Minimal => minimal,
        }
    }
    pub fn step(&mut self, d: i32) {
        *self = [Self::Full, Self::Short, Self::Minimal][(*self as i32 + d).rem_euclid(3) as usize];
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "Value")]
pub struct Presentation {
    pub track: Length,
    pub grid: Length,
    pub drivers: Length,
    pub hybrid: bool,
    pub finish: Length,
    pub awards: Length,
}
impl Default for Presentation {
    fn default() -> Self {
        Self::preset(0)
    }
}
impl Presentation {
    pub fn preset(i: usize) -> Self {
        let v = match i {
            1 => Length::Short,
            2 => Length::Minimal,
            _ => Length::Full,
        };
        Self {
            track: v,
            grid: v,
            drivers: v,
            hybrid: v != Length::Minimal,
            finish: v,
            awards: v,
        }
    }
    pub fn profile(self) -> usize {
        (0..3).find(|&i| self == Self::preset(i)).unwrap_or(3)
    }
    pub fn cycle(&mut self, d: i32) {
        let i = self.profile();
        *self = Self::preset(if i == 3 {
            if d < 0 { 2 } else { 0 }
        } else {
            (i as i32 + d).rem_euclid(3) as usize
        });
    }
}
impl From<Value> for Presentation {
    fn from(v: Value) -> Self {
        let length = |key: &str| serde_json::from_value(v[key].clone()).unwrap_or_default();
        Self {
            track: length("track"),
            grid: length("grid"),
            drivers: length("drivers"),
            finish: length("finish"),
            awards: length("awards"),
            hybrid: v["hybrid"].as_bool().unwrap_or(true),
        }
    }
}
