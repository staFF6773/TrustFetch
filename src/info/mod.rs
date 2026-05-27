mod hardware;
mod software;
mod system;

use crate::config::Config;
use serde::Serialize;


#[derive(Debug, Clone, Serialize)]
pub struct SystemSnapshot {
    pub distro_id: String,
    pub distro_name: String,
    pub distro_version: String,
    pub hostname: String,
    pub username: String,
    pub kernel: String,
    pub arch: String,
    pub uptime: String,
    pub boot_time: String,
    pub cpu: String,
    pub cpu_cores: String,
    pub memory: MemoryInfo,
    pub swap: MemoryInfo,
    pub disks: Vec<DiskInfo>,
    pub gpu: String,
    pub shell: String,
    pub terminal: String,
    pub desktop: String,
    pub wm: String,
    pub packages: String,
    pub locale: String,
    pub host_model: String,
    pub local_ip: String,
    pub custom_fields: Vec<(String, String)>,
}

#[derive(Debug, Clone, Serialize)]
pub struct MemoryInfo {
    pub used_gb: f64,
    pub total_gb: f64,
    pub percent: f32,
}

#[derive(Debug, Clone, Serialize)]
pub struct DiskInfo {
    pub mount: String,
    pub used_gb: f64,
    pub total_gb: f64,
    pub percent: f32,
}

pub fn collect(config: &Config) -> SystemSnapshot {
    let mut sys = sysinfo::System::new_all();
    sys.refresh_all();

    let os = system::read_os_release();
    let hostname = sysinfo::System::host_name().unwrap_or_else(|| "unknown".into());
    let username = whoami::username();
    let kernel = sysinfo::System::kernel_version().unwrap_or_else(|| "unknown".into());
    let arch = whoami::arch().to_string();
    let uptime = system::format_uptime(sysinfo::System::uptime());
    let boot_time = system::format_boot_time(sysinfo::System::boot_time());

    let cpu = hardware::cpu_name(&sys);
    let cpu_cores = hardware::cpu_cores(&sys);
    let memory = hardware::memory_info(&sys);
    let swap = hardware::swap_info(&sys);
    let disks = hardware::disk_info();
    let gpu = hardware::gpu_name();

    let shell = software::shell();
    let terminal = software::terminal();
    let (desktop, wm) = software::desktop_and_wm();
    let packages = software::package_count(&os.distro_id);
    let locale = software::locale();
    let host_model = hardware::host_model();
    let local_ip = system::local_ip();

    let custom_fields = config
        .custom
        .fields
        .iter()
        .map(|f| (f.label.clone(), software::run_command(&f.command)))
        .collect();

    SystemSnapshot {
        distro_id: os.distro_id,
        distro_name: os.distro_name,
        distro_version: os.distro_version,
        hostname,
        username,
        kernel,
        arch,
        uptime,
        boot_time,
        cpu,
        cpu_cores,
        memory,
        swap,
        disks,
        gpu,
        shell,
        terminal,
        desktop,
        wm,
        packages,
        locale,
        host_model,
        local_ip,
        custom_fields,
    }
}
