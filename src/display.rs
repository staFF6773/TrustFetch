use crate::config::Config;
use crate::info::SystemSnapshot;
use crate::logo;
use crate::theme::{Palette, ThemePreset};
use colored::Colorize;
use serde_json;

pub struct Renderer<'a> {
    config: &'a Config,
    snapshot: &'a SystemSnapshot,
    palette: Palette,
}

impl<'a> Renderer<'a> {
    pub fn new(config: &'a Config, snapshot: &'a SystemSnapshot) -> Self {
        let preset = config.theme_preset();
        Self {
            config,
            snapshot,
            palette: Palette::from_preset(preset),
        }
    }

    pub fn with_theme_override(mut self, theme: &str) -> Self {
        if let Some(p) = ThemePreset::from_str(theme) {
            self.palette = Palette::from_preset(p);
        }
        self
    }

    pub fn print(&self) {
        let lines = self.build_lines();
        for line in lines {
            println!("{line}");
        }
    }

    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self.snapshot)
    }

    fn build_lines(&self) -> Vec<String> {
        let info_lines = self.build_info_lines();
        let logo_lines: Vec<String> = if self.config.display.show_logo {
            logo::lines_for_distro(&self.snapshot.distro_id)
                .into_iter()
                .map(|l| (self.palette.logo)(&l).to_string())
                .collect()
        } else {
            vec![]
        };

        if logo_lines.is_empty() {
            return info_lines;
        }

        let logo_width = logo_lines.iter().map(|l| strip_ansi_len(l)).max().unwrap_or(0);
        let gap = 3;
        let max_rows = logo_lines.len().max(info_lines.len());

        let mut out = Vec::new();
        for i in 0..max_rows {
            let left = logo_lines.get(i).map(|s| s.as_str()).unwrap_or("");
            let right = info_lines.get(i).map(|s| s.as_str()).unwrap_or("");
            let pad = logo_width.saturating_sub(strip_ansi_len(left)) + gap;
            out.push(format!("{left}{:pad$}{right}", "", pad = pad));
        }
        out
    }

    fn build_info_lines(&self) -> Vec<String> {
        let p = &self.palette;
        let s = self.snapshot;
        let icons = self.config.display.use_icons;
        let compact = self.config.display.compact;
        let bar_w = self.config.display.bar_width;

        let mut lines = Vec::new();

        // Header
        let title = &self.config.display.title;
        let tagline = &self.config.custom.tagline;
        lines.push(format!(
            "{}  {}",
            (p.accent)(title),
            (p.muted)(tagline)
        ));
        lines.push(header_rule(p, compact));

        // User @ host highlight
        lines.push(format!(
            "{} {} {} {}",
            (p.label)(&icon(icons, "◆", "user:")),
            (p.value)(&s.username),
            (p.muted)("@"),
            (p.accent)(&s.hostname)
        ));
        lines.push(String::new());

        if self.config.sections.system {
            if !compact {
                lines.push(section_title(p, icons, "System"));
            }
            lines.push(field(
                p,
                icons,
                "󰣇",
                "OS",
                &format!("{} {}", s.distro_name, s.distro_version),
            ));
            lines.push(field(p, icons, "󰘧", "Kernel", &s.kernel));
            lines.push(field(p, icons, "󰀾", "Arch", &s.arch));
            lines.push(field(
                p,
                icons,
                "󰅐",
                "Uptime",
                &format!("{}  {}", s.uptime, (p.muted)("since boot")),
            ));
            if !compact {
                lines.push(field(p, icons, "󰚰", "Boot", &s.boot_time));
            }
            if s.host_model != "—" {
                lines.push(field(p, icons, "󰌢", "Host", &s.host_model));
            }
            lines.push(String::new());
        }

        if self.config.sections.hardware {
            if !compact {
                lines.push(section_title(p, icons, "Hardware"));
            }
            lines.push(field(p, icons, "󰻠", "CPU", &s.cpu));
            lines.push(field(p, icons, "󰘚", "Cores", &s.cpu_cores));
            if s.gpu != "—" {
                lines.push(field(p, icons, "󰢮", "GPU", &s.gpu));
            }
            lines.push(bar_field(
                p,
                icons,
                "󰍛",
                "Memory",
                &format!("{:.1} / {:.1} GiB", s.memory.used_gb, s.memory.total_gb),
                s.memory.percent,
                bar_w,
            ));
            if s.swap.total_gb > 0.01 {
                lines.push(bar_field(
                    p,
                    icons,
                    "󰓡",
                    "Swap",
                    &format!("{:.1} / {:.1} GiB", s.swap.used_gb, s.swap.total_gb),
                    s.swap.percent,
                    bar_w,
                ));
            }
            for disk in &s.disks {
                lines.push(bar_field(
                    p,
                    icons,
                    "󰋊",
                    &format!("Disk {}", disk.mount),
                    &format!("{:.1} / {:.1} GiB", disk.used_gb, disk.total_gb),
                    disk.percent,
                    bar_w,
                ));
            }
            lines.push(String::new());
        }

        if self.config.sections.software {
            if !compact {
                lines.push(section_title(p, icons, "Environment"));
            }
            lines.push(field(
                p,
                icons,
                "󰨳",
                "Desktop",
                &format!("{} ({})", s.desktop, s.wm),
            ));
            lines.push(field(p, icons, "󰆍", "Shell", &s.shell));
            lines.push(field(p, icons, "󰆍", "Terminal", &s.terminal));
            lines.push(field(p, icons, "󰏗", "Packages", &s.packages));
            lines.push(field(p, icons, "󰗊", "Locale", &s.locale));
            lines.push(String::new());
        }

        if self.config.sections.network && s.local_ip != "—" {
            if !compact {
                lines.push(section_title(p, icons, "Network"));
            }
            lines.push(field(p, icons, "󰩟", "Local IP", &s.local_ip));
            lines.push(String::new());
        }

        for (label, value) in &s.custom_fields {
            lines.push(field(p, icons, "󰒓", label, value));
        }

        if self.config.sections.colors {
            lines.push(color_palette(p));
        }

        // Footer
        lines.push((p.muted)("─".repeat(42).as_str()).to_string());
        lines.push(format!(
            "{} {}",
            (p.muted)("Rendered by"),
            (p.accent)("TrustFetch")
        ));

        lines
    }
}

fn section_title(p: &Palette, icons: bool, name: &str) -> String {
    let bullet = icon(icons, "▸", ">");
    (p.header)(&format!("{bullet} {name}")).to_string()
}

fn header_rule(p: &Palette, compact: bool) -> String {
    let len = if compact { 28 } else { 36 };
    (p.muted)(&"─".repeat(len)).to_string()
}

fn field(p: &Palette, icons: bool, icon_glyph: &str, label: &str, value: &str) -> String {
    let ic = icon(icons, icon_glyph, "");
    let label_pad = 12;
    format!(
        "  {} {:label_pad$} {}",
        ic,
        (p.label)(label),
        (p.value)(value),
        label_pad = label_pad
    )
}

fn bar_field(
    p: &Palette,
    icons: bool,
    icon_glyph: &str,
    label: &str,
    value: &str,
    percent: f32,
    width: usize,
) -> String {
    let bar = progress_bar(p, percent, width);
    let pct = format!("{:.0}%", percent);
    format!(
        "  {} {:12} {} {} {}",
        icon(icons, icon_glyph, ""),
        (p.label)(label),
        (p.value)(value),
        bar,
        (p.muted)(&pct)
    )
}

fn progress_bar(p: &Palette, percent: f32, width: usize) -> String {
    let filled = ((percent / 100.0) * width as f32).round() as usize;
    let filled = filled.min(width);
    let empty = width - filled;
    format!(
        "{}{}",
        (p.bar_fill)(&"█".repeat(filled)),
        (p.bar_empty)(&"░".repeat(empty))
    )
}

fn color_palette(p: &Palette) -> String {
    let blocks = ["black", "red", "green", "yellow", "blue", "magenta", "cyan", "white"];
    let mut s = format!("  {} ", (p.label)("Colors"));
    for (i, name) in blocks.iter().enumerate() {
        let block = "██";
        let colored_block = match *name {
            "black" => block.black(),
            "red" => block.red(),
            "green" => block.green(),
            "yellow" => block.yellow(),
            "blue" => block.blue(),
            "magenta" => block.magenta(),
            "cyan" => block.cyan(),
            "white" => block.white(),
            _ => block.normal(),
        };
        s.push_str(&colored_block.to_string());
        if i < 7 {
            s.push(' ');
        }
    }
    s
}

fn icon(use_icons: bool, nerd: &str, ascii: &str) -> String {
    if use_icons {
        nerd.to_string()
    } else {
        ascii.to_string()
    }
}

fn strip_ansi_len(s: &str) -> usize {
    let mut visible = 0;
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            if chars.next() == Some('[') {
                for ch in chars.by_ref() {
                    if ch == 'm' {
                        break;
                    }
                }
            }
        } else {
            visible += 1;
        }
    }
    visible
}
