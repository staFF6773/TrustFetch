use super::{DiskInfo, MemoryInfo};
use std::fs;
use sysinfo::{CpuRefreshKind, Disks, System};

pub fn cpu_name(sys: &System) -> String {
    sys.cpus()
        .first()
        .map(|c| c.brand().trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Unknown CPU".into())
}

pub fn cpu_cores(sys: &System) -> String {
    let physical = sys.physical_core_count().unwrap_or(0);
    let logical = sys.cpus().len();
    if physical > 0 && physical != logical {
        format!("{physical}P / {logical}L")
    } else {
        format!("{logical} cores")
    }
}

pub fn memory_info(sys: &System) -> MemoryInfo {
    let total = sys.total_memory() as f64 / 1_073_741_824.0;
    let used = sys.used_memory() as f64 / 1_073_741_824.0;
    let percent = if sys.total_memory() > 0 {
        (sys.used_memory() as f32 / sys.total_memory() as f32) * 100.0
    } else {
        0.0
    };
    MemoryInfo {
        used_gb: round2(used),
        total_gb: round2(total),
        percent,
    }
}

pub fn swap_info(sys: &System) -> MemoryInfo {
    let total = sys.total_swap() as f64 / 1_073_741_824.0;
    let used = sys.used_swap() as f64 / 1_073_741_824.0;
    let percent = if sys.total_swap() > 0 {
        (sys.used_swap() as f32 / sys.total_swap() as f32) * 100.0
    } else {
        0.0
    };
    MemoryInfo {
        used_gb: round2(used),
        total_gb: round2(total),
        percent,
    }
}

pub fn disk_info() -> Vec<DiskInfo> {
    let disks = Disks::new_with_refreshed_list();
    let mut out = Vec::new();

    for d in disks.list() {
        let mount = d.mount_point().display().to_string();
        if mount == "/dev" || mount.starts_with("/run") || mount.starts_with("/sys") {
            continue;
        }
        let total = d.total_space() as f64 / 1_073_741_824.0;
        let available = d.available_space() as f64 / 1_073_741_824.0;
        let used = total - available;
        let percent = if total > 0.0 {
            ((used / total) * 100.0) as f32
        } else {
            0.0
        };
        if total < 0.5 {
            continue;
        }
        out.push(DiskInfo {
            mount,
            used_gb: round2(used),
            total_gb: round2(total),
            percent,
        });
    }

    out.sort_by(|a, b| {
        if a.mount == "/" {
            std::cmp::Ordering::Less
        } else if b.mount == "/" {
            std::cmp::Ordering::Greater
        } else {
            a.mount.cmp(&b.mount)
        }
    });

    if out.len() > 3 {
        out.truncate(3);
    }
    out
}

pub fn gpu_name() -> String {
    if let Ok(entries) = fs::read_dir("/sys/class/drm") {
        for entry in entries.flatten() {
            let name_path = entry.path().join("device/product_name");
            if name_path.exists() {
                if let Ok(name) = fs::read_to_string(&name_path) {
                    let name = name.trim().to_string();
                    if !name.is_empty() {
                        return name;
                    }
                }
            }
        }
    }

    read_first_line("/sys/class/drm/card0/device/vendor")
        .map(|_| "Integrated GPU".into())
        .unwrap_or_else(|| "—".into())
}

pub fn host_model() -> String {
    read_trimmed("/sys/devices/virtual/dmi/id/product_name")
        .or_else(|| read_trimmed("/sys/devices/virtual/dmi/id/board_name"))
        .unwrap_or_else(|| "—".into())
}

fn read_trimmed(path: &str) -> Option<String> {
    let s = fs::read_to_string(path).ok()?;
    let s = s.trim().to_string();
    if s.is_empty() || s == "To be filled by O.E.M." {
        None
    } else {
        Some(s)
    }
}

fn read_first_line(path: &str) -> Option<String> {
    fs::read_to_string(path)
        .ok()
        .map(|s| s.lines().next().unwrap_or("").trim().to_string())
        .filter(|s| !s.is_empty())
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

#[allow(dead_code)]
pub fn refresh_cpu(sys: &mut System) {
    sys.refresh_cpu_specifics(CpuRefreshKind::everything());
}
