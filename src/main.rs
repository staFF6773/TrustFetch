mod cli;
mod config;
mod display;
mod info;
mod logo;
mod theme;

use clap::Parser;
use cli::Cli;
use config::Config;
use display::Renderer;
use info::collect;
use std::process::ExitCode;

fn main() -> ExitCode {
    let cli = Cli::parse();

    if cli.gen_config {
        return match write_example_config() {
            Ok(path) => {
                println!("Config written to {}", path.display());
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("trustfetch: {e}");
                ExitCode::from(1)
            }
        };
    }

    let mut config = match Config::load(cli.config.as_deref()) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("trustfetch: {e}");
            return ExitCode::from(1);
        }
    };

    if cli.no_logo {
        config.display.show_logo = false;
    }
    if cli.compact {
        config.display.compact = true;
    }
    if let Some(ref t) = cli.theme {
        config.theme.preset = t.clone();
    }

    let snapshot = collect(&config);
    let mut renderer = Renderer::new(&config, &snapshot);
    if let Some(ref t) = cli.theme {
        renderer = renderer.with_theme_override(t);
    }

    if cli.json {
        match renderer.to_json() {
            Ok(s) => println!("{s}"),
            Err(e) => {
                eprintln!("trustfetch: {e}");
                return ExitCode::from(1);
            }
        }
    } else {
        renderer.print();
    }

    ExitCode::SUCCESS
}

fn write_example_config() -> Result<std::path::PathBuf, String> {
    use std::fs;
    let path = Config::default_config_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("cannot create {}: {e}", parent.display()))?;
    }
    if path.exists() {
        return Err(format!("config already exists at {}", path.display()));
    }
    fs::write(&path, Config::example_toml())
        .map_err(|e| format!("cannot write {}: {e}", path.display()))?;
    Ok(path)
}
