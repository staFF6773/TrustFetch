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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub fn apply(self, s: &str) -> colored::ColoredString {
        s.truecolor(self.r, self.g, self.b)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ColorValue {
    /// `"#RRGGBB"` or `"RRGGBB"`
    Hex(String),
    /// `[r, g, b]`
    Rgb([u8; 3]),
}

impl ColorValue {
    pub fn to_rgb(&self) -> Option<Rgb> {
        match self {
            ColorValue::Rgb([r, g, b]) => Some(Rgb {
                r: *r,
                g: *g,
                b: *b,
            }),
            ColorValue::Hex(s) => parse_hex_rgb(s),
        }
    }
}

fn parse_hex_rgb(s: &str) -> Option<Rgb> {
    let hex = s.trim().trim_start_matches('#');
    if hex.len() != 6 {
        return None;
    }
    let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
    let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
    let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
    Some(Rgb { r, g, b })
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct ThemeOverrides {
    pub accent: Option<ColorValue>,
    pub label: Option<ColorValue>,
    pub value: Option<ColorValue>,
    pub muted: Option<ColorValue>,
    pub bar_fill: Option<ColorValue>,
    pub bar_empty: Option<ColorValue>,
    pub logo: Option<ColorValue>,
    pub header: Option<ColorValue>,
}

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    accent: Rgb,
    label: Rgb,
    value: Rgb,
    muted: Rgb,
    bar_fill: Rgb,
    bar_empty: Rgb,
    logo: Rgb,
    header: Rgb,
    accent_bold: bool,
    logo_bold: bool,
    header_bold: bool,
}

impl Palette {
    pub fn from_preset(preset: ThemePreset) -> Self {
        match preset {
            ThemePreset::Trust => Self {
                accent: Rgb { r: 212, g: 175, b: 55 },
                label: Rgb { r: 100, g: 181, b: 246 },
                value: Rgb { r: 236, g: 239, b: 244 },
                muted: Rgb { r: 108, g: 117, b: 125 },
                bar_fill: Rgb { r: 212, g: 175, b: 55 },
                bar_empty: Rgb { r: 45, g: 52, b: 64 },
                logo: Rgb { r: 212, g: 175, b: 55 },
                header: Rgb { r: 100, g: 181, b: 246 },
                accent_bold: false,
                logo_bold: true,
                header_bold: true,
            },
            ThemePreset::Ocean => Self {
                accent: Rgb { r: 0, g: 229, b: 255 },
                label: Rgb { r: 79, g: 195, b: 247 },
                value: Rgb { r: 224, g: 247, b: 250 },
                muted: Rgb { r: 69, g: 90, b: 100 },
                bar_fill: Rgb { r: 0, g: 188, b: 212 },
                bar_empty: Rgb { r: 38, g: 50, b: 56 },
                logo: Rgb { r: 0, g: 229, b: 255 },
                header: Rgb { r: 79, g: 195, b: 247 },
                accent_bold: false,
                logo_bold: true,
                header_bold: true,
            },
            ThemePreset::Ember => Self {
                accent: Rgb { r: 255, g: 112, b: 67 },
                label: Rgb { r: 255, g: 183, b: 77 },
                value: Rgb { r: 255, g: 245, b: 238 },
                muted: Rgb { r: 121, g: 85, b: 72 },
                bar_fill: Rgb { r: 255, g: 87, b: 34 },
                bar_empty: Rgb { r: 62, g: 39, b: 35 },
                logo: Rgb { r: 255, g: 112, b: 67 },
                header: Rgb { r: 255, g: 183, b: 77 },
                accent_bold: false,
                logo_bold: true,
                header_bold: true,
            },
            ThemePreset::Frost => Self {
                accent: Rgb { r: 129, g: 212, b: 250 },
                label: Rgb { r: 176, g: 190, b: 197 },
                value: Rgb { r: 236, g: 239, b: 241 },
                muted: Rgb { r: 84, g: 110, b: 122 },
                bar_fill: Rgb { r: 144, g: 202, b: 249 },
                bar_empty: Rgb { r: 55, g: 71, b: 79 },
                logo: Rgb { r: 129, g: 212, b: 250 },
                header: Rgb { r: 176, g: 190, b: 197 },
                accent_bold: false,
                logo_bold: true,
                header_bold: true,
            },
            ThemePreset::Mono => Self {
                accent: Rgb { r: 255, g: 255, b: 255 },
                label: Rgb { r: 120, g: 120, b: 120 },
                value: Rgb { r: 235, g: 235, b: 235 },
                muted: Rgb { r: 120, g: 120, b: 120 },
                bar_fill: Rgb { r: 235, g: 235, b: 235 },
                bar_empty: Rgb { r: 120, g: 120, b: 120 },
                logo: Rgb { r: 255, g: 255, b: 255 },
                header: Rgb { r: 235, g: 235, b: 235 },
                accent_bold: true,
                logo_bold: true,
                header_bold: true,
            },
        }
    }

    pub fn with_overrides(mut self, o: &ThemeOverrides) -> Self {
        if let Some(v) = &o.accent {
            if let Some(rgb) = v.to_rgb() {
                self.accent = rgb;
            }
        }
        if let Some(v) = &o.label {
            if let Some(rgb) = v.to_rgb() {
                self.label = rgb;
            }
        }
        if let Some(v) = &o.value {
            if let Some(rgb) = v.to_rgb() {
                self.value = rgb;
            }
        }
        if let Some(v) = &o.muted {
            if let Some(rgb) = v.to_rgb() {
                self.muted = rgb;
            }
        }
        if let Some(v) = &o.bar_fill {
            if let Some(rgb) = v.to_rgb() {
                self.bar_fill = rgb;
            }
        }
        if let Some(v) = &o.bar_empty {
            if let Some(rgb) = v.to_rgb() {
                self.bar_empty = rgb;
            }
        }
        if let Some(v) = &o.logo {
            if let Some(rgb) = v.to_rgb() {
                self.logo = rgb;
            }
        }
        if let Some(v) = &o.header {
            if let Some(rgb) = v.to_rgb() {
                self.header = rgb;
            }
        }
        self
    }

    pub fn accent(&self, s: &str) -> colored::ColoredString {
        let out = self.accent.apply(s);
        if self.accent_bold { out.bold() } else { out }
    }
    pub fn label(&self, s: &str) -> colored::ColoredString {
        self.label.apply(s)
    }
    pub fn value(&self, s: &str) -> colored::ColoredString {
        self.value.apply(s)
    }
    pub fn muted(&self, s: &str) -> colored::ColoredString {
        self.muted.apply(s)
    }
    pub fn bar_fill(&self, s: &str) -> colored::ColoredString {
        self.bar_fill.apply(s)
    }
    pub fn bar_empty(&self, s: &str) -> colored::ColoredString {
        self.bar_empty.apply(s)
    }
    pub fn logo(&self, s: &str) -> colored::ColoredString {
        let out = self.logo.apply(s);
        if self.logo_bold { out.bold() } else { out }
    }
    pub fn header(&self, s: &str) -> colored::ColoredString {
        let out = self.header.apply(s);
        if self.header_bold { out.bold() } else { out }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_hex_and_rgb_color_values() {
        let hex = ColorValue::Hex("#00FF7A".into()).to_rgb().unwrap();
        assert_eq!(hex, Rgb { r: 0, g: 255, b: 122 });

        let plain_hex = ColorValue::Hex("112233".into()).to_rgb().unwrap();
        assert_eq!(
            plain_hex,
            Rgb {
                r: 0x11,
                g: 0x22,
                b: 0x33
            }
        );

        let rgb = ColorValue::Rgb([12, 34, 56]).to_rgb().unwrap();
        assert_eq!(rgb, Rgb { r: 12, g: 34, b: 56 });
    }

    #[test]
    fn rejects_invalid_hex_values() {
        assert!(ColorValue::Hex("#FFF".into()).to_rgb().is_none());
        assert!(ColorValue::Hex("ZZ1122".into()).to_rgb().is_none());
    }

    #[test]
    fn applies_theme_overrides_without_panicking() {
        let mut overrides = ThemeOverrides::default();
        overrides.accent = Some(ColorValue::Hex("#123456".into()));
        overrides.logo = Some(ColorValue::Rgb([1, 2, 3]));
        overrides.header = Some(ColorValue::Hex("ABCDEF".into()));

        let palette = Palette::from_preset(ThemePreset::Trust).with_overrides(&overrides);

        assert_eq!(
            palette.accent,
            Rgb {
                r: 0x12,
                g: 0x34,
                b: 0x56
            }
        );
        assert_eq!(palette.logo, Rgb { r: 1, g: 2, b: 3 });
        assert_eq!(
            palette.header,
            Rgb {
                r: 0xAB,
                g: 0xCD,
                b: 0xEF
            }
        );
    }
}
