use reqwest::blocking::Client;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::{Duration, SystemTime};

const FASTFETCH_RAW_BASE: &str =
    "https://raw.githubusercontent.com/fastfetch-cli/fastfetch/dev/src/logo/ascii";
const CACHE_MAX_AGE: Duration = Duration::from_secs(60 * 60 * 24);

pub fn lines_for_distro(id: &str) -> Vec<String> {
    if let Some(lines) = load_fastfetch_logo(id) {
        return lines;
    }

    fallback_logo(id)
        .iter()
        .map(|line| (*line).to_string())
        .collect()
}

fn load_fastfetch_logo(id: &str) -> Option<Vec<String>> {
    let logo_name = fastfetch_logo_name(id)?;
    let cache_path = cache_path_for(&logo_name);

    if let Some(cached) = read_cached_logo(&cache_path) {
        return Some(cached);
    }

    let url = format!("{FASTFETCH_RAW_BASE}/{logo_name}.txt");
    let body = fetch_logo_text(&url)?;
    let lines = parse_logo_lines(&body);
    if lines.is_empty() {
        return None;
    }

    write_cache(&cache_path, &body);
    Some(lines)
}

fn fetch_logo_text(url: &str) -> Option<String> {
    // Prefer curl when available: this tends to behave best across distros.
    for bin in ["/usr/bin/curl", "curl"] {
        if let Ok(output) = Command::new(bin)
            .args(["-fsSL", "--max-time", "4", url])
            .output()
        {
            if output.status.success() {
                let body = String::from_utf8_lossy(&output.stdout).to_string();
                if !body.trim().is_empty() {
                    return Some(body);
                }
            }
        }
    }

    // Fallback to reqwest if curl is not available.
    let client = Client::builder()
        .timeout(Duration::from_secs(4))
        .danger_accept_invalid_certs(true)
        .build()
        .ok()?;
    let response = client.get(url).send().ok()?;
    if !response.status().is_success() {
        return None;
    }
    let body = response.text().ok()?;
    if body.trim().is_empty() {
        None
    } else {
        Some(body)
    }
}

fn read_cached_logo(path: &PathBuf) -> Option<Vec<String>> {
    let meta = fs::metadata(path).ok()?;
    let modified = meta.modified().ok()?;
    let age = SystemTime::now().duration_since(modified).ok()?;
    if age > CACHE_MAX_AGE {
        return None;
    }

    let raw = fs::read_to_string(path).ok()?;
    let lines = parse_logo_lines(&raw);
    if lines.is_empty() { None } else { Some(lines) }
}

fn write_cache(path: &PathBuf, body: &str) {
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let _ = fs::write(path, body);
}

fn parse_logo_lines(raw: &str) -> Vec<String> {
    raw.lines()
        .map(|line| sanitize_fastfetch_markup(line.trim_end_matches('\r')))
        .collect()
}

fn sanitize_fastfetch_markup(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let bytes = line.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'$' {
            if i + 1 < bytes.len() && bytes[i + 1] == b'{' {
                i += 2;
                while i < bytes.len() && bytes[i] != b'}' {
                    i += 1;
                }
                if i < bytes.len() {
                    i += 1;
                }
                continue;
            }
            if i + 1 < bytes.len() && bytes[i + 1].is_ascii_alphanumeric() {
                i += 2;
                continue;
            }
        }
        out.push(bytes[i] as char);
        i += 1;
    }
    out
}

fn fastfetch_logo_name(id: &str) -> Option<String> {
    let normalized = id.to_lowercase();
    let name = match normalized.as_str() {
        "archlinux" => "arch",
        "endeavouros" | "endeavour" => "endeavouros",
        "linuxmint" => "mint",
        "opensuse-tumbleweed" | "opensuse-leap" | "opensuse" => "opensuse",
        other => other,
    };

    if name.is_empty() {
        None
    } else {
        Some(name.to_string())
    }
}

fn cache_path_for(name: &str) -> PathBuf {
    cache_base_dir().join(format!("{name}.txt"))
}

fn cache_base_dir() -> PathBuf {
    if let Ok(xdg) = std::env::var("XDG_CACHE_HOME") {
        PathBuf::from(xdg).join("trustfetch").join("logos")
    } else if let Ok(home) = std::env::var("HOME") {
        PathBuf::from(home)
            .join(".cache")
            .join("trustfetch")
            .join("logos")
    } else {
        PathBuf::from(".cache/trustfetch/logos")
    }
}

fn fallback_logo(id: &str) -> &'static [&'static str] {
    match id {
        "arch" | "archlinux" => ARCH,
        "debian" => DEBIAN,
        "ubuntu" => UBUNTU,
        "fedora" => FEDORA,
        "nixos" => NIXOS,
        "gentoo" => GENTOO,
        "manjaro" => MANJARO,
        "endeavouros" | "endeavour" => ENDEAVOUR,
        _ => TRUSTFETCH,
    }
}

const TRUSTFETCH: &[&str] = &[
    "  ╭──────────────────────────╮",
    "  │  ▄▀▀▀▄  TrustFetch       │",
    "  │ ▐ ▓▓▓ ▌  ─────────────   │",
    "  │  ▀▄▄▄▀   Reliable info   │",
    "  ╰──────────────────────────╯",
    "       ◆ verified output ◆",
];

const ARCH: &[&str] = &[
    "      ╭──────────╮",
    "      │  ▄▀▀▀▄   │",
    "      │ ▐ ▓▓▓ ▌  │",
    "      │  ▀▄▄▄▀   │",
    "      ╰──────────╯",
    "    ◆ TrustFetch ◆",
];

const DEBIAN: &[&str] = &[
    "    ╭─────────────╮",
    "    │   ◐ ◑ ◐     │",
    "    │  Debian     │",
    "    ╰─────────────╯",
    "      TrustFetch",
];

const UBUNTU: &[&str] = &[
    "    ╭─────────────╮",
    "    │  ◯ ◯ ◯ ◯    │",
    "    │   Ubuntu    │",
    "    ╰─────────────╯",
    "      TrustFetch",
];

const FEDORA: &[&str] = &[
    "    ╭─────────────╮",
    "    │    ∞ ∞      │",
    "    │   Fedora    │",
    "    ╰─────────────╯",
    "      TrustFetch",
];

const NIXOS: &[&str] = &[
    "    ╭─────────────╮",
    "    │  ⟨ Nix ⟩    │",
    "    │   NixOS     │",
    "    ╰─────────────╯",
    "      TrustFetch",
];

const GENTOO: &[&str] = &[
    "    ╭─────────────╮",
    "    │   ⟨⟩        │",
    "    │   Gentoo    │",
    "    ╰─────────────╯",
    "      TrustFetch",
];

const MANJARO: &[&str] = &[
    "    ╭─────────────╮",
    "    │  ╱╲ ╱╲      │",
    "    │  Manjaro    │",
    "    ╰─────────────╯",
    "      TrustFetch",
];

const ENDEAVOUR: &[&str] = &[
    "    ╭─────────────╮",
    "    │  ▲ ▲ ▲      │",
    "    │ Endeavour   │",
    "    ╰─────────────╯",
    "      TrustFetch",
];

