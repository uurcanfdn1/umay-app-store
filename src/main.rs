#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

use eframe::egui::{
    self, Align, Align2, Color32, ColorImage, CornerRadius, FontData, FontDefinitions, FontFamily,
    FontId, Margin, RichText, Sense, Stroke, TextureHandle, TextureOptions, Vec2,
};
use std::collections::{HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};

const PRIMARY: Color32 = Color32::from_rgb(0, 129, 255);
// New installations start dark; after the first theme change the saved
// preference overrides this default on every launch.
static DARK_THEME: AtomicBool = AtomicBool::new(true);

fn theme_settings_path() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA")
        .or_else(|| std::env::var_os("APPDATA"))
        .map(|root| PathBuf::from(root).join("UmayMarket").join("theme.txt"))
}

fn parse_saved_theme(value: &str) -> bool {
    match value.trim().to_ascii_lowercase().as_str() {
        "light" => false,
        "dark" => true,
        _ => true, // Missing/corrupted settings use the dark default.
    }
}

fn read_theme_setting(path: &Path) -> bool {
    std::fs::read_to_string(path)
        .map(|value| parse_saved_theme(&value))
        .unwrap_or(true)
}

fn restore_theme_preference() {
    let dark = theme_settings_path().is_none_or(|path| read_theme_setting(&path));
    DARK_THEME.store(dark, Ordering::Relaxed);
}

fn write_theme_setting(path: &Path, dark: bool) -> std::io::Result<()> {
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)?;
    }
    std::fs::write(path, if dark { "dark\n" } else { "light\n" })
}

fn persist_theme_preference(dark: bool) -> std::io::Result<()> {
    let path = theme_settings_path().ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "Windows kullanıcı ayarları klasörü bulunamadı",
        )
    })?;
    write_theme_setting(&path, dark)
}

#[cfg(test)]
mod theme_tests {
    use super::*;

    #[test]
    fn defaults_to_dark_when_missing_or_invalid() {
        assert!(parse_saved_theme(""));
        assert!(parse_saved_theme("unknown"));
        assert!(parse_saved_theme("  DARK\n"));
        assert!(!parse_saved_theme(" Light \n"));
    }

    #[test]
    fn saves_and_restores_both_theme_choices() {
        let unique = format!(
            "umay-theme-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        );
        let folder = std::env::temp_dir().join(unique);
        let file = folder.join("theme.txt");
        assert!(read_theme_setting(&file));
        write_theme_setting(&file, false).unwrap();
        assert!(!read_theme_setting(&file));
        write_theme_setting(&file, true).unwrap();
        assert!(read_theme_setting(&file));
        std::fs::remove_dir_all(folder).unwrap();
    }
}

fn dark_theme() -> bool {
    DARK_THEME.load(Ordering::Relaxed)
}
fn background() -> Color32 {
    if dark_theme() {
        Color32::from_rgb(31, 33, 39)
    } else {
        Color32::WHITE
    }
}
fn sidebar_fill() -> Color32 {
    if dark_theme() {
        Color32::from_rgb(24, 25, 29)
    } else {
        Color32::from_rgb(243, 245, 248)
    }
}
fn surface() -> Color32 {
    if dark_theme() {
        Color32::from_rgb(42, 45, 52)
    } else {
        Color32::from_rgb(243, 245, 248)
    }
}
fn card() -> Color32 {
    if dark_theme() {
        Color32::from_rgb(45, 48, 56)
    } else {
        Color32::WHITE
    }
}
fn hover() -> Color32 {
    if dark_theme() {
        Color32::from_rgb(55, 60, 69)
    } else {
        Color32::from_rgb(234, 244, 255)
    }
}
fn text_color() -> Color32 {
    if dark_theme() {
        Color32::from_rgb(240, 244, 250)
    } else {
        Color32::from_rgb(27, 34, 45)
    }
}
fn muted() -> Color32 {
    if dark_theme() {
        Color32::from_rgb(182, 190, 203)
    } else {
        Color32::from_rgb(97, 107, 121)
    }
}
fn line_color() -> Color32 {
    if dark_theme() {
        Color32::from_rgb(56, 60, 69)
    } else {
        Color32::from_rgb(229, 231, 235)
    }
}

mod icon_assets;
mod screenshot_assets;
mod github_apps;
mod self_update;
mod orphans;

mod catalog {
    use super::Color32;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Category {
        Umay,
        Games,
        Internet,
        Media,
        Developer,
        System,
    }

    impl Category {
        pub const ALL: [Self; 6] = [
            Self::Umay,
            Self::Games,
            Self::Internet,
            Self::Media,
            Self::Developer,
            Self::System,
        ];

        pub fn label(self) -> &'static str {
            match self {
                Self::Umay => "Umay Uygulamaları",
                Self::Games => "Oyun & İletişim",
                Self::Internet => "İnternet & Tarayıcı",
                Self::Media => "Multimedya & Tasarım",
                Self::Developer => "Geliştirici & Kod",
                Self::System => "Sistem & Yardımcı",
            }
        }

        pub fn short_label(self) -> &'static str {
            match self {
                Self::Umay => "Umay",
                Self::Games => "Oyun",
                Self::Internet => "Tarayıcı",
                Self::Developer => "Geliştirici",
                Self::Media => "Multimedya",
                Self::System => "Sistem",
            }
        }

        pub fn accent(self) -> Color32 {
            match self {
                Self::Umay => Color32::from_rgb(43, 152, 233),
                Self::Games => Color32::from_rgb(132, 104, 236),
                Self::Internet => Color32::from_rgb(69, 150, 238),
                Self::Media => Color32::from_rgb(230, 119, 152),
                Self::Developer => Color32::from_rgb(72, 178, 160),
                Self::System => Color32::from_rgb(224, 154, 84),
            }
        }
    }

    #[derive(Debug, Clone)]
    pub struct AppInfo {
        pub id: String,
        pub name: String,
        pub publisher: String,
        pub summary: String,
        pub description: String,
        pub category: Category,
        pub initials: String,
        pub accent: Color32,
    }

    impl AppInfo {
        pub fn new(
            id: &str,
            name: &str,
            publisher: &str,
            summary: &str,
            category: Category,
            accent: u32,
        ) -> Self {
            Self {
                id: id.to_owned(),
                name: name.to_owned(),
                publisher: publisher.to_owned(),
                summary: summary.to_owned(),
                description: format!(
                    "{name}, Windows bilgisayarınızda kullanabileceğiniz bir uygulamadır. {summary} Umay Market ile uygulamayı güvenle winget kataloğundan yükleyebilir, güncelleyebilir ve kaldırabilirsiniz."
                ),
                category,
                initials: initials(name),
                accent: Color32::from_rgb(
                    ((accent >> 16) & 255) as u8,
                    ((accent >> 8) & 255) as u8,
                    (accent & 255) as u8,
                ),
            }
        }

        pub fn external(id: &str, name: &str) -> Self {
            let lower = format!("{} {}", name, id).to_lowercase();
            let category = if ["browser", "chrome", "firefox", "opera", "edge", "internet"]
                .iter()
                .any(|word| lower.contains(word))
            {
                Category::Internet
            } else if ["steam", "game", "discord", "telegram", "zoom", "teams"]
                .iter()
                .any(|word| lower.contains(word))
            {
                Category::Games
            } else if [
                "code",
                "visualstudio",
                "python",
                "git.",
                "nodejs",
                "rust",
                "docker",
            ]
            .iter()
            .any(|word| lower.contains(word))
            {
                Category::Developer
            } else if ["vlc", "photo", "video", "music", "image", "studio", "audio"]
                .iter()
                .any(|word| lower.contains(word))
            {
                Category::Media
            } else {
                Category::System
            };

            let mut item = Self::new(
                id,
                name,
                "Winget kataloğu",
                "Windows için kullanılabilir uygulama.",
                category,
                0x6575cb,
            );
            item.description =
                format!("{name} uygulaması winget paket yöneticisi aracılığıyla yönetilir.");
            item
        }
    }

    pub fn initials(name: &str) -> String {
        let words: Vec<_> = name
            .split(|c: char| !c.is_alphanumeric())
            .filter(|part| !part.is_empty())
            .collect();
        if words.len() > 1 {
            words
                .iter()
                .take(2)
                .filter_map(|part| part.chars().next())
                .collect::<String>()
                .to_uppercase()
        } else {
            name.chars().take(2).collect::<String>().to_uppercase()
        }
    }

    include!("catalog_data.rs");
}

#[cfg(test)]
mod catalog_tests {
    use super::catalog::{built_in, Category};
    use std::collections::HashSet;

    #[test]
    fn includes_100_unique_complete_official_catalog_entries() {
        let apps = built_in();
        assert_eq!(apps.len(), 100);
        let ids: HashSet<_> = apps.iter().map(|app| app.id.to_ascii_lowercase()).collect();
        assert_eq!(ids.len(), 100, "package IDs must be unique");
        for app in &apps {
            assert!(!app.name.trim().is_empty(), "empty name: {}", app.id);
            assert!(
                !app.publisher.trim().is_empty(),
                "empty publisher: {}",
                app.id
            );
            assert!(
                !app.summary.trim().is_empty(),
                "empty Turkish summary: {}",
                app.id
            );
            assert!(
                !app.initials.trim().is_empty(),
                "empty vector badge: {}",
                app.id
            );
            assert_ne!(app.accent.to_array(), [0, 0, 0, 0], "empty badge color");
        }
    }

    #[test]
    fn honors_five_requested_category_blocks_and_current_package_ids() {
        let apps = built_in();
        for (start, category) in [
            (0, Category::Games),
            (20, Category::Internet),
            (40, Category::Media),
            (60, Category::Developer),
            (80, Category::System),
        ] {
            assert!(apps[start..start + 20]
                .iter()
                .all(|app| app.category == category));
        }
        assert!(apps.iter().any(|app| app.id == "MedalB.V.Medal"));
        assert!(apps.iter().any(|app| app.id == "OpenShot.OpenShot"));
        assert!(apps.iter().any(|app| app.id == "M2Team.NanaZip"));
        assert!(apps.iter().any(|app| app.id == "Ventoy.Ventoy"));
        assert!(apps.iter().any(|app| app.id == "Devolutions.UniGetUI"));
        assert!(!apps.iter().any(|app| app.id == "MartiCliment.UniGetUI"));
        assert!(!apps
            .iter()
            .any(|app| app.id == "BlackmagicDesign.DaVinciResolve"));
    }

    #[test]
    fn all_builtin_catalog_apps_have_valid_embedded_png_icons() {
        let apps = built_in();
        for app in &apps {
            let id = app.id.to_ascii_lowercase();
            let png = crate::icon_assets::embedded_icon(&id)
                .unwrap_or_else(|| panic!("missing real icon for {} ({})", app.name, app.id));
            assert!(
                png.starts_with(b"\x89PNG\r\n\x1a\n"),
                "invalid PNG icon for {}",
                app.id
            );
            let decoded = image::load_from_memory(png)
                .unwrap_or_else(|error| panic!("cannot decode {} icon: {error}", app.id));
            assert!(decoded.width() >= 16 && decoded.height() >= 16, "tiny icon for {}", app.id);
        }
        assert_eq!(apps.len(), 100);
    }

    #[test]
    fn winss_has_distinct_valid_icon_instead_of_dock_icon() {
        let winss = crate::icon_assets::embedded_icon(crate::github_apps::WINSS_ID)
            .expect("WinSS needs its own embedded PNG icon");
        let dock = crate::icon_assets::embedded_icon("github:uurcanfdn1/umay-dock")
            .expect("Umay Dock icon must remain available");
        assert_ne!(winss, dock, "WinSS must not reuse the Dock icon");
        let decoded = image::load_from_memory(winss).expect("WinSS PNG must decode");
        assert!(decoded.width() >= 128 && decoded.height() >= 128);
    }

    #[test]
    fn winss_small_list_icon_is_antialiased_and_keeps_transparency() {
        let original = crate::icon_assets::embedded_icon(crate::github_apps::WINSS_ID)
            .expect("WinSS icon is embedded");
        let small = super::make_winss_list_icon(original)
            .expect("WinSS thumbnail must decode and be resized");
        assert_eq!(small.size, [64, 64]);
        assert_eq!(small.pixels[0].a(), 0, "corners must remain transparent");
        assert_eq!(small.pixels[32 * 64 + 32].a(), 255, "icon background must stay opaque");
        assert!(small.pixels.iter().any(|pixel| {
            pixel.a() > 0 && pixel.a() < 255
        }), "rounded corners should have smooth alpha edges");
    }
}

mod winget {
    use std::collections::VecDeque;
    use std::io::Read;
    use std::process::{Command, Stdio};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::mpsc::{self, RecvTimeoutError, Sender};
    use std::thread;
    use std::time::Duration;

    pub const CANCELLED_MESSAGE: &str = "İşlem kullanıcı tarafından iptal edildi.";

    #[derive(Debug, Clone)]
    pub struct PackageRow {
        pub id: String,
        pub name: String,
        pub version: String,
        pub available: Option<String>,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Action {
        Install,
        Uninstall,
        Upgrade,
    }

    impl Action {
        pub fn label(self) -> &'static str {
            match self {
                Self::Install => "yükleniyor",
                Self::Uninstall => "kaldırılıyor",
                Self::Upgrade => "güncelleniyor",
            }
        }
    }

    #[derive(Debug, Clone)]
    pub struct Operation {
        pub id: String,
        pub name: String,
        pub action: Action,
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct ProgressUpdate {
        pub stage: String,
        pub percent: Option<u8>,
        pub transfer: Option<String>,
        pub speed_bps: Option<u64>,
    }

    // Winget displays the downloaded/total amounts in its progress updates.
    // Use consecutive measurements to estimate the transfer rate; never
    // fabricate a speed when the command doesn't report byte counts.
    #[derive(Default)]
    struct TransferMeter {
        previous: Option<(u64, std::time::Instant)>,
        speed_bps: Option<u64>,
    }

    impl TransferMeter {
        fn record(&mut self, bytes: u64, now: std::time::Instant) -> Option<u64> {
            match self.previous {
                Some((old_bytes, _old_at)) if bytes < old_bytes => {
                    self.previous = Some((bytes, now));
                    self.speed_bps = None;
                }
                Some((old_bytes, old_at)) if bytes > old_bytes => {
                    let elapsed = now.saturating_duration_since(old_at).as_secs_f64();
                    if elapsed >= 0.15 {
                        let measured = ((bytes - old_bytes) as f64 / elapsed) as u64;
                        if measured > 0 {
                            self.speed_bps = Some(match self.speed_bps {
                                Some(previous) => {
                                    (previous as f64 * 0.45 + measured as f64 * 0.55) as u64
                                }
                                None => measured,
                            });
                        }
                        self.previous = Some((bytes, now));
                    }
                }
                None => self.previous = Some((bytes, now)),
                _ => {}
            }
            self.speed_bps
        }

        fn reset(&mut self) {
            self.previous = None;
            self.speed_bps = None;
        }
    }

    fn transferred_bytes(transfer: &str) -> Option<u64> {
        let mut parts = transfer.split_whitespace();
        let amount: f64 = parts.next()?.replace(',', ".").parse().ok()?;
        if !amount.is_finite() || amount < 0.0 {
            return None;
        }
        let multiplier = match parts.next()?.to_ascii_lowercase().as_str() {
            "b" => 1.0,
            "kb" => 1_000.0,
            "mb" => 1_000_000.0,
            "gb" => 1_000_000_000.0,
            "kib" => 1024.0,
            "mib" => 1_048_576.0,
            "gib" => 1_073_741_824.0,
            _ => return None,
        };
        Some((amount * multiplier) as u64)
    }

    // Winget uses carriage returns to repaint its download progress. Both
    // pipes must be drained concurrently so a full stderr pipe cannot block
    // a running installer while the main application keeps responding.
    fn read_stream<R: Read + Send + 'static>(mut reader: R, tx: Sender<String>) {
        thread::spawn(move || {
            let mut chunk = [0u8; 1024];
            let mut current = Vec::with_capacity(256);
            loop {
                match reader.read(&mut chunk) {
                    Ok(0) | Err(_) => break,
                    Ok(len) => {
                        for byte in &chunk[..len] {
                            if *byte == b'\r' || *byte == b'\n' {
                                if !current.is_empty() {
                                    let line = String::from_utf8_lossy(&current).to_string();
                                    let _ = tx.send(line);
                                    current.clear();
                                }
                            } else {
                                current.push(*byte);
                                if current.len() > 4096 {
                                    let line = String::from_utf8_lossy(&current).to_string();
                                    let _ = tx.send(line);
                                    current.clear();
                                }
                            }
                        }
                    }
                }
            }
            if !current.is_empty() {
                let _ = tx.send(String::from_utf8_lossy(&current).to_string());
            }
        });
    }

    fn clean_terminal(text: &str) -> String {
        let mut cleaned = String::new();
        let mut ansi = false;
        for ch in text.chars() {
            if ch == '\u{1b}' {
                ansi = true;
                continue;
            }
            if ansi {
                if ch.is_ascii_alphabetic() {
                    ansi = false;
                }
                continue;
            }
            if ch.is_control() || matches!(ch, '█' | '▒' | '░' | '■' | '▏') {
                continue;
            }
            cleaned.push(ch);
        }
        cleaned.trim().to_owned()
    }

    fn percentage(line: &str) -> Option<u8> {
        let bytes = line.as_bytes();
        for (index, byte) in bytes.iter().enumerate() {
            if *byte != b'%' {
                continue;
            }
            let mut start = index;
            while start > 0 && (bytes[start - 1].is_ascii_digit() || bytes[start - 1] == b'.') {
                start -= 1;
            }
            if start < index {
                if let Ok(pct) = line[start..index].parse::<f32>() {
                    if (0.0..=100.0).contains(&pct) {
                        return Some(pct.round() as u8);
                    }
                }
            }
        }
        None
    }

    fn transfer_info(line: &str) -> Option<String> {
        let tokens: Vec<_> = line.split_whitespace().collect();
        let is_unit = |s: &str| {
            matches!(
                s.to_ascii_lowercase().as_str(),
                "kb" | "mb" | "gb" | "kib" | "mib" | "gib"
            )
        };
        let parts: Vec<String> = tokens
            .windows(2)
            .filter_map(|pair| {
                if is_unit(pair[1]) && pair[0].chars().any(|ch| ch.is_ascii_digit()) {
                    Some(format!("{} {}", pair[0], pair[1]))
                } else {
                    None
                }
            })
            .take(2)
            .collect();
        if parts.is_empty() {
            None
        } else {
            Some(parts.join(" / "))
        }
    }

    pub fn parse_progress_line(line: &str, previous: &ProgressUpdate) -> Option<ProgressUpdate> {
        let clean = clean_terminal(line);
        if clean.is_empty() {
            return None;
        }
        let lower = clean.to_lowercase();
        let stage = if lower.contains("successfully installed")
            || lower.contains("successfully uninstalled")
            || lower.contains("successfully upgraded")
        {
            Some("İşlem tamamlandı".to_owned())
        } else if lower.contains("download") || lower.contains("indiriliyor") {
            Some("İndiriliyor...".to_owned())
        } else if lower.contains("verified")
            || lower.contains("verifying")
            || lower.contains("hash")
            || lower.contains("doğrulan")
        {
            Some("Paket doğrulanıyor...".to_owned())
        } else if lower.contains("starting package install")
            || lower.contains("installing")
            || lower.contains("kuruluyor")
            || lower.contains("yükleniyor")
        {
            Some("Kurulum yapılıyor...".to_owned())
        } else if lower.contains("uninstalling") || lower.contains("kaldırılıyor") {
            Some("Uygulama kaldırılıyor...".to_owned())
        } else {
            None
        };
        let pct = percentage(&clean);
        let transfer = transfer_info(&clean);
        if stage.is_none() && pct.is_none() && transfer.is_none() {
            return None;
        }
        let mut next = previous.clone();
        if let Some(stage) = stage {
            if next.stage != stage {
                next.stage = stage;
                next.percent = None;
                next.transfer = None;
                next.speed_bps = None;
            }
        } else if pct.is_some() && next.stage == "İşlem hazırlanıyor..." {
            next.stage = "İndiriliyor...".to_owned();
        }
        if let Some(pct) = pct {
            next.percent = Some(pct);
        }
        if let Some(transfer) = transfer {
            next.transfer = Some(transfer);
        }
        (next != *previous).then_some(next)
    }

    fn run(args: &[&str]) -> Result<String, String> {
        let mut cmd = Command::new("winget");
        cmd.args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
        }
        let output = cmd.output().map_err(|_| {
            "Windows Paket Yöneticisi (winget) açılamadı. App Installer kurulu olmalı.".to_owned()
        })?;
        let stdout = String::from_utf8_lossy(&output.stdout).to_string();
        if output.status.success() {
            Ok(stdout)
        } else {
            let stderr = String::from_utf8_lossy(&output.stderr);
            let detail = stderr.trim();
            if stdout.contains("No installed package found")
                || stdout.contains("No available upgrade")
                || stdout.contains("No package found matching")
                || stdout.contains("Eşleşen paket bulunamadı")
            {
                Ok(String::new())
            } else if detail.is_empty() {
                Err("İşlem tamamlanamadı. Bağlantıyı veya gerekli izinleri kontrol edin.".into())
            } else {
                Err(format!(
                    "İşlem tamamlanamadı: {}",
                    detail.chars().take(160).collect::<String>()
                ))
            }
        }
    }

    // Winget IDs can contain spaces (e.g. ARP\Machine\X86\BraveSoftware
    // Brave-Browser). Parsing on whitespace silently loses these IDs.
    // Use the actual header column offsets instead.
    fn column(line: &str, start: usize, end: Option<usize>) -> String {
        line.chars()
            .skip(start)
            .take(end.unwrap_or(usize::MAX).saturating_sub(start))
            .collect::<String>()
            .trim()
            .to_owned()
    }

    pub fn parse_rows(output: &str, has_available: bool) -> Vec<PackageRow> {
        let lines: Vec<&str> = output
            .lines()
            .map(|line| line.trim_end_matches('\r'))
            .collect();
        let separator = lines
            .iter()
            .position(|line| line.trim().chars().all(|ch| ch == '-') && line.trim().len() >= 15);
        let Some(separator) = separator else {
            return Vec::new();
        };
        let header = if separator > 0 {
            lines[separator - 1]
        } else {
            return Vec::new();
        };
        let Some(id_start) = header.find("Id") else {
            return Vec::new();
        };
        let Some(version_start) = header.find("Version") else {
            return Vec::new();
        };
        if version_start <= id_start {
            return Vec::new();
        }
        let available_start = header.find("Available");
        let source_start = header.find("Source");
        let version_end = available_start.or(source_start);
        let available_end = source_start;
        let mut rows = Vec::new();
        for line in lines.into_iter().skip(separator + 1) {
            if line.trim().is_empty() {
                continue;
            }
            // Winget prints human-readable summaries after the table. These
            // are not applications and must never become installable rows.
            let summary = line.trim().to_ascii_lowercase();
            if summary.contains("upgrades available.")
                || summary.contains("upgrade available.")
                || summary.contains("package(s) have version numbers that cannot be determined")
                || summary.contains("packages have version numbers that cannot be determined")
            {
                break;
            }
            let name = column(line, 0, Some(id_start));
            let id = column(line, id_start, Some(version_start));
            let version = column(line, version_start, version_end);
            if name.is_empty() || id.is_empty() || version.is_empty() {
                continue;
            }
            let available = if has_available {
                available_start
                    .map(|pos| column(line, pos, available_end))
                    .filter(|value| !value.is_empty())
            } else {
                None
            };
            if has_available && available.is_none() {
                continue;
            }
            rows.push(PackageRow {
                id,
                name,
                version,
                available,
            });
        }
        rows
    }

    pub fn search(query: &str) -> Result<Vec<PackageRow>, String> {
        let text = run(&[
            "search",
            "--query",
            query,
            "--source",
            "winget",
            "--accept-source-agreements",
            "--disable-interactivity",
        ])?;
        Ok(parse_rows(&text, false).into_iter().take(50).collect())
    }

    pub fn scan_installed() -> (Result<Vec<PackageRow>, String>, Vec<crate::orphans::OrphanedRegistration>) {
        let orphans = crate::orphans::scan();
        let winget = run(&[
            "list",
            "--accept-source-agreements",
            "--disable-interactivity",
        ]);
        let mut registry = registry_installed();
        let shortcuts_and_store = windows_app_entries();
        // A second, independently working installation with the same name
        // must not be hidden just because an older Inno key is abandoned.
        let mut live = registry.clone();
        live.extend(shortcuts_and_store.iter().cloned());
        registry.extend(shortcuts_and_store);
        let result = match winget {
            Ok(text) => {
                let mut rows = parse_rows(&text, false);
                rows.retain(|row| !crate::orphans::is_stale_winget_row(row, &orphans, &live));
                rows.append(&mut registry);
                Ok(rows)
            }
            Err(error) if registry.is_empty() => Err(error),
            Err(_) => Ok(registry),
        };
        (result, orphans)
    }

    pub fn list_installed() -> Result<Vec<PackageRow>, String> {
        scan_installed().0
    }

    // A registry entry or winget ID is not guaranteed for per-user and
    // portable applications. A valid Start Menu shortcut points to the real
    // installed executable even when it lives in a sandboxed application
    // directory. We also collect registered Store packages in the same scan.
    pub fn parse_windows_entries(output: &str) -> Vec<PackageRow> {
        output
            .lines()
            .filter_map(|line| {
                let mut parts = line.trim_end_matches('\r').splitn(3, '\t');
                let kind = parts.next()?;
                let name = parts.next()?.trim();
                let identity = parts.next()?.trim();
                if name.is_empty() || identity.is_empty() {
                    return None;
                }
                let id = match kind {
                    "LNK" => format!("Shortcut\\{}", name.to_lowercase()),
                    "APPX" => format!("Appx\\{identity}"),
                    _ => return None,
                };
                Some(PackageRow {
                    id,
                    name: name.to_owned(),
                    version: String::new(),
                    available: None,
                })
            })
            .collect()
    }

    #[cfg(windows)]
    pub(super) fn windows_app_entries() -> Vec<PackageRow> {
        let mut cmd = Command::new("powershell.exe");
        cmd.args([
            "-NoLogo",
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            include_str!("../tools/scan_windows.ps1"),
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
        let Ok(output) = cmd.output() else {
            return Vec::new();
        };
        if !output.status.success() {
            return Vec::new();
        }
        parse_windows_entries(&String::from_utf8_lossy(&output.stdout))
    }

    #[cfg(not(windows))]
    fn windows_app_entries() -> Vec<PackageRow> {
        Vec::new()
    }

    pub fn list_updates() -> Result<Vec<PackageRow>, String> {
        run(&[
            "upgrade",
            "--accept-source-agreements",
            "--disable-interactivity",
        ])
        .map(|text| {
            let orphans = crate::orphans::scan();
            let mut live = registry_installed();
            live.extend(windows_app_entries());
            parse_rows(&text, true).into_iter()
                .filter(|row| !crate::orphans::is_stale_winget_row(row, &orphans, &live))
                .collect()
        })
    }

    #[cfg(windows)]
    fn registry_installed() -> Vec<PackageRow> {
        use winreg::enums::{
            HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_WOW64_32KEY, KEY_WOW64_64KEY,
        };
        use winreg::RegKey;

        let mut rows = Vec::new();
        let path = r"Software\Microsoft\Windows\CurrentVersion\Uninstall";
        for (hive, flags) in [
            (HKEY_CURRENT_USER, KEY_READ | KEY_WOW64_64KEY),
            (HKEY_CURRENT_USER, KEY_READ | KEY_WOW64_32KEY),
            (HKEY_LOCAL_MACHINE, KEY_READ | KEY_WOW64_64KEY),
            (HKEY_LOCAL_MACHINE, KEY_READ | KEY_WOW64_32KEY),
        ] {
            let Ok(root) = RegKey::predef(hive).open_subkey_with_flags(path, flags) else {
                continue;
            };
            for subkey in root.enum_keys().flatten() {
                let Ok(entry) = root.open_subkey(&subkey) else {
                    continue;
                };
                let Ok(name) = entry.get_value::<String, _>("DisplayName") else {
                    continue;
                };
                if name.trim().is_empty() {
                    continue;
                }
                if crate::orphans::is_broken_registry_entry(&entry) {
                    continue;
                }
                let version = entry.get_value("DisplayVersion").unwrap_or_default();
                rows.push(PackageRow {
                    id: format!("Registry\\{subkey}"),
                    name,
                    version,
                    available: None,
                });
            }
        }

        // Discord's per-user Squirrel installations may lack an Uninstall
        // entry. Require a real executable, not just an old folder.
        if let Some(local) = std::env::var_os("LOCALAPPDATA") {
            let dir = std::path::PathBuf::from(local).join("Discord");
            let executable = std::fs::read_dir(dir)
                .ok()
                .into_iter()
                .flatten()
                .filter_map(Result::ok)
                .any(|entry| {
                    entry.file_name().to_string_lossy().starts_with("app-")
                        && entry.path().join("Discord.exe").is_file()
                });
            if executable
                && !rows
                    .iter()
                    .any(|row| row.name.eq_ignore_ascii_case("Discord"))
            {
                rows.push(PackageRow {
                    id: "Registry\\Discord".to_owned(),
                    name: "Discord".to_owned(),
                    version: String::new(),
                    available: None,
                });
            }
        }
        rows
    }

    #[cfg(not(windows))]
    fn registry_installed() -> Vec<PackageRow> {
        Vec::new()
    }

    pub fn execute(
        operation: &Operation,
        cancel: &AtomicBool,
        mut on_progress: impl FnMut(ProgressUpdate),
    ) -> Result<(), String> {
        if cancel.load(Ordering::Relaxed) {
            return Err(CANCELLED_MESSAGE.to_owned());
        }
        let action = match operation.action {
            Action::Install => "install",
            Action::Uninstall => "uninstall",
            Action::Upgrade => "upgrade",
        };
        let mut args = vec![action, "--id", operation.id.as_str(), "--exact", "--silent"];
        if operation.action != Action::Uninstall {
            args.extend(["--accept-package-agreements", "--accept-source-agreements"]);
        }
        args.push("--disable-interactivity");
        let mut cmd = Command::new("winget");
        cmd.args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
        }
        let mut child = cmd
            .spawn()
            .map_err(|_| "Winget açılamadı. Windows App Installer kurulu olmalı.".to_owned())?;
        let (tx, rx) = mpsc::channel();
        if let Some(stdout) = child.stdout.take() {
            read_stream(stdout, tx.clone());
        }
        if let Some(stderr) = child.stderr.take() {
            read_stream(stderr, tx.clone());
        }
        drop(tx);

        let mut tail = VecDeque::with_capacity(8);
        let mut state = ProgressUpdate {
            stage: "İşlem hazırlanıyor...".to_owned(),
            percent: None,
            transfer: None,
            speed_bps: None,
        };
        let mut meter = TransferMeter::default();
        loop {
            // A running winget installer may stop printing output entirely.
            // Timeout-based polling keeps the Cancel button responsive even
            // if both stdout/stderr pipes are silent for several minutes.
            if cancel.load(Ordering::Relaxed) {
                let _ = child.kill();
                let _ = child.wait();
                return Err(CANCELLED_MESSAGE.to_owned());
            }
            let line = match rx.recv_timeout(Duration::from_millis(100)) {
                Ok(line) => line,
                Err(RecvTimeoutError::Timeout) => continue,
                Err(RecvTimeoutError::Disconnected) => break,
            };
            let cleaned = clean_terminal(&line);
            if !cleaned.is_empty() {
                if tail.len() == 8 {
                    tail.pop_front();
                }
                tail.push_back(cleaned.chars().take(220).collect::<String>());
                if let Some(mut next) = parse_progress_line(&line, &state) {
                    if next.stage == "İndiriliyor..." {
                        if let Some(bytes) = next.transfer.as_deref().and_then(transferred_bytes) {
                            next.speed_bps = meter.record(bytes, std::time::Instant::now());
                        }
                    } else {
                        meter.reset();
                        next.speed_bps = None;
                    }
                    state = next.clone();
                    on_progress(next);
                }
            }
        }
        let status = child
            .wait()
            .map_err(|error| format!("Winget sonucu alınamadı: {error}"))?;
        if cancel.load(Ordering::Relaxed) {
            return Err(CANCELLED_MESSAGE.to_owned());
        }
        if status.success() {
            Ok(())
        } else {
            let detail = tail
                .iter()
                .rev()
                .find(|line| {
                    let lower = line.to_lowercase();
                    lower.contains("error")
                        || lower.contains("failed")
                        || lower.contains("hata")
                        || lower.contains("bulunamadı")
                })
                .cloned();
            Err(detail.unwrap_or_else(|| {
                "İşlem tamamlanamadı. Paket ve bağlantı durumunu kontrol edin.".to_owned()
            }))
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn reads_search_rows() {
            let output = "Name                    Id                        Version\n\
                          -----------------------------------------------------------\n\
                          Microsoft PowerToys     Microsoft.PowerToys       0.102.3101\n\
                          Zen Browser             Zen-Team.Zen-Browser     1.17.0\n";
            let rows = parse_rows(output, false);
            assert_eq!(rows.len(), 2);
            assert_eq!(rows[0].id, "Microsoft.PowerToys");
            assert_eq!(rows[1].name, "Zen Browser");
        }

        #[test]
        fn reads_upgrades_and_msix_ids() {
            let header = format!(
                "{:<30}{:<40}{:<11}{:<12}{}",
                "Name", "Id", "Version", "Available", "Source"
            );
            let upgrade = format!(
                "{:<30}{:<40}{:<11}{:<12}{}",
                "7-Zip 26.05 (x64)", "7zip.7zip", "26.05", "26.06", "winget"
            );
            let msix = format!(
                "{:<30}{:<40}{:<11}{:<12}{}",
                "AMD Radeon Software", "MSIX\\AMD-Package_123", "1.0", "", ""
            );
            let output = format!(
                "{header}\n{}\n{upgrade}\n{msix}\n",
                "-".repeat(header.len())
            );
            let rows = parse_rows(&output, true);
            assert_eq!(rows.len(), 1);
            assert_eq!(rows[0].available.as_deref(), Some("26.06"));
        }

        #[test]
        fn winget_upgrade_summary_is_not_an_application() {
            let header = format!(
                "{:<61}{:<28}{:<16}{:<16}{}",
                "Name", "Id", "Version", "Available", "Source"
            );
            let app = format!(
                "{:<61}{:<28}{:<16}{:<16}{}",
                "App Installer", "Microsoft.AppInstaller", "1.29.379.0", "1.29.380", "winget"
            );
            let output = format!(
                "{header}\n{}\n{app}\n5 upgrades available.\n1 package(s) have version numbers that cannot be determined. Use --include-unknown to see all results.\n",
                "-".repeat(header.len())
            );
            let rows = parse_rows(&output, true);
            assert_eq!(rows.len(), 1);
            assert_eq!(rows[0].name, "App Installer");
        }

        #[test]
        fn keeps_spaces_in_windows_arp_ids_and_handles_missing_versions() {
            let header = format!(
                "{:<61}{:<82}{:<26}{:<16}{}",
                "Name", "Id", "Version", "Available", "Source"
            );
            let installed = format!(
                "{:<61}{:<82}{:<26}{:<16}{}",
                "Brave", r"ARP\Machine\X86\BraveSoftware Brave-Browser", "158.1.100.59", "", ""
            );
            let discord = format!(
                "{:<61}{:<82}{:<26}{:<16}{}",
                "Discord", r"ARP\User\X64\Discord", "1.0.9012", "", ""
            );
            let output = format!(
                "{header}\n{}\n{installed}\n{discord}\n",
                "-".repeat(header.len())
            );
            let apps = parse_rows(&output, false);
            assert_eq!(apps.len(), 2);
            assert_eq!(apps[0].id, r"ARP\Machine\X86\BraveSoftware Brave-Browser");
            assert_eq!(apps[0].version, "158.1.100.59");
            assert_eq!(apps[1].name, "Discord");
        }

        #[test]
        fn parses_shortcuts_and_store_packages_without_installing_anything() {
            let output = concat!(
                "LNK\tDiscord\tDiscord\r\n",
                "LNK\tSpotify\tSpotify\n",
                "APPX\tMicrosoft Teams\tMSTeams_8wekyb3d8bbwe\n",
                "LNK\t\tInvalid\n",
                "OTHER\tDiscord\tDiscord\n"
            );
            let entries = parse_windows_entries(output);
            assert_eq!(entries.len(), 3);
            assert_eq!(entries[0].id, "Shortcut\\discord");
            assert_eq!(entries[0].name, "Discord");
            assert_eq!(entries[1].id, "Shortcut\\spotify");
            assert_eq!(entries[2].id, "Appx\\MSTeams_8wekyb3d8bbwe");
        }

        #[test]
        fn detects_actual_download_percentage_and_transfer() {
            let state = ProgressUpdate {
                stage: "İşlem hazırlanıyor...".to_owned(),
                percent: None,
                transfer: None,
                speed_bps: None,
            };
            let next = parse_progress_line("████ 45%  12.5 MB / 27.8 MB\r", &state).unwrap();
            assert_eq!(next.stage, "İndiriliyor...");
            assert_eq!(next.percent, Some(45));
            assert_eq!(next.transfer.as_deref(), Some("12.5 MB / 27.8 MB"));
        }

        #[test]
        fn stage_change_does_not_keep_old_download_percentage() {
            let state = ProgressUpdate {
                stage: "İndiriliyor...".to_owned(),
                percent: Some(100),
                transfer: Some("8 MB / 8 MB".to_owned()),
                speed_bps: Some(5_000_000),
            };
            let next = parse_progress_line("Successfully verified installer hash", &state).unwrap();
            assert_eq!(next.stage, "Paket doğrulanıyor...");
            assert_eq!(next.percent, None);
            assert_eq!(next.transfer, None);
            assert_eq!(next.speed_bps, None);
        }

        #[test]
        fn download_speed_uses_real_byte_changes() {
            let mut meter = TransferMeter::default();
            let now = std::time::Instant::now();
            assert_eq!(transferred_bytes("12.5 MB / 27.8 MB"), Some(12_500_000));
            assert_eq!(transferred_bytes("1.5 MiB / 10 MiB"), Some(1_572_864));
            assert_eq!(meter.record(1_000_000, now), None);
            assert_eq!(
                meter.record(3_000_000, now + std::time::Duration::from_secs(1)),
                Some(2_000_000),
            );
            meter.reset();
            assert_eq!(meter.speed_bps, None);
        }
    }
}

use catalog::{AppInfo, Category};
use winget::{Action, Operation, PackageRow};

// Winget may identify a program via an ARP, MSIX or Store ID instead of the
// canonical winget package ID shown in our catalog. Compare trusted display
// names as well and preserve the detected row for version and uninstall info.
fn normalized_name(value: &str) -> String {
    value
        .chars()
        .filter(|ch| ch.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

fn installed_matches(app: &AppInfo, row: &PackageRow) -> bool {
    if app.id.eq_ignore_ascii_case(&row.id) {
        return true;
    }
    let name = row.name.trim().to_lowercase();
    let catalog_name = app.name.trim().to_lowercase();
    if normalized_name(&name) == normalized_name(&catalog_name) {
        return true;
    }
    match app.id.as_str() {
        "Brave.Brave" => matches!(name.as_str(), "brave" | "brave browser"),
        "Discord.Discord" => name == "discord",
        "Microsoft.PowerToys" => matches!(name.as_str(), "powertoys" | "powertoys (preview)"),
        "Microsoft.VisualStudioCode" => name == "visual studio code",
        "7zip.7zip" => {
            name.starts_with("7-zip ") && name[6..].starts_with(|ch: char| ch.is_ascii_digit())
        }
        "Mozilla.Firefox" => name.starts_with("mozilla firefox ("),
        _ => false,
    }
}

fn index_inventory(rows: Vec<PackageRow>, catalog: &[AppInfo]) -> HashMap<String, PackageRow> {
    let mut indexed: HashMap<String, PackageRow> = HashMap::new();
    for row in rows {
        let matched = catalog.iter().find(|app| installed_matches(app, &row));
        let key = matched
            .map(|app| app.id.to_lowercase())
            .unwrap_or_else(|| row.id.to_lowercase());
        // Prefer exact winget IDs, then winget/ARP, registry and finally
        // shortcut/Store records when the same app has multiple records.
        let score = |candidate: &PackageRow| -> u8 {
            if matched.is_some_and(|app| app.id.eq_ignore_ascii_case(&candidate.id)) {
                4
            } else if candidate.id.starts_with("Shortcut\\") || candidate.id.starts_with("Appx\\") {
                1
            } else if candidate.id.starts_with("Registry\\") {
                2
            } else {
                3
            }
        };
        let replace = indexed
            .get(&key)
            .is_none_or(|existing| score(&row) > score(existing));
        if replace {
            indexed.insert(key, row);
        }
    }
    indexed
}

#[cfg(test)]
mod inventory_tests {
    use super::*;

    #[test]
    fn brave_arp_and_discord_registry_entries_resolve_to_catalog_apps() {
        let catalog = catalog::built_in();
        let map = index_inventory(
            vec![
                PackageRow {
                    id: r"ARP\Machine\X86\BraveSoftware Brave-Browser".into(),
                    name: "Brave".into(),
                    version: "158.1.100.59".into(),
                    available: None,
                },
                PackageRow {
                    id: "Registry\\Discord".into(),
                    name: "Discord".into(),
                    version: "1.0.9012".into(),
                    available: None,
                },
            ],
            &catalog,
        );
        assert!(map.contains_key("brave.brave"));
        assert!(map.contains_key("discord.discord"));
        assert_eq!(map["brave.brave"].version, "158.1.100.59");
    }

    #[test]
    fn exact_package_id_preferred_over_registry_alias() {
        let catalog = catalog::built_in();
        let map = index_inventory(
            vec![
                PackageRow {
                    id: "Registry\\Discord".into(),
                    name: "Discord".into(),
                    version: "1".into(),
                    available: None,
                },
                PackageRow {
                    id: "Discord.Discord".into(),
                    name: "Discord".into(),
                    version: "2".into(),
                    available: None,
                },
            ],
            &catalog,
        );
        assert_eq!(map["discord.discord"].id, "Discord.Discord");
        assert_eq!(map["discord.discord"].version, "2");
    }

    #[test]
    fn similarly_named_app_does_not_appear_as_installed() {
        let catalog = catalog::built_in();
        let map = index_inventory(
            vec![PackageRow {
                id: "Registry\\BraveNightly".into(),
                name: "Brave Nightly".into(),
                version: "1".into(),
                available: None,
            }],
            &catalog,
        );
        assert!(!map.contains_key("brave.brave"));
    }

    #[test]
    fn start_menu_entries_map_to_catalog_without_special_case_paths() {
        let catalog = catalog::built_in();
        let rows = winget::parse_windows_entries(concat!(
            "LNK\tDiscord\tDiscord\n",
            "LNK\tSteam\tsteam\n",
            "LNK\tSpotify\tSpotify\n",
            "LNK\tBrave\tbrave\n"
        ));
        let mapped = index_inventory(rows, &catalog);
        for id in [
            "discord.discord",
            "valve.steam",
            "spotify.spotify",
            "brave.brave",
        ] {
            assert!(mapped.contains_key(id), "missing mapped catalog app: {id}");
        }
    }

    #[test]
    fn punctuation_differences_are_accepted_but_lookalikes_are_not() {
        let catalog = catalog::built_in();
        let data = vec![
            PackageRow {
                id: "Shortcut\\qbittorrent".into(),
                name: "qBittorrent".into(),
                version: String::new(),
                available: None,
            },
            PackageRow {
                id: "Shortcut\\bravenightly".into(),
                name: "Brave Nightly".into(),
                version: String::new(),
                available: None,
            },
        ];
        let map = index_inventory(data, &catalog);
        assert!(map.contains_key("qbittorrent.qbittorrent"));
        assert!(!map.contains_key("brave.brave"));
    }

    #[cfg(windows)]
    #[test]
    fn installed_programs_are_recognized_on_the_windows_host() {
        let rows = winget::list_installed().expect("Windows installed app scan");
        let brave_is_present = rows
            .iter()
            .any(|row| row.name.trim().eq_ignore_ascii_case("Brave"));
        let catalog = catalog::built_in();
        let installed = index_inventory(rows, &catalog);
        if brave_is_present {
            assert!(
                installed.contains_key("brave.brave"),
                "Brave found on Windows but not mapped to its catalog ID"
            );
        }
        println!(
            "Installed programs: {}, Brave detected: {}",
            installed.len(),
            installed.contains_key("brave.brave")
        );
    }

    #[cfg(windows)]
    #[test]
    fn real_shortcut_scan_detects_apps_in_nonstandard_paths() {
        let shortcuts = winget::windows_app_entries();
        let mapped = index_inventory(shortcuts.clone(), &catalog::built_in());
        let discord_shortcut = shortcuts
            .iter()
            .any(|row| row.id.starts_with("Shortcut\\") && row.name == "Discord");
        if discord_shortcut {
            assert!(
                mapped.contains_key("discord.discord"),
                "valid Discord shortcut did not match the store catalog"
            );
        }
        println!(
            "Windows shortcut/Store entries: {}, Discord shortcut: {}, mapped Discord: {}",
            shortcuts.len(),
            discord_shortcut,
            mapped.contains_key("discord.discord")
        );
        assert!(
            !shortcuts.is_empty(),
            "Windows app detection yielded no entries"
        );
    }
}

#[derive(Clone, PartialEq, Eq)]
enum View {
    Discover,
    Essentials,
    Category(Category),
    AllCategories,
    Installed,
    Updates,
    Downloads,
    Basket,
    Search,
    Detail(String),
}

#[derive(Clone)]
struct FinishedDownload {
    job: Operation,
    result: Result<(), String>,
    finished_at: Instant,
}

enum DownloadDisplay<'a> {
    Active(Option<&'a winget::ProgressUpdate>),
    Waiting(usize),
    Finished(&'a Result<(), String>, Duration),
}

// The worker only receives the one operation already marked active. Waiting
// entries live exclusively here, so deleting them cannot race with the worker.
fn remove_waiting_job(
    pending: &mut VecDeque<Operation>,
    running: Option<&Operation>,
    selected: &Operation,
) -> bool {
    if running.is_some_and(|job| job.id.eq_ignore_ascii_case(&selected.id)) {
        return false;
    }
    let before = pending.len();
    pending.retain(|job| {
        !(job.id.eq_ignore_ascii_case(&selected.id) && job.action == selected.action)
    });
    before != pending.len()
}

#[cfg(test)]
mod download_queue_tests {
    use super::*;

    fn job(id: &str) -> Operation {
        Operation {
            id: id.to_owned(),
            name: id.to_owned(),
            action: Action::Upgrade,
        }
    }

    #[test]
    fn removing_waiting_job_never_removes_current_job() {
        let running = job("App.Active");
        let waiting = job("App.Waiting");
        let mut pending = VecDeque::from([running.clone(), waiting.clone()]);
        assert!(!remove_waiting_job(&mut pending, Some(&running), &running));
        assert_eq!(pending.len(), 2);
        assert!(remove_waiting_job(&mut pending, Some(&running), &waiting));
        assert_eq!(pending.len(), 1);
        assert_eq!(pending.front().unwrap().id, running.id);
    }

    #[test]
    fn cancelled_flag_is_visible_to_worker() {
        let cancelled = Arc::new(AtomicBool::new(false));
        cancelled.store(true, Ordering::Release);
        assert!(cancelled.load(Ordering::Relaxed));
    }
}

enum Event {
    MarketRelease(Result<self_update::Release, String>),
    MarketPrepared(Result<(), String>),
    GithubReleases {
        releases: HashMap<String, github_apps::Release>,
        errors: HashMap<String, String>,
    },
    SearchResult {
        generation: u64,
        results: Result<Vec<PackageRow>, String>,
    },
    Inventory {
        installed: Result<Vec<PackageRow>, String>,
        updates: Result<Vec<PackageRow>, String>,
        orphans: Vec<orphans::OrphanedRegistration>,
    },
    WorkStarted(Operation),
    WorkProgress {
        id: String,
        update: winget::ProgressUpdate,
    },
    WorkFinished(Operation, Result<(), String>),
}

// Keep decoded/GPU screenshots only for the currently open app detail.
// Dropping the handles tells egui to release the corresponding textures.
struct LoadedScreenshotGallery {
    app_id: String,
    images: Vec<(TextureHandle, String)>,
}

fn gallery_belongs_to_view(view: &View, loaded_id: &str) -> bool {
    matches!(view, View::Detail(id) if id.eq_ignore_ascii_case(loaded_id))
}

#[cfg(test)]
mod screenshot_gallery_tests {
    use super::*;

    #[test]
    fn screenshots_are_kept_only_while_their_own_detail_is_open() {
        assert!(gallery_belongs_to_view(
            &View::Detail("Discord.Discord".to_owned()),
            "discord.discord",
        ));
        assert!(!gallery_belongs_to_view(
            &View::Detail("Valve.Steam".to_owned()),
            "discord.discord",
        ));
        assert!(!gallery_belongs_to_view(&View::Discover, "discord.discord"));
        assert!(!gallery_belongs_to_view(&View::Search, "discord.discord"));
        assert!(!gallery_belongs_to_view(
            &View::Downloads,
            "discord.discord"
        ));
    }

    #[test]
    fn screenshot_assets_are_real_pngs_for_catalog_apps() {
        let mut total = 0;
        for app in catalog::built_in() {
            let images = screenshot_assets::embedded_screenshots(&app.id);
            assert!(images.len() <= 3, "too many screenshots for {}", app.id);
            for image in images {
                assert!(
                    image.bytes.starts_with(b"\x89PNG\r\n\x1a\n"),
                    "not a PNG for {}",
                    app.id
                );
                total += 1;
            }
        }
        assert!(total >= 90, "expected catalog screenshots, found {total}");
    }
}

struct UmayMarket {
    self_release: Option<self_update::Release>,
    self_error: Option<String>,
    self_checking: bool,
    self_installing: bool,
    self_stage: String,
    self_close_to_update: bool,
    catalog: Vec<AppInfo>,
    github_releases: HashMap<String, github_apps::Release>,
    github_errors: HashMap<String, String>,
    github_loading: bool,
    icons: HashMap<String, TextureHandle>,
    screenshot_gallery: Option<LoadedScreenshotGallery>,
    enlarged_screenshot: Option<usize>,
    view: View,
    previous_view: View,
    back_stack: Vec<View>,
    forward_stack: Vec<View>,
    search: String,
    search_changed: Instant,
    search_generation: u64,
    search_dispatched: u64,
    searching: bool,
    search_results: Vec<AppInfo>,
    installed: HashMap<String, PackageRow>,
    updates: HashMap<String, PackageRow>,
    orphans: Vec<orphans::OrphanedRegistration>,
    confirm_orphan_cleanup: Option<String>,
    selected_apps: HashMap<String, AppInfo>,
    inventory_loading: bool,
    inventory_error: Option<String>,
    pending: VecDeque<Operation>,
    active: Option<(Operation, Instant)>,
    active_cancel: Option<Arc<AtomicBool>>,
    confirm_cancel_active: bool,
    active_progress: Option<winget::ProgressUpdate>,
    download_history: VecDeque<FinishedDownload>,
    notice: Option<(String, bool, Instant)>,
    events: Receiver<Event>,
    event_sender: Sender<Event>,
    operations: Sender<(Operation, Arc<AtomicBool>)>,
}

impl UmayMarket {
    fn check_market_update(&mut self) {
        if self.self_checking || self.self_installing {
            return;
        }
        self.self_checking = true;
        self.self_error = None;
        self.self_release = None;
        check_market_release(self.event_sender.clone());
    }

    fn start_market_update(&mut self, release: self_update::Release) {
        if self.self_checking || self.self_installing || !self_update::newer(&release.version) {
            return;
        }
        self.self_installing = true;
        self.self_error = None;
        self.self_stage = "Güncelleme indiriliyor ve doğrulanıyor...".into();
        let sender = self.event_sender.clone();
        std::thread::spawn(move || {
            let result = self_update::prepare(&release, |_status| {});
            let _ = sender.send(Event::MarketPrepared(result));
        });
    }

    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        restore_theme_preference();
        install_fonts(&cc.egui_ctx);
        configure_style(&cc.egui_ctx);
        let mut catalog = catalog::built_in();
        catalog.extend(github_apps::catalog_entries());
        // Embedded brand icons are decoded once and reused as GPU textures.
        // The app does not require internet access just to display its catalog.
        let icons = load_embedded_icons(&cc.egui_ctx, &catalog);

        let (event_sender, events) = mpsc::channel::<Event>();
        let (operations, operation_receiver) = mpsc::channel::<(Operation, Arc<AtomicBool>)>();
        let worker_events = event_sender.clone();
        std::thread::spawn(move || {
            while let Ok((operation, cancel)) = operation_receiver.recv() {
                let _ = worker_events.send(Event::WorkStarted(operation.clone()));
                let result = if let Some(spec) = github_apps::spec_for_id(&operation.id) {
                    github_apps::execute(spec, &operation, &cancel, |update| {
                        let _ = worker_events.send(Event::WorkProgress {
                            id: operation.id.clone(),
                            update,
                        });
                    })
                } else {
                    winget::execute(&operation, &cancel, |update| {
                    let _ = worker_events.send(Event::WorkProgress {
                        id: operation.id.clone(),
                        update,
                    });
                    })
                };
                let _ = worker_events.send(Event::WorkFinished(operation, result));
                let (installed, orphans) = winget::scan_installed();
                let _ = worker_events.send(Event::Inventory {
                    installed,
                    updates: winget::list_updates(),
                    orphans,
                });
            }
        });

        refresh_inventory(event_sender.clone());
        refresh_github(event_sender.clone(), false);
        check_market_release(event_sender.clone());
        Self {
            self_release: None,
            self_error: None,
            self_checking: true,
            self_installing: false,
            self_stage: String::new(),
            self_close_to_update: false,
            catalog,
            github_releases: HashMap::new(),
            github_errors: HashMap::new(),
            github_loading: true,
            icons,
            screenshot_gallery: None,
            enlarged_screenshot: None,
            view: View::Discover,
            previous_view: View::Discover,
            back_stack: Vec::new(),
            forward_stack: Vec::new(),
            search: String::new(),
            search_changed: Instant::now(),
            search_generation: 0,
            search_dispatched: 0,
            searching: false,
            search_results: vec![],
            installed: HashMap::new(),
            updates: HashMap::new(),
            orphans: Vec::new(),
            confirm_orphan_cleanup: None,
            selected_apps: HashMap::new(),
            inventory_loading: true,
            inventory_error: None,
            pending: VecDeque::new(),
            active: None,
            active_cancel: None,
            confirm_cancel_active: false,
            active_progress: None,
            download_history: VecDeque::new(),
            notice: None,
            events,
            event_sender,
            operations,
        }
    }

    fn navigate(&mut self, new_view: View) {
        if self.view != new_view {
            self.back_stack.push(self.view.clone());
            self.back_stack.truncate(40);
            self.forward_stack.clear();
        }
        if !matches!(new_view, View::Search | View::Detail(_)) {
            self.search.clear();
            self.search_generation += 1;
            self.search_dispatched = self.search_generation;
            self.searching = false;
            self.search_results.clear();
        }
        self.view = new_view;
    }

    fn open_detail(&mut self, id: &str) {
        if !matches!(self.view, View::Detail(_)) {
            self.previous_view = self.view.clone();
        }
        self.back_stack.push(self.view.clone());
        self.back_stack.truncate(40);
        self.forward_stack.clear();
        self.view = View::Detail(id.to_owned());
    }

    fn go_back(&mut self) {
        if let Some(previous) = self.back_stack.pop() {
            self.forward_stack.push(self.view.clone());
            self.view = previous;
        } else if matches!(self.view, View::Detail(_)) {
            self.view = self.previous_view.clone();
        }
    }

    fn go_forward(&mut self) {
        if let Some(next) = self.forward_stack.pop() {
            self.back_stack.push(self.view.clone());
            self.view = next;
        }
    }

    fn release_inactive_screenshots(&mut self) {
        if self
            .screenshot_gallery
            .as_ref()
            .is_some_and(|gallery| !gallery_belongs_to_view(&self.view, &gallery.app_id))
        {
            // Free the previous app's decoded textures immediately on exit,
            // rather than caching every application's gallery indefinitely.
            self.enlarged_screenshot = None;
            self.screenshot_gallery = None;
        }
    }

    fn all_known(&self) -> Vec<AppInfo> {
        let mut result = self.catalog.clone();
        let mut ids: HashSet<String> = result.iter().map(|app| app.id.to_lowercase()).collect();
        for (key, row) in self.installed.iter().chain(self.updates.iter()) {
            if ids.insert(key.clone()) {
                result.push(AppInfo::external(&row.id, &row.name));
            }
        }
        for app in &self.search_results {
            if ids.insert(app.id.to_lowercase()) {
                result.push(app.clone());
            }
        }
        result
    }

    fn lookup(&self, id: &str) -> Option<AppInfo> {
        self.all_known()
            .into_iter()
            .find(|app| app.id.eq_ignore_ascii_case(id))
    }

    fn merge_github_inventory(&mut self) {
        // The Inno Setup uninstall key is authoritative for GitHub apps.
        // Winget may expose the same EXE under an unrelated package identifier.
        let local = github_apps::installed_versions();
        for spec in github_apps::APPS {
            let key = github_apps::id(spec).to_lowercase();
            self.installed.remove(&key);
            self.updates.remove(&key);
            if let Some(mut row) = local.get(&key).cloned() {
                if let Some(release) = self.github_releases.get(&key) {
                    if row.version != "Dock içinde" && github_apps::newer(&release.version, &row.version) {
                        row.available = Some(release.version.clone());
                        self.updates.insert(key.clone(), row.clone());
                    }
                }
                self.installed.insert(key, row);
            }
        }
    }

    fn bundled(&self, id: &str) -> bool {
        self.installed.get(&id.to_lowercase()).is_some_and(|row| row.version == "Dock içinde")
    }

    fn search_matches(&self) -> Vec<AppInfo> {
        let query = self.search.trim().to_lowercase();
        let mut result: Vec<AppInfo> = self
            .all_known()
            .into_iter()
            .filter(|app| {
                app.name.to_lowercase().contains(&query)
                    || app.publisher.to_lowercase().contains(&query)
                    || app.id.to_lowercase().contains(&query)
                    || app.summary.to_lowercase().contains(&query)
            })
            .collect();
        let mut ids: HashSet<_> = result.iter().map(|app| app.id.to_lowercase()).collect();
        for app in &self.search_results {
            if ids.insert(app.id.to_lowercase()) {
                result.push(app.clone());
            }
        }
        result
    }

    fn poll_events(&mut self) {
        while let Ok(event) = self.events.try_recv() {
            match event {
                Event::MarketRelease(result) => {
                    self.self_checking = false;
                    match result {
                        Ok(release) => {
                            self.self_release = Some(release);
                            self.self_error = None;
                        }
                        Err(error) => {
                            self.self_release = None;
                            self.self_error = Some(error);
                        }
                    }
                }
                Event::MarketPrepared(result) => {
                    self.self_installing = false;
                    match result {
                        Ok(()) => {
                            self.self_close_to_update = true;
                            self.self_stage = "Güncelleme doğrulandı; Market yeniden açılacak.".into();
                        }
                        Err(error) => {
                            self.self_error = Some(error);
                            self.self_stage.clear();
                        }
                    }
                }
                Event::GithubReleases { releases, errors } => {
                    // Never discard previously validated releases if GitHub
                    // temporarily returns 403 or a connection fails.
                    self.github_releases.extend(releases);
                    self.github_errors = errors;
                    self.github_loading = false;
                    self.merge_github_inventory();
                }
                Event::SearchResult {
                    generation,
                    results,
                } => {
                    if generation != self.search_generation {
                        continue;
                    }
                    self.searching = false;
                    match results {
                        Ok(rows) => {
                            self.search_results = rows
                                .into_iter()
                                .map(|row| {
                                    self.catalog
                                        .iter()
                                        .find(|app| app.id.eq_ignore_ascii_case(&row.id))
                                        .cloned()
                                        .unwrap_or_else(|| AppInfo::external(&row.id, &row.name))
                                })
                                .collect();
                        }
                        Err(err) => {
                            self.search_results.clear();
                            self.notice = Some((err, true, Instant::now()));
                        }
                    }
                }
                Event::Inventory { installed, updates, orphans } => {
                    self.inventory_loading = false;
                    self.inventory_error = None;
                    self.orphans = orphans;
                    if self.confirm_orphan_cleanup.as_ref().is_some_and(|id|
                        !self.orphans.iter().any(|entry| entry.identity() == *id)) {
                        self.confirm_orphan_cleanup = None;
                    }
                    match installed {
                        Ok(rows) => {
                            self.installed = index_inventory(rows, &self.catalog);
                            self.merge_github_inventory();
                        }
                        Err(err) => self.inventory_error = Some(err),
                    }
                    match updates {
                        Ok(rows) => {
                            self.updates = index_inventory(rows, &self.catalog);
                            self.merge_github_inventory();
                        }
                        Err(err) => self.inventory_error = Some(err),
                    }
                    self.selected_apps.retain(|key, _| {
                        !self.installed.contains_key(key)
                            && !self
                                .pending
                                .iter()
                                .any(|job| job.id.eq_ignore_ascii_case(key))
                    });
                }
                Event::WorkStarted(_job) => {
                    // Active was already assigned before dispatch, ensuring
                    // consistent queue state even during immediate cancellation.
                }
                Event::WorkProgress { id, update } => {
                    if self
                        .active
                        .as_ref()
                        .is_some_and(|(job, _)| job.id.eq_ignore_ascii_case(&id))
                    {
                        self.active_progress = Some(update);
                    }
                }
                Event::WorkFinished(job, result) => {
                    self.download_history.push_front(FinishedDownload {
                        job: job.clone(),
                        result: result.clone(),
                        finished_at: Instant::now(),
                    });
                    self.download_history.truncate(30);
                    self.pending
                        .retain(|pending| !(pending.id == job.id && pending.action == job.action));
                    self.active = None;
                    self.active_cancel = None;
                    self.confirm_cancel_active = false;
                    self.active_progress = None;
                    let message = match result {
                        Ok(()) => {
                            let verb = match job.action {
                                Action::Install => "yüklendi",
                                Action::Uninstall => "kaldırıldı",
                                Action::Upgrade => "güncellendi",
                            };
                            // Yenileme bitmeden de kart durumunu anında güncelle.
                            let key = job.id.to_lowercase();
                            match job.action {
                                Action::Install => {
                                    self.installed.insert(
                                        key,
                                        PackageRow {
                                            id: job.id.clone(),
                                            name: job.name.clone(),
                                            version: String::new(),
                                            available: None,
                                        },
                                    );
                                }
                                Action::Uninstall => {
                                    self.installed.remove(&key);
                                    self.updates.remove(&key);
                                }
                                Action::Upgrade => {
                                    self.updates.remove(&key);
                                }
                            }
                            (format!("{} başarıyla {}.", job.name, verb), false)
                        }
                        Err(err) if err == winget::CANCELLED_MESSAGE => {
                            (format!("{} işlemi iptal edildi.", job.name), false)
                        }
                        Err(err) => (format!("{}: {}", job.name, err), true),
                    };
                    self.notice = Some((message.0, message.1, Instant::now()));
                    self.inventory_loading = true;
                    if github_apps::spec_for_id(&job.id).is_some() {
                        refresh_github(self.event_sender.clone(), false);
                    }
                }
            }
        }
        self.start_next_pending_operation();
    }

    fn launch_search_if_due(&mut self) {
        if self.search_dispatched == self.search_generation
            || self.search.trim().chars().count() < 2
            || self.search_changed.elapsed() < Duration::from_millis(550)
        {
            return;
        }
        self.search_dispatched = self.search_generation;
        self.searching = true;
        let query = self.search.trim().to_owned();
        let generation = self.search_generation;
        let events = self.event_sender.clone();
        std::thread::spawn(move || {
            let result = winget::search(&query);
            let _ = events.send(Event::SearchResult {
                generation,
                results: result,
            });
        });
    }

    fn queue_operation(&mut self, app: &AppInfo, action: Action) {
        if self.bundled(&app.id) {
            return;
        }
        if self
            .pending
            .iter()
            .any(|job| job.id.eq_ignore_ascii_case(&app.id))
        {
            return;
        }
        let job = Operation {
            id: app.id.clone(),
            name: app.name.clone(),
            action,
        };
        // Keep waiting jobs out of the worker channel until their turn.
        // A user can now remove any waiting item without it being installed.
        self.pending.push_back(job);
        self.selected_apps.remove(&app.id.to_lowercase());
        self.notice = None;
        self.start_next_pending_operation();
        self.navigate(View::Downloads);
    }

    fn start_next_pending_operation(&mut self) {
        if self.active.is_some() {
            return;
        }
        let Some(job) = self.pending.front().cloned() else {
            return;
        };
        let cancel = Arc::new(AtomicBool::new(false));
        if self.operations.send((job.clone(), cancel.clone())).is_ok() {
            self.active = Some((job, Instant::now()));
            self.active_cancel = Some(cancel);
            self.active_progress = Some(winget::ProgressUpdate {
                stage: "İşlem hazırlanıyor...".to_owned(),
                percent: None,
                transfer: None,
                speed_bps: None,
            });
        } else {
            self.pending.pop_front();
            self.notice = Some((
                "İşlem başlatılamadı. Uygulamayı yeniden açmayı deneyin.".to_owned(),
                true,
                Instant::now(),
            ));
        }
    }

    fn remove_waiting(&mut self, job: &Operation) {
        if remove_waiting_job(
            &mut self.pending,
            self.active.as_ref().map(|(job, _)| job),
            job,
        ) {
            self.notice = Some((
                format!("{} sıradan çıkarıldı.", job.name),
                false,
                Instant::now(),
            ));
        }
    }

    fn clear_waiting(&mut self) {
        let active_id = self.active.as_ref().map(|(job, _)| job.id.to_lowercase());
        let before = self.pending.len();
        self.pending.retain(|job| {
            active_id
                .as_ref()
                .is_some_and(|id| job.id.eq_ignore_ascii_case(id))
        });
        if before != self.pending.len() {
            self.notice = Some((
                "Bekleyen işlemler sıradan çıkarıldı.".to_owned(),
                false,
                Instant::now(),
            ));
        }
    }

    fn request_cancel_active(&mut self) {
        if let Some(cancel) = &self.active_cancel {
            cancel.store(true, Ordering::Release);
        }
        self.confirm_cancel_active = false;
    }

    fn selectable(&self, app: &AppInfo) -> bool {
        if self.bundled(&app.id) {
            return false;
        }
        if github_apps::spec_for_id(&app.id).is_some() {
            return self.github_releases.contains_key(&app.id.to_lowercase())
                && !self.installed.contains_key(&app.id.to_lowercase())
                && self.queued_action(&app.id).is_none();
        }
        if (self.inventory_loading || self.inventory_error.is_some()) && self.installed.is_empty() {
            return false;
        }
        let key = app.id.to_lowercase();
        !self.installed.contains_key(&key) && self.queued_action(&app.id).is_none()
    }

    fn queue_selected(&mut self) {
        let mut apps: Vec<_> = self.selected_apps.values().cloned().collect();
        apps.sort_by_key(|app| app.name.to_lowercase());
        for app in apps {
            if self.selectable(&app) {
                self.queue_operation(&app, Action::Install);
            }
        }
        self.selected_apps.clear();
    }

    fn queued_action(&self, id: &str) -> Option<Action> {
        self.pending
            .iter()
            .find(|job| job.id.eq_ignore_ascii_case(id))
            .map(|job| job.action)
    }

    fn action_for(&self, app: &AppInfo) -> (String, Option<Action>) {
        if self.bundled(&app.id) {
            return ("Yüklü (Dock içinde)".to_owned(), None);
        }
        if let Some(action) = self.queued_action(&app.id) {
            let loading = self
                .active
                .as_ref()
                .is_some_and(|(job, _)| job.id.eq_ignore_ascii_case(&app.id));
            let label = if loading {
                match action {
                    Action::Install => "Yükleniyor...",
                    Action::Uninstall => "Kaldırılıyor...",
                    Action::Upgrade => "Güncelleniyor...",
                }
            } else {
                "Sırada..."
            };
            return (label.to_owned(), None);
        }
        if github_apps::spec_for_id(&app.id).is_some() {
            let key = app.id.to_lowercase();
            if self.installed.contains_key(&key) {
                if self.updates.contains_key(&key) && self.github_releases.contains_key(&key) {
                    return ("Güncelle".to_owned(), Some(Action::Upgrade));
                }
                return ("Yüklü".to_owned(), None);
            }
            if self.github_loading && !self.github_releases.contains_key(&key) {
                return ("Kontrol...".to_owned(), None);
            }
            if !self.github_releases.contains_key(&key) {
                if self.github_errors.get(&key).is_some_and(|e| e.contains("yayınlanmış GitHub Release")) {
                    return ("Release bulunamadı".to_owned(), None);
                }
                return ("GitHub erişilemiyor".to_owned(), None);
            }
            return ("Yükle".to_owned(), Some(Action::Install));
        }
        if (self.inventory_loading || self.inventory_error.is_some()) && self.installed.is_empty() {
            return ("Kontrol...".to_owned(), None);
        }
        let key = app.id.to_lowercase();
        if self.updates.contains_key(&key) {
            ("Güncelle".to_owned(), Some(Action::Upgrade))
        } else if self.installed.contains_key(&key) {
            ("Yüklü".to_owned(), None)
        } else {
            ("Yükle".to_owned(), Some(Action::Install))
        }
    }

    fn show_sidebar(&mut self, ctx: &egui::Context) {
        let output = egui::SidePanel::left("sidebar")
            .exact_width(210.0)
            .resizable(false)
            .frame(
                egui::Frame::new()
                    .fill(sidebar_fill())
                    .inner_margin(Margin::symmetric(15, 17)),
            )
            .show(ctx, |ui| {
                // Reserve an independent footer region before laying out the
                // scrolling menu. Navigation can never paint over these lines.
                egui::TopBottomPanel::bottom("sidebar_footer")
                    .exact_height(75.0)
                    .show_separator_line(false)
                    .frame(
                        egui::Frame::new()
                            .fill(sidebar_fill())
                            .inner_margin(Margin {
                                top: 16,
                                bottom: 0,
                                left: 0,
                                right: 0,
                            }),
                    )
                    .show_inside(ui, |ui| {
                        ui.separator();
                        ui.add_space(9.0);
                        ui.label(RichText::new(format!("UMAY MARKET v{}", self_update::CURRENT_VERSION)).size(11.0).color(muted()));
                        ui.label(
                            RichText::new("Windows • winget destekli")
                                .size(12.0)
                                .color(muted()),
                        );
                    });

                egui::ScrollArea::vertical()
                    .id_salt("sidebar_navigation")
                    .auto_shrink([false; 2])
                    .show(ui, |ui| {
                        self.sidebar_navigation(ui);
                        ui.add_space(16.0);
                    });
            });
        let rect = output.response.rect;
        ctx.layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            egui::Id::new("sidebar_separator"),
        ))
        .line_segment(
            [
                egui::pos2(rect.right() - 0.5, rect.top()),
                egui::pos2(rect.right() - 0.5, rect.bottom()),
            ],
            Stroke::new(1.0_f32, line_color()),
        );
    }

    fn sidebar_navigation(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            let (icon_rect, _) = ui.allocate_exact_size(Vec2::splat(32.0), Sense::hover());
            paint_store_logo(ui.painter(), icon_rect);
            ui.add_space(3.0);
            ui.label(
                RichText::new("Umay Market")
                    .font(bold_font(19.0))
                    .color(text_color()),
            );
        });
        ui.add_space(25.0);
        if nav_button(
            ui,
            NavIcon::Discover,
            "Popüler Öneriler",
            self.view == View::Discover,
            0,
        ) {
            self.navigate(View::Discover);
        }
        if nav_button(
            ui,
            NavIcon::Essentials,
            "Temel Yazılımlar",
            self.view == View::Essentials,
            0,
        ) {
            self.navigate(View::Essentials);
        }
        for category in [
            Category::Umay,
            Category::Games,
            Category::Internet,
            Category::Media,
            Category::Developer,
            Category::System,
        ] {
            let title = match category {
                Category::Umay => "Umay Uygulamaları",
                Category::Developer => "Geliştirici & Ofis",
                Category::System => "Sistem & Donanım",
                _ => category.label(),
            };
            if nav_button(
                ui,
                NavIcon::Category(category),
                title,
                self.view == View::Category(category),
                0,
            ) {
                self.navigate(View::Category(category));
            }
        }
        if nav_button(
            ui,
            NavIcon::AllCategories,
            "Tüm Kategoriler",
            self.view == View::AllCategories,
            0,
        ) {
            self.navigate(View::AllCategories);
        }
        ui.add_space(13.0);
        ui.separator();
        ui.add_space(12.0);
        if nav_button(
            ui,
            NavIcon::Updates,
            "Güncellemeler",
            self.view == View::Updates,
            self.updates.len(),
        ) {
            self.navigate(View::Updates);
        }
        if nav_button(
            ui,
            NavIcon::Installed,
            "Uygulama Yönetimi",
            self.view == View::Installed,
            0,
        ) {
            self.navigate(View::Installed);
        }
        if nav_button(
            ui,
            NavIcon::Downloads,
            "İndirilenler",
            self.view == View::Downloads,
            self.pending.len(),
        ) {
            self.navigate(View::Downloads);
        }
    }

    fn show_header(&mut self, ctx: &egui::Context) {
        let header = egui::TopBottomPanel::top("deepin_header")
            .exact_height(70.0)
            .show_separator_line(false)
            .frame(
                egui::Frame::new()
                    .fill(background())
                    .inner_margin(Margin::symmetric(24, 14)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if header_icon_button(ui, HeaderIcon::Back, !self.back_stack.is_empty())
                        && !self.back_stack.is_empty()
                    {
                        self.go_back();
                    }
                    if header_icon_button(ui, HeaderIcon::Forward, !self.forward_stack.is_empty())
                        && !self.forward_stack.is_empty()
                    {
                        self.go_forward();
                    }
                    ui.add_space(14.0);
                    let search_width = ui.available_width().clamp(195.0, 345.0);
                    let response = egui::Frame::new()
                        .fill(surface())
                        .corner_radius(19.0)
                        .inner_margin(Margin::same(1))
                        .show(ui, |ui| {
                            ui.add_sized(
                                [search_width - 2.0, 35.0],
                                egui::TextEdit::singleline(&mut self.search)
                                    .hint_text("Ara...")
                                    .frame(false)
                                    .text_color(text_color())
                                    .margin(Margin {
                                        left: 35,
                                        right: 10,
                                        top: 8,
                                        bottom: 8,
                                    }),
                            )
                        })
                        .inner;
                    paint_nav_icon(
                        ui.painter(),
                        NavIcon::Search,
                        response.rect.left_center() + Vec2::new(18.0, 0.0),
                        if response.has_focus() {
                            PRIMARY
                        } else {
                            muted()
                        },
                    );
                    if response.changed() {
                        self.search_changed = Instant::now();
                        self.search_generation += 1;
                        self.search_results.clear();
                        self.searching = self.search.trim().chars().count() >= 2;
                        let next = if self.search.trim().is_empty() {
                            View::Discover
                        } else {
                            View::Search
                        };
                        if self.view != next {
                            self.back_stack.push(self.view.clone());
                            self.forward_stack.clear();
                            self.view = next;
                        }
                    }
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        if header_icon_button(ui, HeaderIcon::Basket, true) {
                            self.navigate(View::Basket);
                        }
                        if !self.selected_apps.is_empty() {
                            ui.label(
                                RichText::new(self.selected_apps.len().to_string())
                                    .color(PRIMARY)
                                    .font(bold_font(11.0)),
                            );
                        }
                        ui.add_space(7.0);
                        let theme_icon = if dark_theme() {
                            HeaderIcon::Sun
                        } else {
                            HeaderIcon::Moon
                        };
                        if header_icon_button(ui, theme_icon, true) {
                            let new_dark = !dark_theme();
                            DARK_THEME.store(new_dark, Ordering::Relaxed);
                            configure_style(ctx);
                            if let Err(error) = persist_theme_preference(new_dark) {
                                self.notice = Some((
                                    format!("Tema tercihi kaydedilemedi: {error}"),
                                    true,
                                    Instant::now(),
                                ));
                            }
                        }
                    });
                });
            });
        let line_y = header.response.rect.bottom();
        ctx.layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            egui::Id::new("header_bottom_line"),
        ))
        .line_segment(
            [
                egui::pos2(header.response.rect.left(), line_y - 0.5),
                egui::pos2(header.response.rect.right(), line_y - 0.5),
            ],
            Stroke::new(1.0_f32, line_color()),
        );
    }

    fn show_status_bar(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::bottom("status")
            .exact_height(54.0)
            .frame(
                egui::Frame::new()
                    .fill(surface())
                    .inner_margin(Margin::symmetric(20, 10)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if let Some((job, _started)) = &self.active {
                        ui.label(
                            RichText::new(format!("{} {}...", job.name, job.action.label()))
                                .color(text_color())
                                .size(12.0),
                        );
                        if self.pending.len() > 1 {
                            ui.label(
                                RichText::new(format!("• {} sırada", self.pending.len() - 1))
                                    .color(muted())
                                    .size(11.0),
                            );
                        }
                        let progress = self.active_progress.as_ref();
                        let stage =
                            progress.map_or("İşlem hazırlanıyor...", |p| p.stage.as_str());
                        let percent = progress.and_then(|p| p.percent);
                        let transfer = progress.and_then(|p| p.transfer.as_deref());
                        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                            ui.vertical(|ui| {
                                ui.set_width(205.0);
                                let details = match (percent, transfer) {
                                    (Some(value), Some(size)) => {
                                        format!("{stage} %{value}  •  {size}")
                                    }
                                    (Some(value), None) => format!("{stage} %{value}"),
                                    (None, Some(size)) => format!("{stage}  •  {size}"),
                                    (None, None) => stage.to_owned(),
                                };
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(details).size(10.0).color(muted()),
                                    )
                                    .truncate(),
                                );
                                // Do not show a second animated loading icon
                                // at the bottom of the Downloads screen.
                                if let Some(value) = percent {
                                    ui.add_sized(
                                        [205.0, 10.0],
                                        egui::ProgressBar::new(value as f32 / 100.0).fill(PRIMARY),
                                    );
                                }
                            });
                        });
                    } else if let Some((text, error, time)) = &self.notice {
                        let color = if *error {
                            if dark_theme() {
                                Color32::from_rgb(250, 150, 140)
                            } else {
                                Color32::from_rgb(178, 52, 60)
                            }
                        } else {
                            if dark_theme() {
                                Color32::from_rgb(123, 223, 172)
                            } else {
                                Color32::from_rgb(21, 124, 83)
                            }
                        };
                        ui.label(RichText::new(if *error { "⚠" } else { "✓" }).color(color));
                        ui.add(
                            egui::Label::new(RichText::new(text).size(12.0).color(color))
                                .truncate(),
                        );
                        if time.elapsed() > Duration::from_secs(10) {
                            self.notice = None;
                        }
                    } else if self.inventory_loading {
                        ui.label(
                            RichText::new("Uygulama bilgileri güncelleniyor...")
                                .size(12.0)
                                .color(muted()),
                        );
                    } else {
                        ui.label(RichText::new("✓").color(if dark_theme() {
                            Color32::from_rgb(123, 223, 172)
                        } else {
                            Color32::from_rgb(21, 124, 83)
                        }));
                        ui.label(RichText::new("Mağaza hazır").color(muted()).size(12.0));
                        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                            ui.label(
                                RichText::new(format!("{} uygulama keşfet", self.catalog.len()))
                                    .size(11.0)
                                    .color(muted()),
                            );
                        });
                    }
                });
            });
    }

    fn show_bulk_bar(&mut self, ctx: &egui::Context) {
        if self.selected_apps.is_empty() {
            return;
        }
        let count = self.selected_apps.len();
        egui::TopBottomPanel::bottom("bulk_install_bar")
            .exact_height(74.0)
            .show_separator_line(false)
            .frame(
                egui::Frame::new()
                    .fill(background())
                    .inner_margin(Margin::symmetric(20, 9)),
            )
            .show(ctx, |ui| {
                egui::Frame::new()
                    .fill(if dark_theme() {
                        Color32::from_rgb(39, 47, 61)
                    } else {
                        Color32::from_rgb(236, 246, 255)
                    })
                    .stroke(Stroke::new(
                        1.0_f32,
                        Color32::from_rgba_unmultiplied(0, 129, 255, 65),
                    ))
                    .corner_radius(14.0)
                    .inner_margin(Margin::symmetric(14, 9))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(format!("{count} uygulama seçildi"))
                                    .font(bold_font(13.0))
                                    .color(text_color()),
                            );
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new("Seçimi Temizle").color(PRIMARY).size(11.0),
                                    )
                                    .frame(false),
                                )
                                .clicked()
                            {
                                self.selected_apps.clear();
                            }
                            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                if ui
                                    .add(
                                        egui::Button::new(
                                            RichText::new(format!("Seçilenleri Kur ({count})"))
                                                .color(Color32::WHITE)
                                                .font(bold_font(12.0)),
                                        )
                                        .fill(Color32::from_rgb(59, 109, 237))
                                        .corner_radius(10.0)
                                        .min_size(Vec2::new(169.0, 36.0)),
                                    )
                                    .clicked()
                                {
                                    self.queue_selected();
                                }
                            });
                        });
                    });
            });
    }

    fn show_discover(&mut self, ui: &mut egui::Ui) {
        self.heading(
            ui,
            "Popüler Öneriler",
            "Senin için özenle seçilmiş yazılımlar",
        );
        let available = ui.available_width();
        let gap = 14.0;
        let width = (available - gap) / 2.0;
        let (row, _) = ui.allocate_exact_size(Vec2::new(available, 150.0), Sense::hover());
        self.promo_banner(
            ui,
            egui::Rect::from_min_size(row.min, Vec2::new(width, 150.0)),
            "Microsoft.PowerToys",
            "Windows'un gücünü keşfet",
            Color32::from_rgb(33, 65, 143),
            Color32::from_rgb(85, 94, 203),
        );
        self.promo_banner(
            ui,
            egui::Rect::from_min_size(
                row.min + Vec2::new(width + gap, 0.0),
                Vec2::new(width, 150.0),
            ),
            "KDE.Krita",
            "Hayal gücünü serbest bırak",
            Color32::from_rgb(11, 152, 160),
            Color32::from_rgb(44, 190, 140),
        );
        ui.add_space(27.0);
        self.section_heading(ui, "İndirme Sıralaması", "En çok tercih edilen uygulamalar");
        let ranking = [
            "Microsoft.VisualStudioCode",
            "Google.Chrome",
            "Discord.Discord",
            "Mozilla.Firefox",
            "Valve.Steam",
            "Spotify.Spotify",
            "Brave.Brave",
            "OBSProject.OBSStudio",
            "VideoLAN.VLC",
            "7zip.7zip",
        ];
        let popular: Vec<_> = ranking.iter().filter_map(|id| self.lookup(id)).collect();
        self.card_grid(ui, &popular);

        ui.add_space(29.0);
        self.section_heading(ui, "Önerilenler", "İşlerine yarayacak yeni araçlar");
        let recommended = [
            ("BlenderFoundation.Blender", Color32::from_rgb(244, 135, 83)),
            ("KDE.Krita", Color32::from_rgb(137, 108, 224)),
            ("Microsoft.WindowsTerminal", Color32::from_rgb(55, 134, 223)),
        ];
        let gap = 12.0;
        let width = (ui.available_width() - gap * 2.0) / 3.0;
        let (strip, _) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 112.0), Sense::hover());
        for (index, (id, tone)) in recommended.iter().enumerate() {
            if let Some(app) = self.lookup(id) {
                let rect = egui::Rect::from_min_size(
                    strip.min + Vec2::new(index as f32 * (width + gap), 0.0),
                    Vec2::new(width, 112.0),
                );
                let response = ui
                    .interact(rect, ui.id().with(("recommend", id)), Sense::click())
                    .on_hover_cursor(egui::CursorIcon::PointingHand);
                let painter = ui.painter_at(rect);
                painter.rect_filled(
                    rect,
                    12.0,
                    tone.gamma_multiply(if dark_theme() { 0.50 } else { 0.20 }),
                );
                painter.rect_stroke(
                    rect,
                    12.0,
                    Stroke::new(1.0_f32, tone.gamma_multiply(0.35)),
                    egui::StrokeKind::Inside,
                );
                paint_app_icon(
                    &painter,
                    &app,
                    egui::Rect::from_min_size(rect.min + Vec2::new(14.0, 15.0), Vec2::splat(40.0)),
                    &self.icons,
                );
                painter.galley(
                    rect.min + Vec2::new(14.0, 63.0),
                    bounded_text(
                        &painter,
                        &app.name,
                        bold_font(13.0),
                        text_color(),
                        width - 24.0,
                        1,
                    ),
                    text_color(),
                );
                painter.galley(
                    rect.min + Vec2::new(14.0, 84.0),
                    bounded_text(
                        &painter,
                        &app.summary,
                        FontId::proportional(10.0),
                        muted(),
                        width - 24.0,
                        1,
                    ),
                    muted(),
                );
                if response.clicked() {
                    self.open_detail(&app.id);
                }
            }
        }
    }

    fn promo_banner(
        &mut self,
        ui: &mut egui::Ui,
        rect: egui::Rect,
        id: &str,
        subtitle: &str,
        from: Color32,
        to: Color32,
    ) {
        let Some(app) = self.lookup(id) else {
            return;
        };
        let response = ui
            .interact(rect, ui.id().with(("promo_banner", id)), Sense::click())
            .on_hover_cursor(egui::CursorIcon::PointingHand);
        let painter = ui.painter_at(rect);
        paint_hero_gradient(&painter, rect, from, to);
        let focus = rect.right_center() + Vec2::new(-48.0, -9.0);
        for radius in [42.0, 67.0, 93.0] {
            painter.circle_stroke(
                focus,
                radius,
                Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 28)),
            );
        }
        paint_app_icon(
            &painter,
            &app,
            egui::Rect::from_center_size(focus, Vec2::splat(65.0)),
            &self.icons,
        );
        painter.text(
            rect.min + Vec2::new(19.0, 27.0),
            Align2::LEFT_CENTER,
            "ÖNE ÇIKAN UYGULAMA",
            FontId::proportional(11.5),
            Color32::from_rgb(220, 248, 252),
        );
        let text_width = (rect.width() - 148.0).max(90.0);
        painter.galley(
            rect.min + Vec2::new(19.0, 48.0),
            bounded_text(
                &painter,
                &app.name,
                bold_font(20.0),
                Color32::WHITE,
                text_width,
                2,
            ),
            Color32::WHITE,
        );
        painter.galley(
            rect.min + Vec2::new(19.0, 105.0),
            bounded_text(
                &painter,
                subtitle,
                FontId::proportional(14.0),
                Color32::WHITE,
                text_width,
                2,
            ),
            Color32::WHITE,
        );
        if response.clicked() {
            self.open_detail(&app.id);
        }
    }

    fn heading(&self, ui: &mut egui::Ui, title: &str, subtitle: &str) {
        ui.label(RichText::new(title).size(29.0).strong().color(text_color()));
        ui.add_space(4.0);
        ui.label(RichText::new(subtitle).size(14.0).color(muted()));
        ui.add_space(24.0);
    }

    fn section_heading(&self, ui: &mut egui::Ui, title: &str, subtitle: &str) {
        ui.horizontal(|ui| {
            ui.label(RichText::new(title).size(19.0).strong().color(text_color()));
            ui.add_space(8.0);
            ui.label(RichText::new(subtitle).size(13.0).color(muted()));
        });
        ui.add_space(13.0);
    }

    fn show_category(&mut self, ui: &mut egui::Ui, category: Category) {
        self.heading(
            ui,
            category.label(),
            if category == Category::Umay {
                "GitHub'da yayınlanan Umay programları • doğrudan kurulum ve sürüm güncellemesi"
            } else {
                "İhtiyacınız olan uygulamaları keşfedin"
            },
        );
        if category == Category::Umay {
            ui.horizontal(|ui| {
                if ui.add_enabled(
                    !self.github_loading,
                    egui::Button::new("↻  GitHub Sürümlerini Yenile").fill(card()),
                ).clicked() {
                    self.github_loading = true;
                    refresh_github(self.event_sender.clone(), true);
                }
                if self.github_loading {
                    ui.spinner();
                    ui.label("GitHub sürümleri denetleniyor...");
                }
            });
            if let Some(summary) = github_apps::error_summary(&self.github_errors) {
                ui.add_space(10.0);
                ui.label(RichText::new(summary).color(Color32::from_rgb(245, 153, 137)));
            }
            ui.add_space(18.0);
        }
        let apps: Vec<_> = self
            .catalog
            .iter()
            .filter(|app| app.category == category)
            .cloned()
            .collect();
        self.card_grid(ui, &apps);
    }

    fn show_essentials(&mut self, ui: &mut egui::Ui) {
        self.heading(
            ui,
            "Temel Yazılımlar",
            "Yeni kurulan Windows bilgisayarlar için",
        );
        let ids = [
            "Google.Chrome",
            "Mozilla.Firefox",
            "Brave.Brave",
            "7zip.7zip",
            "VideoLAN.VLC",
            "Discord.Discord",
            "Spotify.Spotify",
            "Microsoft.PowerToys",
            "Microsoft.VisualStudioCode",
            "Notepad++.Notepad++",
            "voidtools.Everything",
            "Microsoft.WindowsTerminal",
        ];
        let apps: Vec<_> = ids.iter().filter_map(|id| self.lookup(id)).collect();
        self.card_grid(ui, &apps);
    }

    fn show_all_categories(&mut self, ui: &mut egui::Ui) {
        self.heading(
            ui,
            "Tüm Kategoriler",
            "Tüm uygulamaları kategorilerine göre keşfet",
        );
        ui.horizontal_wrapped(|ui| {
            for category in Category::ALL {
                if category_chip(ui, category) {
                    self.navigate(View::Category(category));
                }
            }
        });
        ui.add_space(23.0);
        let apps = self.catalog.clone();
        self.card_grid(ui, &apps);
    }

    fn show_basket(&mut self, ui: &mut egui::Ui) {
        self.heading(
            ui,
            "Toplu Kurulum Sepeti",
            "Kurmak istediğin uygulamaları bir araya getir",
        );
        if self.selected_apps.is_empty() {
            empty_state(
                ui,
                "Sepetin boş",
                "Uygulama listesindeki seçim kutularından birden fazla program seçebilirsin.",
            );
            if ui.button("Temel Yazılımlara Git").clicked() {
                self.navigate(View::Essentials);
            }
            return;
        }
        let count = self.selected_apps.len();
        ui.horizontal(|ui| {
            ui.label(RichText::new(format!("{count} uygulama seçildi")).color(muted()));
            if ui
                .add(egui::Button::new("Seçimi Temizle").frame(false))
                .clicked()
            {
                self.selected_apps.clear();
            }
            if ui
                .add(
                    egui::Button::new(
                        RichText::new(format!("Seçilenleri Kur ({count})")).color(Color32::WHITE),
                    )
                    .fill(PRIMARY)
                    .corner_radius(8.0),
                )
                .clicked()
            {
                self.queue_selected();
            }
        });
        ui.add_space(18.0);
        let apps: Vec<_> = self.selected_apps.values().cloned().collect();
        self.card_grid(ui, &apps);
    }

    fn show_search(&mut self, ui: &mut egui::Ui) {
        self.heading(
            ui,
            &format!("“{}” için sonuçlar", self.search.trim()),
            "Hazır katalog ve canlı Windows paket araması",
        );
        let apps = self.search_matches();
        if self.searching {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(RichText::new("Winget kataloğunda aranıyor...").color(muted()));
            });
            ui.add_space(14.0);
        }
        if apps.is_empty() && !self.searching {
            empty_state(ui, "Sonuç bulunamadı", "Başka bir uygulama adı deneyin.");
        } else {
            self.card_grid(ui, &apps);
        }
    }

    fn show_installed(&mut self, ui: &mut egui::Ui) {
        self.heading(
            ui,
            "Yüklü Uygulamalar",
            "Bilgisayarınızdaki uygulamaları yönetin",
        );
        if ui
            .add_enabled(
                !self.inventory_loading,
                egui::Button::new("↻  Listeyi Yenile")
                    .corner_radius(8.0)
                    .fill(card()),
            )
            .clicked()
        {
            self.inventory_loading = true;
            self.inventory_error = None;
            refresh_inventory(self.event_sender.clone());
        }
        ui.add_space(12.0);
        if self.inventory_loading {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(RichText::new("Yüklü uygulamalar taranıyor...").color(muted()));
            });
            ui.add_space(15.0);
        }
        if let Some(error) = &self.inventory_error {
            ui.label(RichText::new(error).color(Color32::from_rgb(245, 153, 137)));
            ui.add_space(15.0);
        }
        let installed: HashSet<_> = self.installed.keys().cloned().collect();
        let mut apps: Vec<_> = self
            .all_known()
            .into_iter()
            .filter(|app| installed.contains(&app.id.to_lowercase()))
            .collect();
        apps.sort_by_key(|app| app.name.to_lowercase());
        // More than one Windows source may refer to the same application.
        // Keep only one visible card per exact normalized display name.
        apps.dedup_by(|left, right| normalized_name(&left.name) == normalized_name(&right.name));
        if !self.inventory_loading {
            ui.label(
                RichText::new(format!(
                    "{} uygulama bulundu • Winget, Windows ve Başlat menüsü tarandı",
                    apps.len()
                ))
                .size(11.0)
                .color(muted()),
            );
            ui.add_space(13.0);
        }
        if apps.is_empty() && !self.inventory_loading {
            empty_state(
                ui,
                "Henüz uygulama bulunamadı",
                "Winget, Windows ve Başlat menüsü taramasında uygulama bulunamadı.",
            );
        }
        if !self.orphans.is_empty() {
            ui.add_space(13.0);
            ui.label(
                RichText::new(format!(
                    "Kalıntı kaldırma kayıtları ({})", self.orphans.len()
                ))
                .size(17.0)
                .strong()
                .color(text_color()),
            );
            ui.label(RichText::new(
                "Program klasörü silinmiş ancak Windows kaldırma kaydı kalmış. +                 Bu kayıtlar yüklü uygulama sayılmaz. Yalnızca istediğiniz kaydı +                 temizleyebilirsiniz; kişisel dosyalar silinmez."
            ).size(12.0).color(muted()));
            ui.add_space(9.0);
            for entry in self.orphans.clone() {
                let identity = entry.identity();
                let is_confirming = self.confirm_orphan_cleanup.as_deref() == Some(&identity);
                egui::Frame::new()
                    .fill(card())
                    .corner_radius(9.0)
                    .inner_margin(Margin::symmetric(12, 10))
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new(&entry.name).strong().color(text_color()));
                            if !entry.version.is_empty() {
                                ui.label(RichText::new(format!("v{}", entry.version)).color(muted()));
                            }
                            if !is_confirming {
                                if ui.button("Kalıntı kaydını temizle").clicked() {
                                    self.confirm_orphan_cleanup = Some(identity.clone());
                                }
                            } else {
                                ui.label(RichText::new("Yalnızca Windows kaldırma kaydı silinsin mi?")
                                    .color(Color32::from_rgb(241, 170, 112)));
                                if ui.button("Evet, kaydı temizle").clicked() {
                                    self.confirm_orphan_cleanup = None;
                                    match orphans::clear_confirmed(&entry) {
                                        Ok(()) => {
                                            self.orphans.retain(|item| item.identity() != identity);
                                            self.notice = Some((
                                                format!("{} için bozuk kaldırma kaydı temizlendi.", entry.name),
                                                false, Instant::now(),
                                            ));
                                            self.inventory_loading = true;
                                            refresh_inventory(self.event_sender.clone());
                                        }
                                        Err(error) => {
                                            self.notice = Some((error, true, Instant::now()));
                                        }
                                    }
                                }
                                if ui.button("Vazgeç").clicked() {
                                    self.confirm_orphan_cleanup = None;
                                }
                            }
                        });
                    });
                ui.add_space(6.0);
            }
            ui.add_space(14.0);
        }
        self.card_grid(ui, &apps);
    }

    fn show_updates(&mut self, ui: &mut egui::Ui) {
        self.heading(
            ui,
            "Güncellemeler",
            "Uygulamalarınızı en yeni sürüme taşıyın",
        );
        egui::Frame::new()
            .fill(surface())
            .corner_radius(12.0)
            .inner_margin(Margin::same(18))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(RichText::new("Umay Market güncellemesi").strong().size(17.0));
                        ui.label(RichText::new(format!("Kurulu sürüm: v{}", self_update::CURRENT_VERSION)).color(muted()));
                    });
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        if ui.add_enabled(
                            !self.self_checking && !self.self_installing && !self.github_loading && !self.inventory_loading,
                            egui::Button::new("↻  Güncellemeleri Denetle"),
                        ).clicked() {
                            self.check_market_update();
                            self.github_loading = true;
                            self.inventory_loading = true;
                            refresh_github(self.event_sender.clone(), true);
                            refresh_inventory(self.event_sender.clone());
                        }
                    });
                });
                ui.add_space(10.0);
                if self.self_checking {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label("Market GitHub sürümü kontrol ediliyor...");
                    });
                } else if self.self_installing {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(&self.self_stage);
                    });
                } else if let Some(release) = self.self_release.clone() {
                    if self_update::newer(&release.version) {
                        ui.label(RichText::new(format!("Yeni Market sürümü: {} • {:.1} MB", release.version, release.size as f64 / 1_000_000.0)).color(PRIMARY));
                        ui.add_space(6.0);
                        if ui.add(
                            egui::Button::new(RichText::new("Market'i Güncelle").color(Color32::WHITE))
                                .fill(PRIMARY).corner_radius(8.0),
                        ).clicked() {
                            self.start_market_update(release);
                        }
                    } else {
                        ui.label("Umay Market güncel.");
                    }
                }
                if let Some(error) = &self.self_error {
                    ui.label(RichText::new(error).color(Color32::from_rgb(245, 153, 137)));
                }
            });
        ui.add_space(22.0);
        if self.inventory_loading {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(RichText::new("Güncellemeler denetleniyor...").color(muted()));
            });
            ui.add_space(14.0);
        }
        if self.github_loading {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(RichText::new("GitHub sürümleri kontrol ediliyor...").color(muted()));
            });
        }
        if let Some(summary) = github_apps::error_summary(&self.github_errors) {
            ui.label(RichText::new(summary).color(Color32::from_rgb(245, 153, 137)));
        }
        if let Some(error) = &self.inventory_error {
            ui.label(RichText::new(error).color(Color32::from_rgb(245, 153, 137)));
        }
        let update_ids: HashSet<_> = self.updates.keys().cloned().collect();
        let apps: Vec<_> = self
            .all_known()
            .into_iter()
            .filter(|app| update_ids.contains(&app.id.to_lowercase()))
            .collect();
        if !apps.is_empty() {
            if ui
                .add(
                    egui::Button::new(RichText::new("↻  Tümünü Güncelle").color(Color32::WHITE))
                        .fill(PRIMARY)
                        .corner_radius(10.0)
                        .min_size(Vec2::new(170.0, 40.0)),
                )
                .clicked()
            {
                for app in &apps {
                    self.queue_operation(app, Action::Upgrade);
                }
            }
            ui.add_space(19.0);
            self.card_grid(ui, &apps);
        } else if !self.inventory_loading && !self.github_loading
            && self.github_errors.is_empty() && self.inventory_error.is_none() {
            empty_state(
                ui,
                "Her şey güncel!",
                "Şu anda bekleyen uygulama güncellemesi yok.",
            );
        }
    }

    fn show_downloads(&mut self, ui: &mut egui::Ui) {
        self.heading(
            ui,
            "İndirilenler",
            "Uygulama kurulumları, indirme hızı ve işlem kuyruğu",
        );

        let active = self.active.as_ref().map(|(job, _)| job.clone());
        let waiting: Vec<Operation> = self
            .pending
            .iter()
            .filter(|job| {
                !active
                    .as_ref()
                    .is_some_and(|running| running.id.eq_ignore_ascii_case(&job.id))
            })
            .cloned()
            .collect();
        let finished = self.download_history.len();
        ui.horizontal_wrapped(|ui| {
            for (label, count, color) in [
                ("Aktif", usize::from(active.is_some()), PRIMARY),
                ("Sırada", waiting.len(), Color32::from_rgb(221, 159, 95)),
                ("Geçmiş", finished, Color32::from_rgb(96, 202, 155)),
            ] {
                egui::Frame::new()
                    .fill(surface())
                    .stroke(Stroke::new(
                        1.0_f32,
                        Color32::from_rgba_unmultiplied(255, 255, 255, 17),
                    ))
                    .corner_radius(12.0)
                    .inner_margin(Margin::symmetric(15, 11))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(count.to_string())
                                    .font(bold_font(19.0))
                                    .color(color),
                            );
                            ui.label(RichText::new(label).size(12.0).color(muted()));
                        });
                    });
            }
        });
        ui.add_space(23.0);

        if let Some(job) = active.as_ref() {
            self.section_heading(ui, "Şu anda çalışıyor", "Canlı işlem bilgileri");
            self.download_entry(
                ui,
                job,
                DownloadDisplay::Active(self.active_progress.as_ref()),
            );
            let cancelling = self
                .active_cancel
                .as_ref()
                .is_some_and(|flag| flag.load(Ordering::Acquire));
            ui.horizontal(|ui| {
                if cancelling {
                    ui.label(
                        RichText::new("İptal isteği gönderildi, işlem durduruluyor...")
                            .size(12.0)
                            .color(muted()),
                    );
                } else if ui
                    .add(
                        egui::Button::new(
                            RichText::new("İşlemi İptal Et")
                                .size(12.0)
                                .color(Color32::from_rgb(225, 100, 103)),
                        )
                        .corner_radius(7.0),
                    )
                    .clicked()
                {
                    self.confirm_cancel_active = true;
                }
            });
            ui.add_space(25.0);
        }

        if !waiting.is_empty() {
            ui.horizontal(|ui| {
                self.section_heading(
                    ui,
                    "Sıradaki işlemler",
                    "Aktif işlem bitince sırayla başlatılır",
                );
                ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                    if ui.button("Bekleyenleri Temizle").clicked() {
                        self.clear_waiting();
                    }
                });
            });
            for (index, job) in waiting.iter().enumerate() {
                self.download_entry(ui, job, DownloadDisplay::Waiting(index + 1));
                if ui
                    .add(
                        egui::Button::new(
                            RichText::new("Sıradan Çıkar")
                                .size(12.0)
                                .color(Color32::from_rgb(225, 100, 103)),
                        )
                        .corner_radius(7.0),
                    )
                    .clicked()
                {
                    self.remove_waiting(job);
                }
                ui.add_space(10.0);
            }
            ui.add_space(17.0);
        }
        if self.confirm_cancel_active {
            let mut open = true;
            egui::Window::new("İşlemi iptal et")
                .collapsible(false)
                .resizable(false)
                .open(&mut open)
                .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
                .show(ui.ctx(), |ui| {
                    ui.label(
                        "Çalışan winget işlemi durdurulacak. Kurulum başlamışsa bazı değişiklikler geri alınamayabilir.",
                    );
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        if ui.button("Vazgeç").clicked() {
                            self.confirm_cancel_active = false;
                        }
                        if ui
                            .add(egui::Button::new("Evet, İptal Et").fill(Color32::from_rgb(177, 62, 68)))
                            .clicked()
                        {
                            self.request_cancel_active();
                        }
                    });
                });
            if !open {
                self.confirm_cancel_active = false;
            }
        }

        if !self.download_history.is_empty() {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("İşlem geçmişi")
                        .font(bold_font(19.0))
                        .color(text_color()),
                );
                ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new("Geçmişi Temizle").size(11.0).color(muted()),
                            )
                            .frame(false),
                        )
                        .clicked()
                    {
                        self.download_history.clear();
                    }
                });
            });
            ui.add_space(11.0);
            let recent: Vec<FinishedDownload> = self.download_history.iter().cloned().collect();
            for item in &recent {
                self.download_entry(
                    ui,
                    &item.job,
                    DownloadDisplay::Finished(&item.result, item.finished_at.elapsed()),
                );
                ui.add_space(10.0);
            }
        } else if active.is_none() && waiting.is_empty() {
            empty_state(
                ui,
                "Henüz bir indirme yok",
                "Mağazadan bir uygulama yüklediğinde işlemi ve indirme ayrıntılarını burada göreceksin.",
            );
        }
    }

    fn download_entry(&self, ui: &mut egui::Ui, job: &Operation, display: DownloadDisplay<'_>) {
        let app = self
            .lookup(&job.id)
            .unwrap_or_else(|| AppInfo::external(&job.id, &job.name));
        let (status, accent, details) = match &display {
            DownloadDisplay::Active(_) => (
                "ÇALIŞIYOR".to_owned(),
                PRIMARY,
                job.action.label().to_owned(),
            ),
            DownloadDisplay::Waiting(number) => (
                format!("SIRADA #{number}"),
                Color32::from_rgb(221, 159, 95),
                "Sıradaki işlem bekleniyor".to_owned(),
            ),
            DownloadDisplay::Finished(Ok(()), _) => (
                "TAMAMLANDI".to_owned(),
                Color32::from_rgb(96, 202, 155),
                match job.action {
                    Action::Install => "Başarıyla yüklendi",
                    Action::Upgrade => "Başarıyla güncellendi",
                    Action::Uninstall => "Başarıyla kaldırıldı",
                }
                .to_owned(),
            ),
            DownloadDisplay::Finished(Err(message), _) if message == winget::CANCELLED_MESSAGE => (
                "İPTAL EDİLDİ".to_owned(),
                Color32::from_rgb(221, 159, 95),
                "Kullanıcı tarafından iptal edildi".to_owned(),
            ),
            DownloadDisplay::Finished(Err(message), _) => (
                "BAŞARISIZ".to_owned(),
                Color32::from_rgb(244, 133, 126),
                message.clone(),
            ),
        };

        egui::Frame::new()
            .fill(card())
            .stroke(Stroke::new(
                1.0_f32,
                accent.gamma_multiply(if matches!(&display, DownloadDisplay::Active(_)) {
                    0.58
                } else {
                    0.24
                }),
            ))
            .corner_radius(14.0)
            .inner_margin(Margin::symmetric(16, 15))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.horizontal(|ui| {
                    app_badge(ui, &app, 47.0, &self.icons);
                    ui.add_space(3.0);
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new(&job.name)
                                .font(bold_font(15.0))
                                .color(text_color()),
                        );
                        ui.label(
                            RichText::new(match job.action {
                                Action::Install => "Uygulama kurulumu",
                                Action::Upgrade => "Uygulama güncellemesi",
                                Action::Uninstall => "Uygulama kaldırma",
                            })
                            .size(11.0)
                            .color(muted()),
                        );
                    });
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        egui::Frame::new()
                            .fill(accent.gamma_multiply(0.19))
                            .corner_radius(9.0)
                            .inner_margin(Margin::symmetric(9, 6))
                            .show(ui, |ui| {
                                ui.label(RichText::new(status).font(bold_font(10.0)).color(accent));
                            });
                    });
                });

                match display {
                    DownloadDisplay::Active(progress) => {
                        ui.add_space(14.0);
                        let percent = progress.and_then(|p| p.percent);
                        let bar = match percent {
                            Some(value) => egui::ProgressBar::new(value as f32 / 100.0)
                                .fill(PRIMARY)
                                .text(format!("%{value}")),
                            None => egui::ProgressBar::new(0.0).animate(true).fill(PRIMARY),
                        };
                        ui.add(bar.desired_width(ui.available_width()));
                        ui.add_space(8.0);
                        ui.horizontal_wrapped(|ui| {
                            let stage =
                                progress.map_or("İşlem hazırlanıyor...", |p| p.stage.as_str());
                            ui.label(RichText::new(stage).size(12.0).color(text_color()));
                            if let Some(amount) = progress.and_then(|p| p.transfer.as_deref()) {
                                ui.label(RichText::new(amount).size(12.0).color(muted()));
                            }
                            if job.action != Action::Uninstall {
                                let speed = progress
                                    .and_then(|p| p.speed_bps)
                                    .map(format_download_speed)
                                    .unwrap_or_else(|| "Hız: bekleniyor".to_owned());
                                ui.label(RichText::new(speed).size(12.0).color(muted()));
                            }
                        });
                        if percent.is_none() {
                            ui.label(
                                RichText::new("Winget kesin ilerleme yüzdesini henüz bildirmedi.")
                                    .size(10.0)
                                    .color(muted()),
                            );
                        }
                    }
                    DownloadDisplay::Waiting(_) => {
                        ui.add_space(9.0);
                        ui.label(RichText::new(details).size(12.0).color(muted()));
                    }
                    DownloadDisplay::Finished(_, age) => {
                        ui.add_space(9.0);
                        let when = if age.as_secs() < 60 {
                            "Az önce".to_owned()
                        } else {
                            format!("{} dk önce", age.as_secs() / 60)
                        };
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new(details).size(12.0).color(muted()));
                            ui.label(RichText::new(when).size(11.0).color(muted()));
                        });
                    }
                }
            });
    }

    fn show_detail(&mut self, ui: &mut egui::Ui, id: &str) {
        if ui
            .add(egui::Button::new(RichText::new("‹  Geri Dön").color(PRIMARY)).frame(false))
            .clicked()
        {
            self.go_back();
            return;
        }
        ui.add_space(17.0);
        let Some(app) = self.lookup(id) else {
            empty_state(
                ui,
                "Uygulama bulunamadı",
                "Kataloğa dönerek başka bir uygulama seçin.",
            );
            return;
        };
        egui::Frame::new()
            .fill(surface())
            .stroke(Stroke::new(1.0_f32, line_color()))
            .corner_radius(14.0)
            .inner_margin(Margin::same(25))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    app_badge(ui, &app, 92.0, &self.icons);
                    ui.add_space(19.0);
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new(&app.name)
                                .size(28.0)
                                .color(text_color())
                                .strong(),
                        );
                        ui.add_space(6.0);
                        ui.label(RichText::new(&app.publisher).size(13.0).color(muted()));
                        ui.add_space(5.0);
                        ui.label(
                            RichText::new(app.category.label())
                                .size(12.0)
                                .color(app.category.accent()),
                        );
                    });
                });
                ui.add_space(23.0);
                ui.horizontal(|ui| {
                    let (label, action) = self.action_for(&app);
                    if let Some(action) = action {
                        if ui
                            .add_sized(
                                [152.0, 41.0],
                                egui::Button::new(
                                    RichText::new(label).strong().color(Color32::WHITE),
                                )
                                .fill(PRIMARY)
                                .corner_radius(8.0),
                            )
                            .clicked()
                        {
                            self.queue_operation(&app, action);
                        }
                    } else {
                        ui.add_enabled(
                            false,
                            egui::Button::new(label).min_size(Vec2::new(150.0, 41.0)),
                        );
                    }
                    if self.installed.contains_key(&app.id.to_lowercase())
                        && !self.bundled(&app.id)
                        && self.queued_action(&app.id).is_none()
                        && ui
                            .add_sized(
                                [133.0, 41.0],
                                egui::Button::new(
                                    RichText::new("Kaldır").color(Color32::from_rgb(212, 72, 75)),
                                )
                                .fill(hover())
                                .corner_radius(8.0),
                            )
                            .clicked()
                    {
                        self.queue_operation(&app, Action::Uninstall);
                    }
                });
            });
        ui.add_space(24.0);
        ui.label(
            RichText::new("Öne çıkan özellikler")
                .size(19.0)
                .strong()
                .color(text_color()),
        );
        ui.add_space(12.0);
        let width = ui.available_width();
        let gap = 12.0;
        let item_width = (width - gap * 2.0) / 3.0;
        let (feature_row, _) = ui.allocate_exact_size(Vec2::new(width, 118.0), Sense::hover());
        for (index, (caption, sub, tint)) in [
            (
                "Kolay Kurulum",
                "Windows winget desteği",
                Color32::from_rgb(57, 142, 235),
            ),
            (
                "Sürüm Takibi",
                "Güncellemeleri yönet",
                Color32::from_rgb(61, 176, 155),
            ),
            (
                "Uygulama Bilgisi",
                "Detaylar ve yayıncı",
                Color32::from_rgb(139, 103, 216),
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let rect = egui::Rect::from_min_size(
                feature_row.min + Vec2::new(index as f32 * (item_width + gap), 0.0),
                Vec2::new(item_width, 118.0),
            );
            let painter = ui.painter_at(rect);
            painter.rect_filled(rect, 12.0, surface());
            painter.rect_stroke(
                rect,
                12.0,
                Stroke::new(1.0_f32, line_color()),
                egui::StrokeKind::Inside,
            );
            painter.circle_filled(
                rect.min + Vec2::new(28.0, 27.0),
                11.0,
                tint.gamma_multiply(0.23),
            );
            painter.circle_filled(rect.min + Vec2::new(28.0, 27.0), 4.0, tint);
            painter.galley(
                rect.min + Vec2::new(15.0, 52.0),
                bounded_text(
                    &painter,
                    caption,
                    bold_font(13.0),
                    text_color(),
                    item_width - 25.0,
                    1,
                ),
                text_color(),
            );
            painter.galley(
                rect.min + Vec2::new(15.0, 77.0),
                bounded_text(
                    &painter,
                    sub,
                    FontId::proportional(11.0),
                    muted(),
                    item_width - 25.0,
                    2,
                ),
                muted(),
            );
        }
        ui.add_space(27.0);
        ui.label(
            RichText::new("Uygulama Hakkında")
                .size(19.0)
                .strong()
                .color(text_color()),
        );
        ui.add_space(10.0);
        ui.label(
            RichText::new(&app.description)
                .size(14.0)
                .color(text_color()),
        );
        ui.add_space(24.0);
        self.show_screenshot_gallery(ui, &app);
        ui.add_space(26.0);
        ui.label(
            RichText::new("Paket Bilgileri")
                .size(19.0)
                .strong()
                .color(text_color()),
        );
        ui.add_space(12.0);
        egui::Frame::new()
            .fill(surface())
            .corner_radius(12.0)
            .inner_margin(Margin::same(18))
            .show(ui, |ui| {
                detail_row(ui, "Paket kimliği", &app.id);
                ui.separator();
                detail_row(ui, "Yayıncı", &app.publisher);
                ui.separator();
                detail_row(ui, "Kategori", app.category.label());
                if let Some(info) = self.installed.get(&app.id.to_lowercase()) {
                    if !info.version.is_empty() {
                        ui.separator();
                        detail_row(ui, "Kurulu sürüm", &info.version);
                    }
                }
                if self.bundled(&app.id) && self.installed.contains_key(&app.id.to_lowercase()) {
                    ui.separator();
                    detail_row(ui, "Kurulum türü", "Umay Dock içinde • ayrı kaldırılamaz");
                }
                if let Some(info) = self.updates.get(&app.id.to_lowercase()) {
                    if let Some(version) = &info.available {
                        ui.separator();
                        detail_row(ui, "Yeni sürüm", version);
                    }
                }
                ui.separator();
                if github_apps::is_winss(&app.id) {
                    detail_row(ui, "Yükleme kaynağı", "Bağımsız GitHub paketi veya Umay Dock");
                    ui.separator();
                    detail_row(ui, "Kaynak depo", "github.com/uurcanfdn1/umay-ekran-alinti-araci");
                } else if let Some(spec) = github_apps::spec_for_id(&app.id) {
                    detail_row(ui, "Yükleme kaynağı", "GitHub Releases • SHA-256 doğrulamalı");
                    if let Some(release) = self.github_releases.get(&app.id.to_lowercase()) {
                        ui.separator();
                        detail_row(ui, "GitHub sürümü", &release.version);
                        ui.separator();
                        detail_row(ui, "Kurulum dosyası", &release.file_name);
                    }
                    ui.separator();
                    detail_row(ui, "Kaynak depo", &format!("github.com/uurcanfdn1/{}", spec.repo));
                } else {
                    detail_row(ui, "Yükleme kaynağı", "Windows Package Manager (winget)");
                }
            });
    }

    fn show_screenshot_gallery(&mut self, ui: &mut egui::Ui, app: &AppInfo) {
        ui.label(
            RichText::new("Ekran Görüntüleri")
                .size(19.0)
                .strong()
                .color(text_color()),
        );
        ui.add_space(8.0);
        let key = app.id.to_lowercase();
        if self
            .screenshot_gallery
            .as_ref()
            .is_none_or(|gallery| gallery.app_id != key)
        {
            self.enlarged_screenshot = None;
            self.screenshot_gallery = None;
            let mut images = Vec::new();
            for (index, asset) in screenshot_assets::embedded_screenshots(&key)
                .iter()
                .enumerate()
            {
                let Ok(decoded) = image::load_from_memory(asset.bytes) else {
                    continue;
                };
                let rgba = decoded.to_rgba8();
                let image = ColorImage::from_rgba_unmultiplied(
                    [rgba.width() as usize, rgba.height() as usize],
                    rgba.as_raw(),
                );
                let texture = ui.ctx().load_texture(
                    format!("app-screenshot-{key}-{index}"),
                    image,
                    TextureOptions::LINEAR,
                );
                images.push((texture, asset.caption.to_string()));
            }
            self.screenshot_gallery = Some(LoadedScreenshotGallery {
                app_id: key.clone(),
                images,
            });
        }
        let Some(images) = self
            .screenshot_gallery
            .as_ref()
            .map(|gallery| &gallery.images)
        else {
            return;
        };
        if images.is_empty() {
            ui.label(
                RichText::new("Bu uygulama için doğrulanmış ekran görüntüsü henüz mevcut değil.")
                    .size(13.0)
                    .color(muted()),
            );
            return;
        }
        ui.label(
            RichText::new("Kaynak: Flathub AppStream • Bazı görüntüler Linux sürümüne aittir; Windows görünümü farklı olabilir.")
                .size(11.5)
                .color(muted()),
        );
        ui.add_space(10.0);
        let mut selected = None;
        egui::ScrollArea::horizontal()
            .id_salt(("screenshots", &key))
            .auto_shrink([false; 2])
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    for (index, (texture, caption)) in images.iter().enumerate() {
                        ui.vertical(|ui| {
                            let size = texture.size_vec2();
                            let scale = (258.0 / size.x).min(158.0 / size.y);
                            let display = size * scale;
                            let response = ui.add(
                                egui::Image::new(texture)
                                    .fit_to_exact_size(display)
                                    .corner_radius(7.0)
                                    .sense(Sense::click()),
                            );
                            if response.clicked() {
                                selected = Some(index);
                            }
                            response.on_hover_text("Büyütmek için tıklayın");
                            let label = if caption.is_empty() {
                                format!("Görsel {}", index + 1)
                            } else {
                                caption.clone()
                            };
                            ui.add(
                                egui::Label::new(RichText::new(label).size(11.0).color(muted()))
                                    .truncate(),
                            );
                        });
                        ui.add_space(12.0);
                    }
                });
            });
        if let Some(index) = selected {
            self.enlarged_screenshot = Some(index);
        }
    }

    fn show_enlarged_screenshot(&mut self, ctx: &egui::Context) {
        let Some(index) = self.enlarged_screenshot else {
            return;
        };
        let Some((texture, caption)) = self
            .screenshot_gallery
            .as_ref()
            .filter(|gallery| gallery_belongs_to_view(&self.view, &gallery.app_id))
            .and_then(|gallery| gallery.images.get(index))
        else {
            self.enlarged_screenshot = None;
            return;
        };
        let mut open = true;
        egui::Window::new("Ekran Görüntüsü")
            .id(egui::Id::new("screenshot-preview"))
            .open(&mut open)
            .collapsible(false)
            .resizable(true)
            .default_width(800.0)
            .show(ctx, |ui| {
                let available = ctx.content_rect().size() * 0.8;
                let image_size = texture.size_vec2();
                let scale = (available.x / image_size.x)
                    .min(available.y / image_size.y)
                    .min(1.6);
                ui.add(egui::Image::new(texture).fit_to_exact_size(image_size * scale));
                if !caption.is_empty() {
                    ui.label(RichText::new(caption).size(12.0).color(muted()));
                }
                ui.label(
                    RichText::new("Kaynak: Flathub AppStream")
                        .size(11.0)
                        .color(muted()),
                );
            });
        if !open {
            self.enlarged_screenshot = None;
        }
    }

    fn deepin_row(&mut self, ui: &mut egui::Ui, app: &AppInfo, rect: egui::Rect) {
        ui.push_id(&app.id, |ui| {
            let (label, action) = self.action_for(app);
            let hovered = ui
                .ctx()
                .pointer_hover_pos()
                .is_some_and(|point| rect.contains(point));
            let fill = if hovered { hover() } else { card() };
            let painter = ui.painter_at(rect);
            painter.rect_filled(rect, 10.0, fill);
            painter.rect_stroke(
                rect,
                10.0,
                Stroke::new(0.7_f32, line_color()),
                egui::StrokeKind::Inside,
            );
            let button_rect = egui::Rect::from_min_size(
                egui::pos2(rect.right() - 84.0, rect.center().y - 13.0),
                Vec2::new(73.0, 26.0),
            );
            let body = rect.with_max_x(button_rect.left() - 5.0);
            let response = ui
                .interact(body, ui.id().with("deepin_details"), Sense::click())
                .on_hover_cursor(egui::CursorIcon::PointingHand);
            let icon_rect = egui::Rect::from_center_size(
                egui::pos2(rect.left() + 36.0, rect.center().y),
                Vec2::splat(40.0),
            );
            painter.circle_filled(
                egui::pos2(rect.left() + 8.0, rect.center().y),
                2.0,
                muted().gamma_multiply(0.45),
            );
            paint_app_icon(&painter, app, icon_rect, &self.icons);
            let left = icon_rect.right() + 11.0;
            let available = (button_rect.left() - left - 10.0).max(35.0);
            painter.galley(
                egui::pos2(left, rect.center().y - 24.0),
                bounded_text(
                    &painter,
                    &app.name,
                    bold_font(15.0),
                    text_color(),
                    available,
                    1,
                ),
                text_color(),
            );
            painter.galley(
                egui::pos2(left, rect.center().y + 1.0),
                bounded_text(
                    &painter,
                    &app.summary,
                    FontId::proportional(12.5),
                    muted(),
                    available,
                    1,
                ),
                muted(),
            );

            if self.selectable(app) {
                let key = app.id.to_lowercase();
                let mut selected = self.selected_apps.contains_key(&key);
                let check_rect = egui::Rect::from_min_size(
                    egui::pos2(rect.right() - 25.0, rect.top() + 3.0),
                    Vec2::splat(17.0),
                );
                if ui
                    .put(check_rect, egui::Checkbox::without_text(&mut selected))
                    .on_hover_text("Toplu kurulum için seç")
                    .changed()
                {
                    if selected {
                        self.selected_apps.insert(key, app.clone());
                    } else {
                        self.selected_apps.remove(&key);
                    }
                }
            }

            let button_hovered = ui
                .ctx()
                .pointer_hover_pos()
                .is_some_and(|pos| button_rect.contains(pos));
            let button_fill = if action.is_some() && button_hovered {
                PRIMARY
            } else {
                surface()
            };
            let button_color = if action.is_some() && button_hovered {
                Color32::WHITE
            } else if action.is_some() {
                PRIMARY
            } else {
                muted()
            };
            if let Some(action) = action {
                let button = ui.put(
                    button_rect,
                    egui::Button::new(
                        RichText::new(&label)
                            .font(bold_font(12.0))
                            .color(button_color),
                    )
                    .fill(button_fill)
                    .corner_radius(6.0)
                    .stroke(Stroke::new(
                        1.0_f32,
                        if button_hovered {
                            PRIMARY
                        } else {
                            line_color()
                        },
                    )),
                );
                if button.clicked() {
                    self.queue_operation(app, action);
                } else if response.clicked() {
                    self.open_detail(&app.id);
                }
            } else {
                // Installed/checking is a status label, not a disabled button:
                // egui's disabled opacity previously made it nearly invisible.
                painter.rect_filled(button_rect, 6.0, surface());
                painter.rect_stroke(
                    button_rect,
                    6.0,
                    Stroke::new(1.0_f32, line_color()),
                    egui::StrokeKind::Inside,
                );
                painter.text(
                    button_rect.center(),
                    Align2::CENTER_CENTER,
                    &label,
                    bold_font(12.0),
                    muted(),
                );
                if response.clicked() {
                    self.open_detail(&app.id);
                }
            }
        });
    }

    fn card_grid(&mut self, ui: &mut egui::Ui, apps: &[AppInfo]) {
        let available = ui.available_width();
        let columns = if available >= 580.0 { 2 } else { 1 };
        let gap = 11.0;
        let width = (available - gap * (columns - 1) as f32) / columns as f32;
        for chunk in apps.chunks(columns) {
            let (row, _) = ui.allocate_exact_size(Vec2::new(available, 76.0), Sense::hover());
            for (column, app) in chunk.iter().enumerate() {
                let origin = row.min + Vec2::new(column as f32 * (width + gap), 0.0);
                self.deepin_row(
                    ui,
                    app,
                    egui::Rect::from_min_size(origin, Vec2::new(width, 76.0)),
                );
            }
        }
    }
}

impl eframe::App for UmayMarket {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_events();
        if self.self_close_to_update {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        self.show_sidebar(ctx);
        self.show_header(ctx);
        self.show_status_bar(ctx);
        self.show_bulk_bar(ctx);
        self.release_inactive_screenshots();
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(background())
                    .inner_margin(Margin::symmetric(25, 25)),
            )
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false; 2])
                    .show(ui, |ui| match self.view.clone() {
                        View::Discover => self.show_discover(ui),
                        View::Essentials => self.show_essentials(ui),
                        View::Category(category) => self.show_category(ui, category),
                        View::AllCategories => self.show_all_categories(ui),
                        View::Installed => self.show_installed(ui),
                        View::Updates => self.show_updates(ui),
                        View::Downloads => self.show_downloads(ui),
                        View::Basket => self.show_basket(ui),
                        View::Search => self.show_search(ui),
                        View::Detail(id) => self.show_detail(ui, &id),
                    });
            });
        // Detail "Geri Dön" and any in-content navigation also release on
        // this exact frame; no cache survives in Discover, Search or other tabs.
        self.release_inactive_screenshots();
        self.show_enlarged_screenshot(ctx);
        self.launch_search_if_due();
        if self.searching
            || self.self_checking
            || self.self_installing
            || self.active.is_some()
            || self.inventory_loading
            || !self.pending.is_empty()
        {
            ctx.request_repaint_after(Duration::from_millis(100));
        }
    }
}

fn refresh_inventory(sender: Sender<Event>) {
    std::thread::spawn(move || {
        let (installed, orphans) = winget::scan_installed();
        let updates = winget::list_updates();
        let _ = sender.send(Event::Inventory { installed, updates, orphans });
    });
}

fn refresh_github(sender: Sender<Event>, force: bool) {
    std::thread::spawn(move || {
        let (releases, errors) = github_apps::fetch_all(force);
        let _ = sender.send(Event::GithubReleases { releases, errors });
    });
}

fn check_market_release(sender: Sender<Event>) {
    std::thread::spawn(move || {
        let _ = sender.send(Event::MarketRelease(self_update::check()));
    });
}

#[derive(Clone, Copy)]
enum NavIcon {
    Search,
    Discover,
    Essentials,
    AllCategories,
    Category(Category),
    Installed,
    Updates,
    Downloads,
}

#[derive(Clone, Copy)]
enum HeaderIcon {
    Back,
    Forward,
    Sun,
    Moon,
    Basket,
}

fn header_icon_button(ui: &mut egui::Ui, icon: HeaderIcon, enabled: bool) -> bool {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(37.0), Sense::click());
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    let painter = ui.painter_at(rect);
    painter.rect_filled(
        rect,
        10.0,
        if response.hovered() && enabled {
            hover()
        } else {
            background()
        },
    );
    let color = if enabled {
        text_color()
    } else {
        muted().gamma_multiply(0.48)
    };
    let center = rect.center();
    let point = |x, y| center + Vec2::new(x, y);
    let stroke = Stroke::new(1.8_f32, color);
    let line = |a: (f32, f32), b: (f32, f32)| {
        painter.line_segment([point(a.0, a.1), point(b.0, b.1)], stroke);
    };
    match icon {
        HeaderIcon::Back => {
            line((3.0, -7.0), (-4.0, 0.0));
            line((-4.0, 0.0), (3.0, 7.0));
        }
        HeaderIcon::Forward => {
            line((-3.0, -7.0), (4.0, 0.0));
            line((4.0, 0.0), (-3.0, 7.0));
        }
        HeaderIcon::Sun => {
            painter.circle_stroke(center, 4.0, stroke);
            for n in 0..8 {
                let angle = n as f32 * std::f32::consts::TAU / 8.0;
                let dir = Vec2::new(angle.cos(), angle.sin());
                painter.line_segment([center + dir * 7.0, center + dir * 10.0], stroke);
            }
        }
        HeaderIcon::Moon => {
            painter.circle_stroke(center, 8.0, stroke);
            painter.circle_filled(point(4.0, -4.0), 7.0, background());
        }
        HeaderIcon::Basket => {
            painter.rect_stroke(
                egui::Rect::from_center_size(point(0.0, 3.0), Vec2::new(15.0, 11.0)),
                2.0,
                stroke,
                egui::StrokeKind::Inside,
            );
            line((-5.0, -3.0), (-2.0, -8.0));
            line((-2.0, -8.0), (2.0, -8.0));
            line((2.0, -8.0), (5.0, -3.0));
        }
    }
    enabled && response.clicked()
}

fn paint_store_logo(painter: &egui::Painter, rect: egui::Rect) {
    painter.rect_filled(rect, 8.0, PRIMARY);
    let bag = egui::Rect::from_min_size(
        rect.left_top() + Vec2::new(7.0, 12.0),
        Vec2::new(14.0, 11.0),
    );
    painter.rect_stroke(
        bag,
        2.0,
        Stroke::new(1.6_f32, Color32::WHITE),
        egui::StrokeKind::Inside,
    );
    painter.add(egui::Shape::line(
        vec![
            rect.left_top() + Vec2::new(10.0, 13.0),
            rect.left_top() + Vec2::new(10.0, 8.0),
            rect.left_top() + Vec2::new(18.0, 8.0),
            rect.left_top() + Vec2::new(18.0, 13.0),
        ],
        Stroke::new(1.6_f32, Color32::WHITE),
    ));
}

fn category_chip(ui: &mut egui::Ui, category: Category) -> bool {
    let label = category.short_label();
    let width = 41.0 + label.chars().count() as f32 * 7.0;
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 36.0), Sense::click());
    let accent = category.accent();
    let painter = ui.painter_at(rect);
    painter.rect_filled(
        rect,
        14.0,
        accent.gamma_multiply(if response.hovered() { 0.37 } else { 0.22 }),
    );
    painter.rect_stroke(
        rect,
        14.0,
        Stroke::new(1.0_f32, accent.gamma_multiply(0.60)),
        egui::StrokeKind::Inside,
    );
    painter.circle_filled(rect.left_center() + Vec2::new(17.0, 0.0), 4.0, accent);
    painter.text(
        rect.left_center() + Vec2::new(30.0, 0.0),
        Align2::LEFT_CENTER,
        label,
        bold_font(12.0),
        text_color(),
    );
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
}

fn paint_nav_icon(p: &egui::Painter, icon: NavIcon, center: egui::Pos2, color: Color32) {
    let point = |x, y| center + egui::vec2(x, y);
    let stroke = Stroke::new(1.45_f32, color);
    let line = |a: (f32, f32), b: (f32, f32)| {
        p.line_segment([point(a.0, a.1), point(b.0, b.1)], stroke);
    };
    let path = |points: &[(f32, f32)]| {
        p.add(egui::Shape::line(
            points.iter().map(|&(x, y)| point(x, y)).collect(),
            stroke,
        ));
    };
    match icon {
        NavIcon::Search => {
            p.circle_stroke(point(-1.4, -1.4), 4.7, stroke);
            line((2.2, 2.2), (6.4, 6.4));
        }
        NavIcon::Discover => {
            p.circle_stroke(center, 7.0, stroke);
            path(&[
                (-3.0, 3.0),
                (-1.0, -1.0),
                (3.0, -3.0),
                (1.0, 1.0),
                (-3.0, 3.0),
            ]);
        }
        NavIcon::Essentials => {
            p.rect_stroke(
                egui::Rect::from_center_size(center, Vec2::splat(13.0)),
                3.0,
                stroke,
                egui::StrokeKind::Inside,
            );
            line((-2.8, 0.0), (2.8, 0.0));
            line((0.0, -2.8), (0.0, 2.8));
        }
        NavIcon::AllCategories => {
            for (x, y) in [(-4.0, -4.0), (4.0, -4.0), (-4.0, 4.0), (4.0, 4.0)] {
                p.rect_stroke(
                    egui::Rect::from_center_size(point(x, y), Vec2::splat(5.0)),
                    1.3,
                    stroke,
                    egui::StrokeKind::Inside,
                );
            }
        }
        NavIcon::Category(Category::Umay) => {
            p.circle_stroke(center, 7.0, stroke);
            line((-3.0, -2.0), (0.0, 3.0));
            line((0.0, 3.0), (4.0, -4.0));
        }
        NavIcon::Category(Category::Games) => {
            p.rect_stroke(
                egui::Rect::from_center_size(center, Vec2::new(15.0, 10.0)),
                4.0,
                stroke,
                egui::StrokeKind::Inside,
            );
            line((-5.0, 0.0), (-1.0, 0.0));
            line((-3.0, -2.0), (-3.0, 2.0));
            p.circle_filled(point(3.0, 0.0), 1.1, color);
        }
        NavIcon::Category(Category::Internet) => {
            p.circle_stroke(center, 7.0, stroke);
            p.add(egui::epaint::EllipseShape::stroke(
                center,
                Vec2::new(3.1, 7.0),
                stroke,
            ));
            line((-7.0, 0.0), (7.0, 0.0));
        }
        NavIcon::Category(Category::Developer) => {
            path(&[(-3.0, -4.0), (-7.0, 0.0), (-3.0, 4.0)]);
            path(&[(3.0, -4.0), (7.0, 0.0), (3.0, 4.0)]);
            line((1.5, -5.0), (-1.5, 5.0));
        }
        NavIcon::Category(Category::Media) => {
            p.circle_stroke(center, 7.0, stroke);
            path(&[(-2.0, -3.0), (3.5, 0.0), (-2.0, 3.0), (-2.0, -3.0)]);
        }
        NavIcon::Category(Category::System) => {
            p.rect_stroke(
                egui::Rect::from_center_size(center, Vec2::new(14.0, 10.0))
                    .translate(Vec2::new(0.0, -1.6)),
                2.0,
                stroke,
                egui::StrokeKind::Inside,
            );
            line((0.0, 3.0), (0.0, 6.0));
            line((-4.0, 6.0), (4.0, 6.0));
        }
        NavIcon::Installed => {
            path(&[
                (-6.0, -4.0),
                (0.0, -7.0),
                (6.0, -4.0),
                (6.0, 4.0),
                (0.0, 7.0),
                (-6.0, 4.0),
                (-6.0, -4.0),
                (0.0, -1.0),
                (6.0, -4.0),
            ]);
            line((0.0, -1.0), (0.0, 7.0));
        }
        NavIcon::Updates => {
            let arc = (0..=18)
                .map(|i| {
                    let angle = (35.0_f32 + i as f32 * 16.0).to_radians();
                    point(6.0 * angle.cos(), 6.0 * angle.sin())
                })
                .collect();
            p.add(egui::Shape::line(arc, stroke));
            path(&[(5.5, -6.0), (5.5, -3.7), (2.0, -3.7)]);
        }
        NavIcon::Downloads => {
            line((0.0, -7.0), (0.0, 3.0));
            path(&[(-4.0, 0.0), (0.0, 4.0), (4.0, 0.0)]);
            path(&[(-6.5, 3.0), (-6.5, 6.5), (6.5, 6.5), (6.5, 3.0)]);
        }
    }
}

fn format_download_speed(bytes_per_second: u64) -> String {
    if bytes_per_second >= 1_000_000 {
        format!("Hız: {:.1} MB/sn", bytes_per_second as f64 / 1_000_000.0)
    } else if bytes_per_second >= 1_000 {
        format!("Hız: {:.0} KB/sn", bytes_per_second as f64 / 1_000.0)
    } else {
        format!("Hız: {bytes_per_second} B/sn")
    }
}

fn nav_button(ui: &mut egui::Ui, icon: NavIcon, label: &str, selected: bool, count: usize) -> bool {
    let response = ui.add_sized(
        [ui.available_width(), 38.0],
        egui::Button::new("")
            .corner_radius(10.0)
            .fill(if selected {
                if dark_theme() {
                    Color32::from_rgb(38, 58, 84)
                } else {
                    Color32::from_rgb(229, 240, 255)
                }
            } else {
                sidebar_fill()
            })
            .selected(selected),
    );
    let rect = response.rect;
    let painter = ui.painter_at(rect);
    let color = if selected {
        PRIMARY
    } else if response.hovered() {
        text_color()
    } else if dark_theme() {
        Color32::from_rgb(192, 199, 211)
    } else {
        Color32::from_rgb(77, 86, 101)
    };
    paint_nav_icon(
        &painter,
        icon,
        rect.left_center() + Vec2::new(15.0, 0.0),
        color,
    );
    let mut right = rect.right() - 8.0;
    if count > 0 {
        let (badge_fill, badge_text) = if dark_theme() {
            (Color32::from_rgb(49, 103, 209), Color32::WHITE)
        } else {
            (
                Color32::from_rgb(211, 233, 255),
                Color32::from_rgb(0, 95, 206),
            )
        };
        let galley = painter.layout_no_wrap(count.to_string(), bold_font(12.0), badge_text);
        let badge_size = Vec2::new((galley.size().x + 14.0).max(22.0), 21.0);
        let badge = egui::Rect::from_center_size(
            egui::pos2(right - badge_size.x / 2.0, rect.center().y),
            badge_size,
        );
        painter.rect_filled(badge, 11.0, badge_fill);
        painter.galley(badge.center() - galley.size() / 2.0, galley, badge_text);
        right = badge.left() - 8.0;
    }
    let left = rect.left() + 30.0;
    let text = bounded_text(&painter, label, bold_font(13.0), color, right - left, 1);
    painter.galley(
        egui::pos2(left, rect.center().y - text.size().y / 2.0),
        text,
        color,
    );
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::Button, true, selected, label)
    });
    response.clicked()
}

fn bounded_text(
    painter: &egui::Painter,
    text: &str,
    font: FontId,
    color: Color32,
    width: f32,
    rows: usize,
) -> std::sync::Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::simple(text.to_owned(), font, color, width.max(1.0));
    job.wrap.max_rows = rows;
    painter.layout_job(job)
}

fn bold_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("umay-bold".into()))
}

fn paint_hero_gradient(painter: &egui::Painter, rect: egui::Rect, from: Color32, to: Color32) {
    // Use the rounded outline as the mesh boundary so the gradient never spills out.
    const RADIUS: f32 = 14.0;
    let radius = RADIUS.min(rect.width() / 2.0);
    let mut mesh = egui::Mesh::default();
    let mut vertex = |pos: egui::Pos2| {
        let t = ((pos.x - rect.left()) / rect.width()).clamp(0.0, 1.0);
        mesh.colored_vertex(pos, from.lerp_to_gamma(to, t));
    };
    vertex(rect.center());
    for (corner, (x, y)) in [
        (rect.right() - radius, rect.bottom() - radius),
        (rect.left() + radius, rect.bottom() - radius),
        (rect.left() + radius, rect.top() + radius),
        (rect.right() - radius, rect.top() + radius),
    ]
    .into_iter()
    .enumerate()
    {
        for step in 0..=8 {
            let angle = (corner as f32 + step as f32 / 8.0) * std::f32::consts::FRAC_PI_2;
            vertex(egui::pos2(
                x + angle.cos() * radius,
                y + angle.sin() * radius,
            ));
        }
    }
    let len = mesh.vertices.len() as u32;
    for i in 1..len {
        mesh.add_triangle(0, i, if i + 1 == len { 1 } else { i + 1 });
    }
    painter.add(egui::Shape::mesh(mesh));
}

fn load_embedded_icons(ctx: &egui::Context, catalog: &[AppInfo]) -> HashMap<String, TextureHandle> {
    let mut icons = HashMap::with_capacity(catalog.len());
    for app in catalog {
        let key = app.id.to_lowercase();
        // Preserve existing downloaded brand art when a Winget ID changes
        // only by an upstream package version suffix.
        let lookup_key = match key.as_str() {
            "gimp.gimp.3" => "gimp.gimp",
            "python.python.3.12" => "python.python.3.13",
            _ => key.as_str(),
        };
        let Some(bytes) = icon_assets::embedded_icon(lookup_key) else {
            continue;
        };
        // The WinSS icon contains thin, dashed capture-frame lines. Sampling
        // its 256px artwork directly at ~40px makes these look jagged in the
        // application list. Use a separately antialiased texture for small
        // tiles while preserving the full-resolution icon on detail pages.
        if github_apps::is_winss(&app.id) {
            if let Some(small_icon) = make_winss_list_icon(bytes) {
                icons.insert(
                    WINSS_LIST_TEXTURE_KEY.to_owned(),
                    ctx.load_texture("winss-list-64", small_icon, TextureOptions::LINEAR),
                );
            }
        }
        let Ok(decoded) = image::load_from_memory(bytes) else {
            continue;
        };
        let rgba = decoded.to_rgba8();
        let size = [rgba.width() as usize, rgba.height() as usize];
        let color_image = ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
        icons.insert(
            key,
            ctx.load_texture(
                format!("brand-icon-{}", app.id),
                color_image,
                TextureOptions::LINEAR,
            ),
        );
    }
    icons
}

const WINSS_LIST_TEXTURE_KEY: &str = "winss:small-list-texture";

fn make_winss_list_icon(bytes: &[u8]) -> Option<ColorImage> {
    let mut rgba = image::load_from_memory(bytes).ok()?.to_rgba8();
    // Premultiply before resampling to avoid bright fringes at the transparent
    // rounded corners; PNGs may store white RGB in completely clear pixels.
    for pixel in rgba.pixels_mut() {
        let alpha = pixel[3] as u16;
        for channel in 0..3 {
            pixel[channel] = ((pixel[channel] as u16 * alpha + 127) / 255) as u8;
        }
    }
    let mut small = image::imageops::resize(
        &rgba,
        64,
        64,
        image::imageops::FilterType::Lanczos3,
    );
    for pixel in small.pixels_mut() {
        let alpha = pixel[3] as u16;
        for channel in 0..3 {
            pixel[channel] = if alpha == 0 {
                0
            } else {
                ((pixel[channel] as u32 * 255 + alpha as u32 / 2) / alpha as u32)
                    .min(255) as u8
            };
        }
    }
    Some(ColorImage::from_rgba_unmultiplied([64, 64], small.as_raw()))
}

fn app_badge(ui: &mut egui::Ui, app: &AppInfo, size: f32, icons: &HashMap<String, TextureHandle>) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    paint_app_icon(ui.painter(), app, rect, icons);
}

fn paint_app_icon(
    painter: &egui::Painter,
    app: &AppInfo,
    rect: egui::Rect,
    icons: &HashMap<String, TextureHandle>,
) {
    if github_apps::is_winss(&app.id) && rect.width() <= 52.0 {
        if let Some(icon) = icons.get(WINSS_LIST_TEXTURE_KEY) {
            // The approved WinSS artwork already has its own rounded tile.
            // Drawing a second pale frame and 9% padding shrank it visibly.
            painter.image(
                icon.id(),
                rect,
                egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)),
                Color32::WHITE,
            );
            return;
        }
    }
    if let Some(icon) = icons.get(&app.id.to_lowercase()) {
        let size = rect.width();
        // Real brand artwork already carries the brand's colours. Avoid
        // tinting the tile with app.accent: that made monochrome assets look
        // like incorrect recoloured icons in both Deepin themes.
        let radius = CornerRadius::same((size * 0.23) as u8);
        painter.rect_filled(
            rect,
            radius,
            if dark_theme() {
                Color32::from_rgb(239, 241, 245)
            } else {
                Color32::from_rgb(249, 250, 252)
            },
        );
        painter.rect_stroke(
            rect,
            radius,
            Stroke::new(
                0.6_f32,
                if dark_theme() {
                    Color32::from_rgb(103, 108, 117)
                } else {
                    Color32::from_rgb(224, 228, 235)
                },
            ),
            egui::StrokeKind::Inside,
        );
        let pad = (size * 0.09).clamp(3.0, 9.0);
        painter.image(
            icon.id(),
            rect.shrink(pad),
            egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)),
            Color32::WHITE,
        );
    } else {
        paint_app_badge(painter, app, rect);
    }
}

// The original initials badge remains the fallback for unknown winget packages.
fn paint_app_badge(painter: &egui::Painter, app: &AppInfo, rect: egui::Rect) {
    let size = rect.width();
    painter.rect_filled(
        rect,
        CornerRadius::same((size * 0.23) as u8),
        app.accent.gamma_multiply(0.78),
    );
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        &app.initials,
        bold_font(size * 0.31),
        Color32::WHITE,
    );
}

fn detail_row(ui: &mut egui::Ui, label: &str, value: &str) {
    ui.horizontal(|ui| {
        ui.add_sized(
            [142.0, 29.0],
            egui::Label::new(RichText::new(label).size(12.0).color(muted())),
        );
        ui.add(egui::Label::new(RichText::new(value).size(12.0).color(text_color())).truncate());
    });
}

fn empty_state(ui: &mut egui::Ui, title: &str, subtitle: &str) {
    ui.add_space(60.0);
    ui.vertical_centered(|ui| {
        ui.label(RichText::new("◌").size(48.0).color(PRIMARY));
        ui.add_space(10.0);
        ui.label(RichText::new(title).size(19.0).strong().color(text_color()));
        ui.add_space(7.0);
        ui.label(RichText::new(subtitle).size(12.0).color(muted()));
    });
}

fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    if let Ok(bytes) = std::fs::read(r"C:\Windows\Fonts\segoeui.ttf") {
        fonts
            .font_data
            .insert("segoe".into(), FontData::from_owned(bytes).into());
        fonts
            .families
            .entry(FontFamily::Proportional)
            .or_default()
            .insert(0, "segoe".into());
    }
    if let Ok(bytes) = std::fs::read(r"C:\Windows\Fonts\seguisym.ttf") {
        fonts
            .font_data
            .insert("symbols".into(), FontData::from_owned(bytes).into());
        fonts
            .families
            .entry(FontFamily::Proportional)
            .or_default()
            .push("symbols".into());
    }
    let mut bold = fonts.families[&FontFamily::Proportional].clone();
    if let Ok(bytes) = std::fs::read(r"C:\Windows\Fonts\segoeuib.ttf") {
        fonts
            .font_data
            .insert("segoe-bold".into(), FontData::from_owned(bytes).into());
        bold.insert(0, "segoe-bold".into());
    }
    fonts
        .families
        .insert(FontFamily::Name("umay-bold".into()), bold);
    ctx.set_fonts(fonts);
}

fn configure_style(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();
    style.visuals = if dark_theme() {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    style.visuals.panel_fill = background();
    style.visuals.window_fill = background();
    style.visuals.extreme_bg_color = surface();
    style.visuals.widgets.inactive.bg_fill = surface();
    style.visuals.widgets.hovered.bg_fill = hover();
    style.visuals.widgets.active.bg_fill = PRIMARY;
    style.visuals.selection.bg_fill = PRIMARY.gamma_multiply(0.3);
    style.visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, line_color());
    style.visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, line_color());
    style.visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, PRIMARY);
    style.visuals.override_text_color = Some(text_color());
    style
        .text_styles
        .insert(egui::TextStyle::Body, FontId::proportional(15.0));
    style
        .text_styles
        .insert(egui::TextStyle::Button, FontId::proportional(14.0));
    style
        .text_styles
        .insert(egui::TextStyle::Small, FontId::proportional(12.0));
    style.spacing.item_spacing = Vec2::new(8.0, 8.0);
    style.spacing.button_padding = Vec2::new(10.0, 7.0);
    ctx.set_style(style);
}

fn window_icon() -> egui::IconData {
    let rgba = image::load_from_memory(include_bytes!("../assets/umay-market-icon.png"))
        .expect("Embedded Umay Market icon must be a valid PNG")
        .to_rgba8();
    egui::IconData {
        width: rgba.width(),
        height: rgba.height(),
        rgba: rgba.into_raw(),
    }
}

fn main() -> eframe::Result {
    if let Some(code) = self_update::handle_helper_args() {
        std::process::exit(code);
    }
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Umay Market")
            .with_inner_size([1180.0, 760.0])
            .with_min_inner_size([960.0, 620.0])
            .with_icon(std::sync::Arc::new(window_icon())),
        ..Default::default()
    };
    eframe::run_native(
        "Umay Market",
        options,
        Box::new(|cc| Ok(Box::new(UmayMarket::new(cc)))),
    )
}
