use std::env;
use std::fs;
use std::process::Command;

pub fn shell() -> String {
    env::var("SHELL")
        .ok()
        .and_then(|p| {
            std::path::Path::new(&p)
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
        })
        .unwrap_or_else(|| "—".into())
}

pub fn terminal() -> String {
    env::var("TERM_PROGRAM")
        .ok()
        .or_else(|| env::var("TERMINAL_EMULATOR").ok())
        .or_else(|| read_parent_comm())
        .unwrap_or_else(|| env::var("TERM").unwrap_or_else(|_| "—".into()))
}

fn read_parent_comm() -> Option<String> {
    let ppid = fs::read_to_string("/proc/self/stat")
        .ok()?
        .split_whitespace()
        .nth(3)?
        .parse::<u32>()
        .ok()?;
    let comm = fs::read_to_string(format!("/proc/{ppid}/comm")).ok()?;
    let name = comm.trim().trim_matches(&['[', ']'][..]).to_string();
    if name.is_empty() || name == "trustfetch" {
        None
    } else {
        Some(name)
    }
}

pub fn desktop_and_wm() -> (String, String) {
    let desktop = env::var("XDG_CURRENT_DESKTOP")
        .or_else(|_| env::var("DESKTOP_SESSION"))
        .unwrap_or_else(|_| "—".into());

    let wm = env::var("XDG_SESSION_TYPE").unwrap_or_else(|_| "—".into());

    (desktop, wm)
}

pub fn package_count(distro_id: &str) -> String {
    let count = match distro_id {
        "arch" | "archlinux" | "manjaro" | "endeavouros" => {
            run_command("pacman -Qq 2>/dev/null | wc -l")
        }
        "debian" | "ubuntu" | "linuxmint" | "pop" => {
            run_command("dpkg -l 2>/dev/null | tail -n +6 | wc -l")
        }
        "fedora" | "rhel" | "centos" => {
            run_command("rpm -qa 2>/dev/null | wc -l")
        }
        "nixos" => run_command("nix-store -qR /run/current-system 2>/dev/null | wc -l"),
        "gentoo" => run_command("qlist -I 2>/dev/null | wc -l"),
        "opensuse" | "suse" => run_command("rpm -qa 2>/dev/null | wc -l"),
        _ => run_command("pacman -Qq 2>/dev/null | wc -l"),
    };
    let count = count.trim();
    if count.is_empty() || count == "0" {
        "—".into()
    } else {
        format!("{count} pkgs")
    }
}

pub fn locale() -> String {
    env::var("LC_ALL")
        .or_else(|_| env::var("LC_MESSAGES"))
        .or_else(|_| env::var("LANG"))
        .unwrap_or_else(|_| "—".into())
}

pub fn run_command(cmd: &str) -> String {
    let output = if cmd.contains('|') || cmd.contains("&&") {
        Command::new("sh").arg("-c").arg(cmd).output()
    } else {
        let parts: Vec<&str> = cmd.split_whitespace().collect();
        if parts.is_empty() {
            return "—".into();
        }
        Command::new(parts[0]).args(&parts[1..]).output()
    };

    match output {
        Ok(o) if o.status.success() => {
            String::from_utf8_lossy(&o.stdout).trim().to_string()
        }
        _ => "—".into(),
    }
}
