use std::fs;
use std::net::UdpSocket;
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct OsRelease {
    pub distro_id: String,
    pub distro_name: String,
    pub distro_version: String,
}

pub fn read_os_release() -> OsRelease {
    let content = fs::read_to_string("/etc/os-release").unwrap_or_default();
    let map = parse_key_value_file(&content);

    let id = map
        .get("ID")
        .cloned()
        .or_else(|| map.get("ID_LIKE").cloned())
        .unwrap_or_else(|| "linux".into());

    let name = map
        .get("PRETTY_NAME")
        .or(map.get("NAME"))
        .cloned()
        .unwrap_or_else(|| "Linux".into());

    let version = map
        .get("VERSION_ID")
        .or(map.get("BUILD_ID"))
        .cloned()
        .unwrap_or_else(|| "—".into());

    OsRelease {
        distro_id: id.to_lowercase(),
        distro_name: name,
        distro_version: version,
    }
}

pub fn format_uptime(secs: u64) -> String {
    let d = Duration::from_secs(secs);
    let days = d.as_secs() / 86400;
    let hours = (d.as_secs() % 86400) / 3600;
    let mins = (d.as_secs() % 3600) / 60;

    if days > 0 {
        format!("{days}d {hours}h {mins}m")
    } else if hours > 0 {
        format!("{hours}h {mins}m")
    } else {
        format!("{mins}m")
    }
}

pub fn format_boot_time(secs: u64) -> String {
    use std::process::Command;

    let out = Command::new("date")
        .args(["-d", &format!("@{secs}"), "+%Y-%m-%d %H:%M"])
        .output()
        .or_else(|_| {
            Command::new("date")
                .args(["-r", &secs.to_string(), "+%Y-%m-%d %H:%M"])
                .output()
        });

    match out {
        Ok(o) if o.status.success() => {
            String::from_utf8_lossy(&o.stdout).trim().to_string()
        }
        _ => {
            let hour = (secs % 86400) / 3600;
            let min = (secs % 3600) / 60;
            format!("@{} ({hour:02}:{min:02})", secs)
        }
    }
}

pub fn local_ip() -> String {
    UdpSocket::bind("0.0.0.0:0")
        .and_then(|s| {
            s.connect("10.255.255.255:1")?;
            s.local_addr().map(|a| a.ip().to_string())
        })
        .unwrap_or_else(|_| "—".into())
}

fn parse_key_value_file(content: &str) -> std::collections::HashMap<String, String> {
    let mut map = std::collections::HashMap::new();
    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            let v = v.trim_matches('"').to_string();
            map.insert(k.to_string(), v);
        }
    }
    map
}
