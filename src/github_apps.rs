//! Public Umay GitHub releases: discovery, version checks and Windows installers.
//! Only repositories listed below are trusted; URLs and hashes come from their
//! GitHub Releases API, never from arbitrary search results or repository code.

use crate::catalog::{AppInfo, Category};
use crate::winget::{Action, Operation, PackageRow, ProgressUpdate, CANCELLED_MESSAGE};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fs::{self, OpenOptions};
use std::io::{Read, Write};
use std::path::PathBuf;
#[cfg(windows)]
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const OWNER: &str = "uurcanfdn1";

pub struct Spec {
    pub repo: &'static str,
    pub name: &'static str,
    pub summary: &'static str,
    pub registry_name: &'static str,
    pub registry_id: &'static str,
    pub accent: u32,
}

pub const APPS: &[Spec] = &[
    Spec {
        repo: "umay-hesap-makinesi",
        name: "Umay Hesap Makinesi",
        summary: "Standart ve bilimsel hesaplamalar için modern hesap makinesi.",
        registry_name: "Umay Hesap Makinesi",
        registry_id: "{5F0D65F1-7A59-4D13-BC35-A8221B9DAA72}",
        accent: 0x387bea,
    },
    Spec {
        repo: "umay-hizli-komut-paleti",
        name: "Umay Hızlı Komut Paleti",
        summary: "Uygulamaları ve komutları klavyeden hızla açın.",
        registry_name: "Umay Hızlı Komut Paleti",
        registry_id: "{0D243D07-6E61-48B3-9F92-202A76D3FBA5}",
        accent: 0x9775df,
    },
    Spec {
        repo: "umay-not-defteri",
        name: "Umay Not Defteri",
        summary: "Hızlı ve sade bir Windows metin düzenleyicisi.",
        registry_name: "Umay Not Defteri",
        registry_id: "{E32A5B70-BC5D-4B65-AB89-8E79FD24B126}",
        accent: 0x41aa91,
    },
    Spec {
        repo: "umay-paint",
        name: "Umay Paint",
        summary: "Çizim ve resim düzenleme uygulaması.",
        registry_name: "Umay Paint",
        registry_id: "{AE836F25-8B49-407F-A24B-5F2917C8C8A2}",
        accent: 0xf28d6d,
    },
    Spec {
        repo: "performans-gosterge-araci",
        name: "Umay Performans",
        summary: "CPU, GPU ve bellek kullanımını canlı takip edin.",
        registry_name: "Performans",
        registry_id: "{96B9670E-B175-4864-B6D5-2A6CA6363143}",
        accent: 0x30b9c7,
    },
    Spec {
        repo: "umay-dock",
        name: "Umay Dock",
        summary: "Windows için özelleştirilebilir dock; Hızlı Komut Paleti ve WinSS içerir.",
        registry_name: "Umay Dock",
        registry_id: "",
        accent: 0x35b8cb,
    },
];

pub const WINSS_ID: &str = "bundled:umay-dock/winss";
pub const DOCK_REPO: &str = "umay-dock";

pub fn is_winss(id: &str) -> bool {
    id.eq_ignore_ascii_case(WINSS_ID)
}

pub fn is_dock(spec: &Spec) -> bool {
    spec.repo == DOCK_REPO
}

pub fn id(spec: &Spec) -> String {
    format!("github:{OWNER}/{}", spec.repo)
}

pub fn spec_for_id(app_id: &str) -> Option<&'static Spec> {
    APPS.iter().find(|spec| id(spec).eq_ignore_ascii_case(app_id))
}

pub fn catalog_entries() -> Vec<AppInfo> {
    let mut entries: Vec<_> = APPS.iter()
        .map(|spec| {
            let mut app = AppInfo::new(
                &id(spec),
                spec.name,
                "Umay • GitHub Releases",
                spec.summary,
                Category::Umay,
                spec.accent,
            );
            app.description = format!(
                "{} GitHub hesabındaki Umay uygulamasıdır. {} Market, GitHub'daki yayınlanmış Windows kurulumlarını doğrulayarak indirir; yeni sürümleri bu sayfadan yükleyebilirsiniz.",
                spec.name, spec.summary
            );
            app
        })
        .collect();
    let mut winss = AppInfo::new(
        WINSS_ID,
        "Umay Ekran Alıntısı (WinSS)",
        "Umay • Dock bileşeni",
        "Umay Dock ile sunulan ekran alıntısı aracı.",
        Category::Umay,
        0x35b8cb,
    );
    winss.description = "WinSS, Umay Dock içinde yer alır. Yalnızca Dock gerçekten kuruluysa burada yüklü görünür; ayrı bir kurulum veya kaldırma işlemi yapılmaz.".into();
    entries.push(winss);
    entries
}

fn display_name_matches(actual: &str, expected: &str, version: &str) -> bool {
    let actual = actual.trim();
    let expected = expected.trim();
    if actual.eq_ignore_ascii_case(expected) {
        return true;
    }
    let Some(suffix) = actual.get(expected.len()..) else {
        return false;
    };
    if !actual.get(..expected.len()).is_some_and(|s| s.eq_ignore_ascii_case(expected)) {
        return false;
    }
    if !suffix.starts_with(char::is_whitespace) {
        return false;
    }
    let suffix = suffix.trim();
    let version = version.trim().trim_start_matches(['v', 'V']);
    let Some(rest) = suffix.strip_prefix(version) else {
        return false;
    };
    !version.is_empty() && (rest.is_empty() || rest.trim().eq_ignore_ascii_case("sürümü"))
}

#[derive(Clone, Debug)]
pub struct Release {
    pub version: String,
    pub file_name: String,
    pub url: String,
    pub sha256: String,
    pub size: u64,
}

fn installer_name(name: &str) -> bool {
    name.to_ascii_lowercase().ends_with("setup.exe")
}

fn valid_download_url(spec: &Spec, url: &str) -> bool {
    url.starts_with(&format!(
        "https://github.com/{OWNER}/{}/releases/download/",
        spec.repo
    ))
}

fn parse_release(spec: &Spec, json: &Value) -> Result<Release, String> {
    let version = json["tag_name"]
        .as_str()
        .filter(|tag| !tag.trim().is_empty())
        .ok_or("GitHub sürüm etiketi bulunamadı.")?;
    let assets = json["assets"]
        .as_array()
        .ok_or("GitHub sürümünde dosya listesi yok.")?;
    let asset = assets
        .iter()
        .find(|asset| asset["name"].as_str().is_some_and(installer_name))
        .ok_or("Bu sürümde Windows Setup.exe kurulum dosyası yayınlanmamış.")?;
    let file_name = asset["name"].as_str().unwrap();
    let url = asset["browser_download_url"]
        .as_str()
        .ok_or("Kurulum dosyasının indirme adresi yok.")?;
    if !valid_download_url(spec, url) {
        return Err("GitHub indirme adresi beklenen depoya ait değil.".into());
    }
    let digest = asset["digest"].as_str().unwrap_or("");
    let hash = digest.strip_prefix("sha256:").unwrap_or("");
    if hash.len() != 64 || !hash.bytes().all(|ch| ch.is_ascii_hexdigit()) {
        return Err("Kurulum dosyasında doğrulanabilir SHA-256 bilgisi yok.".into());
    }
    Ok(Release {
        version: version.to_owned(),
        file_name: file_name.to_owned(),
        url: url.to_owned(),
        sha256: hash.to_ascii_lowercase(),
        size: asset["size"].as_u64().unwrap_or(0),
    })
}

pub fn fetch_release(spec: &Spec) -> Result<Release, String> {
    let url = format!("https://api.github.com/repos/{OWNER}/{}/releases/latest", spec.repo);
    let result: Value = ureq::get(&url)
        .set("User-Agent", "UmayMarket/1.1")
        .set("Accept", "application/vnd.github+json")
        .timeout(Duration::from_secs(12))
        .call()
        .map_err(|err| format!("GitHub sürüm bilgisi alınamadı: {err}"))?
        .into_json()
        .map_err(|err| format!("GitHub yanıtı okunamadı: {err}"))?;
    parse_release(spec, &result)
}

pub fn fetch_all() -> (HashMap<String, Release>, HashMap<String, String>) {
    let mut releases = HashMap::new();
    let mut errors = HashMap::new();
    for spec in APPS {
        match fetch_release(spec) {
            Ok(release) => {
                releases.insert(id(spec).to_lowercase(), release);
            }
            Err(error) => {
                errors.insert(id(spec).to_lowercase(), error);
            }
        }
    }
    (releases, errors)
}

fn version_numbers(version: &str) -> Option<Vec<u64>> {
    let version = version.trim().trim_start_matches(['v', 'V']);
    if version.is_empty() {
        return None;
    }
    version.split('.').map(str::parse::<u64>).collect::<Result<Vec<_>, _>>().ok()
}

/// Compare numeric version components. Unknown version strings are not treated
/// as upgrades, preventing accidental downgrades or repeated installations.
pub fn newer(latest: &str, installed: &str) -> bool {
    match (version_numbers(latest), version_numbers(installed)) {
        (Some(mut latest), Some(mut installed)) => {
            let count = latest.len().max(installed.len());
            latest.resize(count, 0);
            installed.resize(count, 0);
            latest > installed
        }
        _ => false,
    }
}

#[cfg(windows)]
fn uninstall_key(spec: &Spec) -> Option<winreg::RegKey> {
    use winreg::{enums::*, RegKey};
    if is_dock(spec) {
        return [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE].iter().find_map(|root| {
            let parent = RegKey::predef(*root)
                .open_subkey_with_flags(r"Software\Microsoft\Windows\CurrentVersion\Uninstall", KEY_READ).ok()?;
            parent.enum_keys().flatten().find_map(|name| {
                let key = parent.open_subkey_with_flags(&name, KEY_READ).ok()?;
                let display: String = key.get_value("DisplayName").ok()?;
                let version: String = key.get_value("DisplayVersion").ok()?;
                if display_name_matches(&display, spec.registry_name, &version) {
                    Some(key)
                } else {
                    None
                }
            })
        });
    }
    let path = format!(
        r"Software\Microsoft\Windows\CurrentVersion\Uninstall\{}_is1",
        spec.registry_id
    );
    [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE].iter().find_map(|root| {
        RegKey::predef(*root).open_subkey_with_flags(&path, KEY_READ).ok()
    })
}

#[cfg(windows)]
pub fn installed_versions() -> HashMap<String, PackageRow> {
    let mut installed: HashMap<_, _> = APPS.iter()
        .filter_map(|spec| {
            let key = uninstall_key(spec)?;
            let display_name: String = key.get_value("DisplayName").ok()?;
            let version: String = key.get_value("DisplayVersion").ok()?;
            if !display_name_matches(&display_name, spec.registry_name, &version) {
                return None;
            }
            // A leftover uninstall entry alone cannot prove that a Dock is installed.
            if is_dock(spec) {
                let dir: String = key.get_value("InstallLocation").ok()?;
                let dir = PathBuf::from(dir);
                if !dir.join("Umay-Dock.exe").is_file()
                    || !dir.join("kenar_tray_observer.dll").is_file()
                    || !version_numbers(&version).is_some_and(|v| v >= vec![0, 2, 40])
                {
                    return None;
                }
            }
            Some((
                id(spec).to_lowercase(),
                PackageRow {
                    id: id(spec),
                    name: spec.name.to_owned(),
                    version,
                    available: None,
                },
            ))
        })
        .collect();
    // Bundle membership does not imply an independently installed package.
    if installed.contains_key(&id(APPS.last().expect("Dock spec")).to_lowercase()) {
        installed.insert(
            WINSS_ID.to_owned(),
            PackageRow {
                id: WINSS_ID.to_owned(),
                name: "Umay Ekran Alıntısı (WinSS)".into(),
                version: "Dock içinde".into(),
                available: None,
            },
        );
    }
    installed
}

#[cfg(not(windows))]
pub fn installed_versions() -> HashMap<String, PackageRow> {
    HashMap::new()
}

#[cfg(windows)]
fn uninstall_exe(spec: &Spec) -> Result<PathBuf, String> {
    let key = uninstall_key(spec).ok_or("Windows kaldırma kaydı bulunamadı.")?;
    let command: String = key
        .get_value("UninstallString")
        .map_err(|_| "Kaldırma komutu bulunamadı.".to_owned())?;
    let command = command.trim();
    let path = if let Some(rest) = command.strip_prefix('"') {
        rest.split_once('"').map(|(path, _)| path)
    } else {
        command.split_once(".exe").map(|(path, _)| &command[..path.len() + 4])
    }
    .ok_or("Windows kaldırma komutu geçersiz.")?;
    let path = PathBuf::from(path);
    if !path.is_file() {
        return Err("Kaldırma programı artık diskte bulunamadı.".into());
    }
    Ok(path)
}

fn check_cancel(cancel: &AtomicBool) -> Result<(), String> {
    if cancel.load(Ordering::Relaxed) {
        Err(CANCELLED_MESSAGE.into())
    } else {
        Ok(())
    }
}

#[cfg(windows)]
fn run_installer(
    path: &std::path::Path,
    cancel: &AtomicBool,
    stage: &str,
    on_progress: &mut impl FnMut(ProgressUpdate),
) -> Result<(), String> {
    check_cancel(cancel)?;
    on_progress(ProgressUpdate {
        stage: stage.into(),
        percent: None,
        transfer: None,
        speed_bps: None,
    });
    use std::os::windows::process::CommandExt;
    let mut child = Command::new(path)
        .args(["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART", "/SP-"])
        .creation_flags(0x0800_0000)
        .stdin(Stdio::null())
        .spawn()
        .map_err(|err| format!("Kurulum programı açılamadı: {err}"))?;
    loop {
        if cancel.load(Ordering::Relaxed) {
            let _ = child.kill();
            let _ = child.wait();
            return Err(CANCELLED_MESSAGE.into());
        }
        match child.try_wait() {
            Ok(Some(exit)) if exit.success() => return Ok(()),
            Ok(Some(exit)) => return Err(format!("Kurulum programı hata kodu ile kapandı: {exit}")),
            Ok(None) => std::thread::sleep(Duration::from_millis(120)),
            Err(err) => return Err(format!("Kurulum sonucu okunamadı: {err}")),
        }
    }
}

struct DownloadCleanup(PathBuf);
impl Drop for DownloadCleanup {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

fn download(
    release: &Release,
    cancel: &AtomicBool,
    on_progress: &mut impl FnMut(ProgressUpdate),
) -> Result<DownloadCleanup, String> {
    check_cancel(cancel)?;
    let directory = std::env::temp_dir().join("UmayMarket");
    fs::create_dir_all(&directory).map_err(|err| format!("İndirme klasörü açılamadı: {err}"))?;
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let file_name = format!("umay-{}-{stamp}.exe", std::process::id());
    let path = directory.join(file_name);
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
        .map_err(|err| format!("İndirme dosyası oluşturulamadı: {err}"))?;
    let cleanup = DownloadCleanup(path);
    let response = ureq::get(&release.url)
        .set("User-Agent", "UmayMarket/1.1")
        .timeout(Duration::from_secs(30))
        .call()
        .map_err(|err| format!("GitHub dosyası indirilemedi: {err}"))?;
    let mut input = response.into_reader();
    let mut hasher = Sha256::new();
    let mut buffer = [0_u8; 64 * 1024];
    let mut received = 0_u64;
    let mut last = Instant::now();
    let mut previous_bytes = 0;
    loop {
        check_cancel(cancel)?;
        let count = input
            .read(&mut buffer)
            .map_err(|err| format!("GitHub indirmesi kesildi: {err}"))?;
        if count == 0 {
            break;
        }
        hasher.update(&buffer[..count]);
        file.write_all(&buffer[..count])
            .map_err(|err| format!("İndirme diske yazılamadı: {err}"))?;
        received += count as u64;
        if release.size > 0 && received > release.size {
            return Err("Dosya bildirilen boyuttan büyük; indirme durduruldu.".into());
        }
        if last.elapsed() >= Duration::from_millis(300) {
            let elapsed = last.elapsed().as_secs_f64();
            on_progress(ProgressUpdate {
                stage: "GitHub'dan indiriliyor...".into(),
                percent: (release.size > 0)
                    .then(|| ((received as f64 / release.size as f64) * 100.0).min(100.0) as u8),
                transfer: Some(if release.size > 0 {
                    format!("{:.1} / {:.1} MB", received as f64 / 1e6, release.size as f64 / 1e6)
                } else {
                    format!("{:.1} MB", received as f64 / 1e6)
                }),
                speed_bps: Some(((received - previous_bytes) as f64 / elapsed) as u64),
            });
            previous_bytes = received;
            last = Instant::now();
        }
    }
    file.flush().map_err(|err| format!("İndirilen dosya kaydedilemedi: {err}"))?;
    if release.size > 0 && received != release.size {
        return Err("İndirilen kurulum dosyasının boyutu eksik.".into());
    }
    check_cancel(cancel)?;
    on_progress(ProgressUpdate {
        stage: "Dosya SHA-256 ile doğrulanıyor...".into(),
        percent: Some(100),
        transfer: None,
        speed_bps: None,
    });
    if format!("{:x}", hasher.finalize()) != release.sha256 {
        return Err("Kurulum dosyasının SHA-256 doğrulaması başarısız oldu.".into());
    }
    Ok(cleanup)
}

pub fn execute(
    spec: &Spec,
    operation: &Operation,
    cancel: &AtomicBool,
    mut on_progress: impl FnMut(ProgressUpdate),
) -> Result<(), String> {
    check_cancel(cancel)?;
    #[cfg(windows)]
    if operation.action == Action::Uninstall {
        let path = uninstall_exe(spec)?;
        run_installer(&path, cancel, "Umay uygulaması kaldırılıyor...", &mut on_progress)?;
        if installed_versions().contains_key(&id(spec).to_lowercase()) {
            return Err("Windows kaldırma kaydı hâlâ mevcut; kaldırma doğrulanamadı.".into());
        }
        return Ok(());
    }
    #[cfg(not(windows))]
    if operation.action == Action::Uninstall {
        return Err("GitHub kurulumu yalnızca Windows'ta destekleniyor.".into());
    }
    on_progress(ProgressUpdate {
        stage: "GitHub'daki en yeni sürüm kontrol ediliyor...".into(),
        percent: None,
        transfer: None,
        speed_bps: None,
    });
    let release = fetch_release(spec)?;
    if operation.action == Action::Upgrade {
        let installed = installed_versions();
        let current = installed
            .get(&id(spec).to_lowercase())
            .ok_or("Yüklü sürüm bulunamadı; önce uygulamayı kurun.")?;
        if !newer(&release.version, &current.version) {
            return Err("Zaten en güncel sürüm yüklü.".into());
        }
    }
    let file = download(&release, cancel, &mut on_progress)?;
    #[cfg(windows)]
    {
        run_installer(&file.0, cancel, "Umay kurulumu çalışıyor...", &mut on_progress)?;
        let installed = installed_versions();
        let Some(current) = installed.get(&id(spec).to_lowercase()) else {
            return Err("Kurulum tamamlandı ancak Windows kurulumu doğrulanamadı.".into());
        };
        if version_numbers(&release.version) != version_numbers(&current.version) {
            return Err(format!(
                "Kurulum sonrası sürüm uyuşmadı (GitHub: {}, Windows: {}).",
                release.version, current.version
            ));
        }
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = file;
        Err("GitHub uygulamaları yalnızca Windows'ta kurulabilir.".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_versions_without_false_upgrades() {
        assert!(newer("v0.2.3", "0.2.2"));
        assert!(newer("v1.0.0", "0.99.9"));
        assert!(!newer("v0.1.1", "0.1.1"));
        assert!(!newer("v0.1.0", "0.2.0"));
        assert!(!newer("latest", "0.1.0"));
    }

    #[test]
    fn recognizes_inno_versioned_names_without_matching_unrelated_apps() {
        assert!(display_name_matches("Umay Hesap Makinesi 0.1.1 sürümü", "Umay Hesap Makinesi", "0.1.1"));
        assert!(display_name_matches("Performans 0.2.3 sürümü", "Performans", "0.2.3"));
        assert!(display_name_matches("Umay Dock 0.2.40 sürümü", "Umay Dock", "0.2.40"));
        assert!(display_name_matches("Umay Dock", "Umay Dock", "0.2.40"));
        assert!(!display_name_matches("Umay Dock Beta 0.2.40", "Umay Dock", "0.2.40"));
        assert!(!display_name_matches("Umay Dock 0.2.41 sürümü", "Umay Dock", "0.2.40"));
        assert!(!display_name_matches("Performans Monitor 0.2.3", "Performans", "0.2.3"));
    }

    #[test]
    fn dock_and_winss_are_catalogued_but_winss_is_not_a_separate_release() {
        let dock = APPS.iter().find(|spec| is_dock(spec)).unwrap();
        assert_eq!(id(dock), "github:uurcanfdn1/umay-dock");
        assert!(catalog_entries().iter().any(|app| app.id == WINSS_ID));
        assert!(spec_for_id(WINSS_ID).is_none());
    }

    #[test]
    fn only_trusted_setup_downloads_are_accepted() {
        let spec = &APPS[0];
        let json = serde_json::json!({
            "tag_name": "v0.1.1",
            "assets": [
                {"name":"Umay-Hesap-Makinesi.exe", "browser_download_url":"https://bad.example/app.exe"},
                {"name":"Umay-Hesap-Makinesi-Setup.exe", "size":2000,
                 "browser_download_url":"https://github.com/uurcanfdn1/umay-hesap-makinesi/releases/download/v0.1.1/setup.exe",
                 "digest":format!("sha256:{}", "a".repeat(64))}
            ]
        });
        let release = parse_release(spec, &json).unwrap();
        assert!(installer_name(&release.file_name));
        assert_eq!(release.size, 2000);
        let mut malicious = json.clone();
        malicious["assets"][1]["browser_download_url"] = serde_json::json!("https://other.example/setup.exe");
        assert!(parse_release(spec, &malicious).is_err());
    }
}
