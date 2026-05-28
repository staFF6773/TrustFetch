use clap::Parser;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(
    name = "trustfetch",
    version,
    about = "Professional system information for your terminal",
    long_about = "TrustFetch displays your system information in a clean, \
                  customizable layout — fast, elegant, and trustworthy."
)]
pub struct Cli {
    /// Path to config file (default: ~/.config/trustfetch/config.toml)
    #[arg(short, long)]
    pub config: Option<PathBuf>,

    /// Output as JSON instead of the visual layout
    #[arg(long)]
    pub json: bool,

    /// Override theme preset (trust, ocean, ember, frost, mono)
    #[arg(short, long)]
    pub theme: Option<String>,

    /// Hide the logo column
    #[arg(long)]
    pub no_logo: bool,

    /// Compact layout (fewer separators)
    #[arg(short = 'm', long)]
    pub compact: bool,

    /// Write example config to ~/.config/trustfetch/config.toml
    #[arg(long)]
    pub gen_config: bool,
}
