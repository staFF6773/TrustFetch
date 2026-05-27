use crate::theme::ThemePreset;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub display: DisplayConfig,
    pub sections: SectionsConfig,
    pub theme: ThemeConfig,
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
            sections: SectionsConfig::default(),
            theme: ThemeConfig::default(),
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

impl Default for ThemeConfig {
    fn default() -> Self {
        Self {
            preset: "trust".into(),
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

    pub fn theme_preset(&self) -> ThemePreset {
        ThemePreset::from_str(&self.theme.preset).unwrap_or_default()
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
