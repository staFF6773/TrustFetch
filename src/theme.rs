use colored::Colorize;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemePreset {
    Trust,
    Ocean,
    Ember,
    Frost,
    Mono,
}

impl ThemePreset {
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "trust" => Some(Self::Trust),
            "ocean" => Some(Self::Ocean),
            "ember" => Some(Self::Ember),
            "frost" => Some(Self::Frost),
            "mono" => Some(Self::Mono),
            _ => None,
        }
    }
}

impl Default for ThemePreset {
    fn default() -> Self {
        Self::Trust
    }
}

#[derive(Debug, Clone)]
pub struct Palette {
    pub accent: fn(&str) -> colored::ColoredString,
    pub label: fn(&str) -> colored::ColoredString,
    pub value: fn(&str) -> colored::ColoredString,
    pub muted: fn(&str) -> colored::ColoredString,
    pub bar_fill: fn(&str) -> colored::ColoredString,
    pub bar_empty: fn(&str) -> colored::ColoredString,
    pub logo: fn(&str) -> colored::ColoredString,
    pub header: fn(&str) -> colored::ColoredString,
}

impl Palette {
    pub fn from_preset(preset: ThemePreset) -> Self {
        match preset {
            ThemePreset::Trust => Self {
                accent: |s| s.truecolor(212, 175, 55),
                label: |s| s.truecolor(100, 181, 246),
                value: |s| s.truecolor(236, 239, 244),
                muted: |s| s.truecolor(108, 117, 125),
                bar_fill: |s| s.truecolor(212, 175, 55),
                bar_empty: |s| s.truecolor(45, 52, 64),
                logo: |s| s.truecolor(212, 175, 55).bold(),
                header: |s| s.truecolor(100, 181, 246).bold(),
            },
            ThemePreset::Ocean => Self {
                accent: |s| s.truecolor(0, 229, 255),
                label: |s| s.truecolor(79, 195, 247),
                value: |s| s.truecolor(224, 247, 250),
                muted: |s| s.truecolor(69, 90, 100),
                bar_fill: |s| s.truecolor(0, 188, 212),
                bar_empty: |s| s.truecolor(38, 50, 56),
                logo: |s| s.truecolor(0, 229, 255).bold(),
                header: |s| s.truecolor(79, 195, 247).bold(),
            },
            ThemePreset::Ember => Self {
                accent: |s| s.truecolor(255, 112, 67),
                label: |s| s.truecolor(255, 183, 77),
                value: |s| s.truecolor(255, 245, 238),
                muted: |s| s.truecolor(121, 85, 72),
                bar_fill: |s| s.truecolor(255, 87, 34),
                bar_empty: |s| s.truecolor(62, 39, 35),
                logo: |s| s.truecolor(255, 112, 67).bold(),
                header: |s| s.truecolor(255, 183, 77).bold(),
            },
            ThemePreset::Frost => Self {
                accent: |s| s.truecolor(129, 212, 250),
                label: |s| s.truecolor(176, 190, 197),
                value: |s| s.truecolor(236, 239, 241),
                muted: |s| s.truecolor(84, 110, 122),
                bar_fill: |s| s.truecolor(144, 202, 249),
                bar_empty: |s| s.truecolor(55, 71, 79),
                logo: |s| s.truecolor(129, 212, 250).bold(),
                header: |s| s.truecolor(176, 190, 197).bold(),
            },
            ThemePreset::Mono => Self {
                accent: |s| s.white().bold(),
                label: |s| s.bright_black(),
                value: |s| s.white(),
                muted: |s| s.bright_black(),
                bar_fill: |s| s.white(),
                bar_empty: |s| s.bright_black(),
                logo: |s| s.white().bold(),
                header: |s| s.bright_white().bold(),
            },
        }
    }
}
