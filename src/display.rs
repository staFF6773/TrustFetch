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
        Self {
            config,
            snapshot,
            palette: palette_for(config, None),
        }
    }

    pub fn with_theme_override(mut self, theme: &str) -> Self {
        self.palette = palette_for(self.config, Some(theme));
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

        let is_high_res_image = self.config.display.show_logo 
            && self.config.logo.source.to_lowercase() == "image" 
            && self.config.logo.format.as_deref().unwrap_or("symbols").to_lowercase() != "symbols";

        if is_high_res_image {
            let raw_lines = logo::lines_for_config(&self.config.logo, &self.snapshot.distro_id);
            if raw_lines.is_empty() {
                return info_lines;
            }
            let image_seq = &raw_lines[0];
            let h = self.config.logo.height.unwrap_or(16) as usize;
            let w = self.config.logo.width.unwrap_or(32) as usize;
            let x_offset = self.config.logo.x_offset;
            let gap = self.config.logo.padding_right;

            let pos = self.config.logo.position.to_lowercase();

            if pos == "top" {
                let mut out = Vec::new();
                let spaces = " ".repeat(x_offset);
                // Print image and advance cursor by h rows
                out.push(format!("{}{}{}", spaces, image_seq, "\n".repeat(h)));
                out.extend(info_lines);
                return out;
            }

            if pos == "bottom" {
                let mut out = info_lines;
                let spaces = " ".repeat(x_offset);
                out.push(String::new());
                out.push(format!("{}{}", spaces, image_seq));
                // Add newlines to make space for the image at the bottom
                out.push("\n".repeat(h));
                return out;
            }

            if pos == "right" {
                let info_width = info_lines.iter().map(|l| strip_ansi_len(l)).max().unwrap_or(0);
                let text_col = info_width + gap + 1;
                let max_rows = h.max(info_lines.len());
                let mut out = Vec::new();

                // First line prints image at text_col, moves up, prints first info line
                let mut first = format!("\x1b[{}G{}", text_col, image_seq);
                first.push_str(&format!("\x1b[{}A", h));
                if let Some(info) = info_lines.get(0) {
                    first.push_str(info);
                }
                out.push(first);

                for i in 1..max_rows {
                    let mut line = String::new();
                    if i < info_lines.len() {
                        line.push_str(&info_lines[i]);
                    }
                    out.push(line);
                }
                return out;
            }

            // Default: LEFT position
            let text_col = w + x_offset + gap + 1;
            let max_rows = h.max(info_lines.len());
            let mut out = Vec::new();

            // First line prints image with x_offset, moves up, goes to text_col, prints first info line
            let mut first = " ".repeat(x_offset);
            first.push_str(image_seq);
            first.push_str(&format!("\x1b[{}A", h));
            first.push_str(&format!("\x1b[{}G", text_col));
            if let Some(info) = info_lines.get(0) {
                first.push_str(info);
            }
            out.push(first);

            for i in 1..max_rows {
                let mut line = String::new();
                if i < info_lines.len() {
                    line.push_str(&format!("\x1b[{}G", text_col));
                    line.push_str(&info_lines[i]);
                }
                out.push(line);
            }
            return out;
        }

        let mut logo_lines: Vec<String> = if self.config.display.show_logo {
            let mut raw_lines = logo::lines_for_config(&self.config.logo, &self.snapshot.distro_id)
                .into_iter()
                .map(|l| self.palette.logo(&l).to_string())
                .collect::<Vec<String>>();

            // Apply X offset (left margin)
            if !raw_lines.is_empty() && self.config.logo.x_offset > 0 {
                let spaces = " ".repeat(self.config.logo.x_offset);
                raw_lines = raw_lines
                    .into_iter()
                    .map(|l| format!("{spaces}{l}"))
                    .collect();
            }

            // Apply Y offset (top margin) - only for text/ascii logos
            if !raw_lines.is_empty() && self.config.logo.y_offset > 0 && self.config.logo.source.to_lowercase() != "image" {
                let mut new_lines = vec![String::new(); self.config.logo.y_offset];
                new_lines.extend(raw_lines);
                raw_lines = new_lines;
            }

            raw_lines
        } else {
            vec![]
        };

        if logo_lines.is_empty() {
            return info_lines;
        }

        let pos = self.config.logo.position.to_lowercase();

        // 1. TOP POSITION
        if pos == "top" {
            let mut out = logo_lines;
            out.push(String::new()); // spacing between logo and info
            out.extend(info_lines);
            return out;
        }

        // 2. BOTTOM POSITION
        if pos == "bottom" {
            let mut out = info_lines;
            out.push(String::new()); // spacing between info and logo
            out.extend(logo_lines);
            return out;
        }

        // Apply Vertical Alignment for LEFT/RIGHT positions - only for text/ascii logos
        if logo_lines.len() < info_lines.len() && self.config.logo.source.to_lowercase() != "image" {
            let diff = info_lines.len() - logo_lines.len();
            let pad_top = match self.config.logo.vertical_align.to_lowercase().as_str() {
                "center" => diff / 2,
                "bottom" => diff,
                _ => 0,
            };
            if pad_top > 0 {
                let mut new_lines = vec![String::new(); pad_top];
                new_lines.extend(logo_lines);
                logo_lines = new_lines;
            }
        }

        let gap = self.config.logo.padding_right;
        let max_rows = logo_lines.len().max(info_lines.len());

        let mut out = Vec::new();

        if pos == "right" {
            let info_width = info_lines.iter().map(|l| strip_ansi_len(l)).max().unwrap_or(0);
            for i in 0..max_rows {
                let left = logo_lines.get(i).map(|s| s.as_str()).unwrap_or("");
                let right = info_lines.get(i).map(|s| s.as_str()).unwrap_or("");
                let pad = (info_width.saturating_sub(strip_ansi_len(right)) + gap).min(1000);
                out.push(format!("{right}{:pad$}{left}", "", pad = pad));
            }
        } else {
            // Default: LEFT position
            let logo_width = if self.config.logo.source.to_lowercase() == "image" {
                let img_w = self.config.logo.width.unwrap_or(32) as usize;
                img_w + self.config.logo.x_offset
            } else {
                logo_lines.iter().map(|l| strip_ansi_len(l)).max().unwrap_or(0)
            };

            for i in 0..max_rows {
                let left = logo_lines.get(i).map(|s| s.as_str()).unwrap_or("");
                let right = info_lines.get(i).map(|s| s.as_str()).unwrap_or("");
                let pad = (logo_width.saturating_sub(strip_ansi_len(left)) + gap).min(1000);
                out.push(format!("{left}{:pad$}{right}", "", pad = pad));
            }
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
            p.accent(title),
            p.muted(tagline)
        ));
        lines.push(header_rule(p, compact));

        // User @ host highlight
        lines.push(format!(
            "{} {} {} {}",
            p.label(&icon(icons, "◆", "user:")),
            p.value(&s.username),
            p.muted("@"),
            p.accent(&s.hostname)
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
                &format!("{}  {}", s.uptime, p.muted("since boot")),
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
        lines.push(p.muted("─".repeat(42).as_str()).to_string());
        lines.push(format!(
            "{} {}",
            p.muted("Rendered by"),
            p.accent("TrustFetch")
        ));

        lines
    }
}

fn section_title(p: &Palette, icons: bool, name: &str) -> String {
    let bullet = icon(icons, "▸", ">");
    p.header(&format!("{bullet} {name}")).to_string()
}

fn header_rule(p: &Palette, compact: bool) -> String {
    let len = if compact { 28 } else { 36 };
    p.muted(&"─".repeat(len)).to_string()
}

fn field(p: &Palette, icons: bool, icon_glyph: &str, label: &str, value: &str) -> String {
    let ic = icon(icons, icon_glyph, "");
    let label_pad = 12;
    format!(
        "  {} {:label_pad$} {}",
        ic,
        p.label(label),
        p.value(value),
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
        p.label(label),
        p.value(value),
        bar,
        p.muted(&pct)
    )
}

fn progress_bar(p: &Palette, percent: f32, width: usize) -> String {
    let filled = ((percent / 100.0) * width as f32).round() as usize;
    let filled = filled.min(width);
    let empty = width - filled;
    format!(
        "{}{}",
        p.bar_fill(&"█".repeat(filled)),
        p.bar_empty(&"░".repeat(empty))
    )
}

fn color_palette(p: &Palette) -> String {
    let blocks = ["black", "red", "green", "yellow", "blue", "magenta", "cyan", "white"];
    let mut s = format!("  {} ", p.label("Colors"));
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
            match chars.peek() {
                Some('[') => {
                    // CSI sequence: ESC [ ... <command_byte>
                    let _ = chars.next(); // consume '['
                    for ch in chars.by_ref() {
                        if (0x40..=0x7E).contains(&(ch as u32)) {
                            break;
                        }
                    }
                }
                Some(']') | Some('P') | Some('_') | Some('^') => {
                    // OSC, DCS, APC, PM sequences: ESC <char> ... ST (\x1b\\) or BEL (\x07)
                    let _ = chars.next(); // consume the identifier
                    while let Some(ch) = chars.next() {
                        if ch == '\x07' {
                            break;
                        }
                        if ch == '\x1b' {
                            if chars.peek() == Some(&'\\') {
                                let _ = chars.next(); // consume '\\'
                                break;
                            }
                        }
                    }
                }
                Some(_) => {
                    // Other escape sequences (e.g. standard 2-byte escape sequence like ESC N)
                    let _ = chars.next();
                }
                None => {}
            }
        } else {
            visible += 1;
        }
    }
    visible
}

fn palette_for(config: &Config, theme_override: Option<&str>) -> Palette {
    let name = theme_override.unwrap_or(config.theme.preset.as_str());
    let base = if let Some(p) = ThemePreset::from_str(name) {
        Palette::from_preset(p)
    } else {
        Palette::from_preset(ThemePreset::default())
    };

    let base = match config.themes.get(name) {
        Some(overrides) => base.with_overrides(overrides),
        None => base,
    };

    base.with_overrides(&config.theme.colors)
}
