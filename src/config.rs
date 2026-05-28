use crate::theme::ThemeOverrides;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub display: DisplayConfig,
    pub logo: LogoConfig,
    pub sections: SectionsConfig,
    pub theme: ThemeConfig,
    pub themes: BTreeMap<String, ThemeOverrides>,
    pub custom: CustomConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct DisplayConfig {
    pub show_logo: bool,
    pub compact: bool,
    pub bar_width: usize,
    pub use_icons: bool,
    pub title: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct LogoConfig {
    /// `distro` (default), `ascii_file`, `image`
    pub source: String,
    /// Path for `ascii_file` or `image` sources
    pub path: Option<String>,
    /// Only used for `image` via `chafa`
    pub width: Option<u16>,
    /// Only used for `image` via `chafa`
    pub height: Option<u16>,
    /// Format for `image` via `chafa`: "symbols", "kitty", "sixels", "iterm"
    pub format: Option<String>,
    /// Extra gap between logo and info column
    pub padding_right: usize,
    /// Position of the logo relative to the text: "left" (default), "right", "top", "bottom"
    pub position: String,
    /// Vertical alignment when position is left/right: "top" (default), "center", "bottom"
    pub vertical_align: String,
    /// X offset (spaces) before the logo
    pub x_offset: usize,
    /// Y offset (empty lines) before the logo
    pub y_offset: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct SectionsConfig {
    pub system: bool,
    pub hardware: bool,
    pub software: bool,
    pub network: bool,
    pub colors: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ThemeConfig {
    pub preset: String,
    pub colors: ThemeOverrides,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct CustomConfig {
    pub tagline: String,
    pub fields: Vec<CustomField>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomField {
    pub label: String,
    pub command: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            display: DisplayConfig::default(),
            logo: LogoConfig::default(),
            sections: SectionsConfig::default(),
            theme: ThemeConfig::default(),
            themes: BTreeMap::new(),
            custom: CustomConfig::default(),
        }
    }
}

impl Default for DisplayConfig {
    fn default() -> Self {
        Self {
            show_logo: true,
            compact: false,
            bar_width: 18,
            use_icons: true,
            title: "TrustFetch".into(),
        }
    }
}

impl Default for SectionsConfig {
    fn default() -> Self {
        Self {
            system: true,
            hardware: true,
            software: true,
            network: true,
            colors: true,
        }
    }
}

impl Default for LogoConfig {
    fn default() -> Self {
        Self {
            source: "distro".into(),
            path: None,
            width: None,
            height: None,
            format: Some("symbols".into()),
            padding_right: 3,
            position: "left".into(),
            vertical_align: "top".into(),
            x_offset: 0,
            y_offset: 0,
        }
    }
}

impl Default for ThemeConfig {
    fn default() -> Self {
        Self {
            preset: "trust".into(),
            colors: ThemeOverrides::default(),
        }
    }
}

impl Default for CustomConfig {
    fn default() -> Self {
        Self {
            tagline: "Reliable system insight".into(),
            fields: vec![],
        }
    }
}

impl Config {
    pub fn load(path: Option<&Path>) -> Result<Self, String> {
        let path = path
            .map(PathBuf::from)
            .unwrap_or_else(default_config_path);

        if path.exists() {
            let raw = fs::read_to_string(&path)
                .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
            toml::from_str(&raw)
                .map_err(|e| format!("invalid config {}: {e}", path.display()))
        } else {
            Ok(Self::default())
        }
    }

    pub fn default_config_path() -> PathBuf {
        default_config_path()
    }

    pub fn example_toml() -> String {
        include_str!("../config.example.toml").to_string()
    }
}

fn default_config_path() -> PathBuf {
    if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
        PathBuf::from(xdg).join("trustfetch/config.toml")
    } else if let Ok(home) = std::env::var("HOME") {
        PathBuf::from(home).join(".config/trustfetch/config.toml")
    } else {
        PathBuf::from(".config/trustfetch/config.toml")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_custom_theme_and_logo_blocks() {
        let raw = r##"
            [display]
            title = "MyFetch"

            [logo]
            source = "ascii_file"
            path = "/tmp/logo.txt"
            padding_right = 5

            [theme]
            preset = "cyber"
            [theme.colors]
            accent = "#FF00AA"

            [themes.cyber]
            label = [10, 20, 30]
            header = "#ABCDEF"
        "##;

        let cfg: Config = toml::from_str(raw).expect("valid config");

        assert_eq!(cfg.display.title, "MyFetch");
        assert_eq!(cfg.logo.source, "ascii_file");
        assert_eq!(cfg.logo.path.as_deref(), Some("/tmp/logo.txt"));
        assert_eq!(cfg.logo.padding_right, 5);
        assert_eq!(cfg.theme.preset, "cyber");

        let custom_theme = cfg.themes.get("cyber").expect("theme exists");
        assert!(custom_theme.label.is_some());
        assert!(custom_theme.header.is_some());
        assert!(cfg.theme.colors.accent.is_some());
    }

    #[test]
    fn keeps_defaults_for_new_blocks() {
        let cfg: Config = toml::from_str("").expect("empty config should deserialize");
        assert_eq!(cfg.logo.source, "distro");
        assert!(cfg.logo.path.is_none());
        assert!(cfg.theme.colors.accent.is_none());
        assert!(cfg.themes.is_empty());
    }

    #[test]
    fn parses_image_logo_options() {
        let raw = r##"
            [logo]
            source = "image"
            path = "/tmp/logo.png"
            width = 40
            height = 20
            format = "kitty"
        "##;
        let cfg: Config = toml::from_str(raw).expect("valid image config");
        assert_eq!(cfg.logo.source, "image");
        assert_eq!(cfg.logo.path.as_deref(), Some("/tmp/logo.png"));
        assert_eq!(cfg.logo.width, Some(40));
        assert_eq!(cfg.logo.height, Some(20));
        assert_eq!(cfg.logo.format.as_deref(), Some("kitty"));
    }
}
