//! Umay Market self-updates. Verified GitHub Release Setup executables are
//! installed after the running Market exits; older portable releases remain
//! supported for compatibility.
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const OWNER: &str = "uurcanfdn1";
const REPO: &str = "umay-app-store";
const MAX_DOWNLOAD: u64 = 250 * 1024 * 1024;
pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");
const HELPER_ARG: &str = "--umay-market-apply-update";

#[derive(Debug, Clone)]
pub struct Release {
    pub version: String,
    pub url: String,
    pub sha256: String,
    pub size: u64,
    pub installer: bool,
}

pub fn newer(version: &str) -> bool {
    crate::github_apps::newer(version, CURRENT_VERSION)
}

fn allowed_version(tag: &str) -> bool {
    let bare = tag.strip_prefix(['v', 'V']).unwrap_or(tag);
    let parts: Vec<_> = bare.split('.').collect();
    parts.len() == 3
        && parts.iter().all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()))
}

fn allowed_asset(name: &str, version: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower == "umay-market.exe"
        || lower == "umay market.exe"
        || lower == format!("umay-market-v{}.exe", version.trim_start_matches(['v', 'V']))
        || lower == format!("umay-market-v{}-setup.exe", version.trim_start_matches(['v', 'V']))
}

fn is_setup_asset(name: &str, version: &str) -> bool {
    name.eq_ignore_ascii_case(&format!(
        "Umay-Market-v{}-Setup.exe", version.trim_start_matches(['v', 'V'])
    ))
}

fn parse_release(json: &Value) -> Result<Release, String> {
    let tag = json["tag_name"].as_str().ok_or("GitHub sürüm etiketi yok.")?;
    if !allowed_version(tag) {
        return Err("Sürüm etiketi v0.1.2 biçiminde olmalı.".into());
    }
    if json["draft"].as_bool() == Some(true) || json["prerelease"].as_bool() == Some(true) {
        return Err("Kararlı bir Market sürümü henüz yayınlanmamış.".into());
    }
    let assets = json["assets"].as_array().ok_or("GitHub dosya listesi yok.")?;
    // Prefer the installer when both historical portable and Setup assets exist.
    let asset = assets.iter().find(|asset| {
        asset["name"].as_str().is_some_and(|name| is_setup_asset(name, tag))
    }).or_else(|| assets.iter().find(|asset| {
        asset["name"].as_str().is_some_and(|name| allowed_asset(name, tag))
    })).ok_or("Release içinde resmi Umay Market Setup veya EXE bulunamadı.")?;
    let name = asset["name"].as_str().unwrap();
    let url = asset["browser_download_url"].as_str().ok_or("İndirme adresi yok.")?;
    // Exact match prevents unrelated hosts, URL parameters and path traversal.
    let expected = format!("https://github.com/{OWNER}/{REPO}/releases/download/{tag}/{name}");
    if url != expected {
        return Err("İndirme adresi resmi Market deposuyla eşleşmiyor.".into());
    }
    let size = asset["size"].as_u64().unwrap_or(0);
    if size == 0 || size > MAX_DOWNLOAD {
        return Err("Güncelleme dosyasının boyutu geçersiz.".into());
    }
    let digest = asset["digest"].as_str().unwrap_or("");
    let sha256 = digest.strip_prefix("sha256:").unwrap_or("");
    if sha256.len() != 64 || !sha256.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("GitHub Release dosyasında SHA-256 doğrulaması bulunmuyor.".into());
    }
    Ok(Release {
        version: tag.to_owned(),
        url: url.to_owned(),
        sha256: sha256.to_ascii_lowercase(),
        size,
        installer: is_setup_asset(name, tag),
    })
}

pub fn check() -> Result<Release, String> {
    let url = format!("https://api.github.com/repos/{OWNER}/{REPO}/releases/latest");
    let response = ureq::get(&url)
        .set("User-Agent", "UmayMarket-SelfUpdater")
        .set("Accept", "application/vnd.github+json")
        .timeout(Duration::from_secs(15))
        .call()
        .map_err(|error| match error {
            ureq::Error::Status(403, response)
                if response.header("X-RateLimit-Remaining") == Some("0") => {
                    "GitHub API saatlik sorgu limiti dolu; Market sürümü daha sonra tekrar kontrol edilebilir.".into()
                }
            ureq::Error::Status(404, _) => {
                "Umay Market GitHub deposu veya yayınlanmış Release henüz yok.".into()
            }
            _ => format!("GitHub sürümü kontrol edilemedi: {error}"),
        })?;
    let json: Value = response.into_json()
        .map_err(|error| format!("GitHub sürüm bilgisi okunamadı: {error}"))?;
    parse_release(&json)
}

fn file_hash(path: &Path) -> Result<String, String> {
    let mut input = File::open(path).map_err(|e| format!("Dosya açılamadı: {e}"))?;
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 65536];
    loop {
        let n = input.read(&mut buffer).map_err(|e| format!("Dosya okunamadı: {e}"))?;
        if n == 0 { break; }
        hasher.update(&buffer[..n]);
    }
    Ok(format!("{:x}", hasher.finalize()))
}

fn verified_file(path: &Path, hash: &str) -> Result<(), String> {
    if file_hash(path)? == hash.to_ascii_lowercase() {
        Ok(())
    } else {
        Err("İndirilen Market EXE'sinin SHA-256 doğrulaması başarısız.".into())
    }
}

fn stage_directory() -> Result<PathBuf, String> {
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH)
        .unwrap_or_default().as_nanos();
    let directory = std::env::temp_dir().join(format!(
        "UmayMarketUpdate-{}-{nonce}", std::process::id()
    ));
    fs::create_dir(&directory).map_err(|e| format!("Güncelleme klasörü açılamadı: {e}"))?;
    Ok(directory)
}

#[cfg(windows)]
pub fn prepare(release: &Release, mut progress: impl FnMut(String)) -> Result<(), String> {
    if !newer(&release.version) {
        return Err("Bu sürüm zaten güncel; eski sürüme dönülmeyecek.".into());
    }
    let target = std::env::current_exe()
        .map_err(|e| format!("Market uygulama konumu bulunamadı: {e}"))?;
    if !is_market_exe(&target) {
        return Err("Market dosyasının adı tanınmıyor. Resmi Umay-Market-vX.Y.Z.exe veya Umay Market.exe adını kullanın.".into());
    }
    let directory = stage_directory()?;
    let result = (|| {
        let staged = directory.join(if release.installer {
            "new-market-setup.exe"
        } else {
            "new-market.exe"
        });
        let helper = directory.join("UmayMarketUpdater.exe");
        progress("GitHub'dan yeni Market sürümü indiriliyor...".into());
        let response = ureq::get(&release.url)
            .set("User-Agent", "UmayMarket-SelfUpdater")
            .timeout(Duration::from_secs(45))
            .call()
            .map_err(|e| format!("Market güncellemesi indirilemedi: {e}"))?;
        let mut stream = response.into_reader();
        let mut output = File::create(&staged)
            .map_err(|e| format!("Güncelleme dosyası oluşturulamadı: {e}"))?;
        let mut received = 0u64;
        let mut buffer = [0u8; 65536];
        loop {
            let n = stream.read(&mut buffer)
                .map_err(|e| format!("Market indirmesi kesildi: {e}"))?;
            if n == 0 { break; }
            received += n as u64;
            if received > release.size || received > MAX_DOWNLOAD {
                return Err("Güncelleme dosyası beklenen boyutu aştı.".into());
            }
            output.write_all(&buffer[..n])
                .map_err(|e| format!("Market güncellemesi yazılamadı: {e}"))?;
        }
        output.flush().map_err(|e| format!("Market indirmesi kaydedilemedi: {e}"))?;
        drop(output);
        if received != release.size {
            return Err("Market indirmesi eksik tamamlandı.".into());
        }
        progress("Yeni Market dosyası SHA-256 ile doğrulanıyor...".into());
        verified_file(&staged, &release.sha256)?;
        // The helper is a temporary copy of the running application. It can
        // replace the original file after the original application exits.
        fs::copy(&target, &helper)
            .map_err(|e| format!("Güncelleme yardımcısı oluşturulamadı: {e}"))?;
        progress("Market kapatılıp güncellenecek ve yeniden açılacak...".into());
        std::process::Command::new(&helper)
            .arg(HELPER_ARG)
            .arg(std::process::id().to_string())
            .arg(&staged)
            .arg(&target)
            .arg(&release.sha256)
            .current_dir(target.parent().ok_or("Market klasörü bulunamadı.")?)
            .spawn()
            .map_err(|e| format!("Güncelleme yardımcısı başlatılamadı: {e}"))?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_dir_all(&directory);
    }
    result
}

#[cfg(not(windows))]
pub fn prepare(_release: &Release, _progress: impl FnMut(String)) -> Result<(), String> {
    Err("Market kendini yalnızca Windows üzerinde güncelleyebilir.".into())
}

fn is_market_exe(path: &Path) -> bool {
    let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
        return false;
    };
    let lower = name.to_ascii_lowercase();
    let Some(stem) = lower.strip_suffix(".exe") else {
        return false;
    };
    // Browsers append " (1)", " (2)", etc. when a file is downloaded again.
    // Recognize official release names even when they have that suffix.
    let stem = if let Some(without_closing) = stem.strip_suffix(')') {
        let Some((base, duplicate)) = without_closing.rsplit_once(" (") else {
            return false;
        };
        if duplicate.is_empty() || duplicate.len() > 3
            || !duplicate.bytes().all(|c| c.is_ascii_digit())
            || duplicate.bytes().all(|c| c == b'0')
        {
            return false;
        }
        base
    } else {
        stem
    };
    stem == "umay market"
        || stem == "umay-market"
        || stem.strip_prefix("umay-market-v").is_some_and(allowed_version)
}

/// Called before creating any GUI windows. Only the temporary helper receives
/// this argument; the normal application never runs this replacement logic.
pub fn handle_helper_args() -> Option<i32> {
    let args: Vec<_> = std::env::args_os().collect();
    if args.get(1).and_then(|x| x.to_str()) != Some(HELPER_ARG) {
        return None;
    }
    #[cfg(windows)]
    {
        let status = if args.len() == 6 {
            apply_helper(
                args[2].to_str().unwrap_or(""),
                PathBuf::from(&args[3]).as_path(),
                PathBuf::from(&args[4]).as_path(),
                args[5].to_str().unwrap_or(""),
            )
        } else {
            Err("Güncelleme yardımcısının parametreleri geçersiz.".into())
        };
        if let Err(error) = status {
            let _ = fs::write(std::env::temp_dir().join("UmayMarket-update-error.txt"), error);
            return Some(1);
        }
        Some(0)
    }
    #[cfg(not(windows))]
    { Some(1) }
}

#[cfg(windows)]
fn apply_helper(parent_pid: &str, staged: &Path, target: &Path, sha256: &str) -> Result<(), String> {
    let pid: u32 = parent_pid.parse().map_err(|_| "Geçersiz ana süreç kimliği.")?;
    let staged_name = staged.file_name().and_then(|n| n.to_str());
    if !is_market_exe(target)
        || !matches!(staged_name, Some("new-market.exe" | "new-market-setup.exe"))
    {
        return Err("Güncelleme hedefi geçersiz.".into());
    }
    let helper = std::env::current_exe().map_err(|e| e.to_string())?;
    if staged.parent() != helper.parent() {
        return Err("Güncelleme kaynağı geçersiz.".into());
    }
    verified_file(staged, sha256)?;
    if staged_name == Some("new-market-setup.exe") {
        return apply_setup_helper(pid, staged);
    }
    let base = target.parent().ok_or("Market klasörü bulunamadı.")?;
    let pid = std::process::id();
    let replacement = base.join(format!("UmayMarket-{pid}.new.exe"));
    let backup = base.join(format!("UmayMarket-{pid}.backup.exe"));
    if replacement.exists() || backup.exists() {
        return Err("Güncelleme geçici dosyaları çakıştı.".into());
    }
    fs::copy(staged, &replacement).map_err(|e| format!("Market klasörü yazılamıyor: {e}"))?;
    if let Err(error) = verified_file(&replacement, sha256) {
        let _ = fs::remove_file(&replacement);
        return Err(error);
    }
    // Windows prevents renaming an executable while its process holds it.
    // Wait for the original process to quit, keeping it untouched on timeout.
    let mut renamed = false;
    for _ in 0..160 {
        if fs::rename(target, &backup).is_ok() {
            renamed = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    if !renamed {
        let _ = fs::remove_file(&replacement);
        return Err("Market kapatılamadığı için eski EXE korundu.".into());
    }
    if let Err(error) = fs::rename(&replacement, target) {
        let _ = fs::rename(&backup, target);
        return Err(format!("Market güncellemesi uygulanamadı: {error}"));
    }
    match std::process::Command::new(target).current_dir(base).spawn() {
        Ok(_) => {
            let _ = fs::remove_file(&backup);
            let _ = fs::remove_file(staged);
            Ok(())
        }
        Err(error) => {
            let _ = fs::remove_file(target);
            let _ = fs::rename(&backup, target);
            Err(format!("Yeni Market başlatılamadı; eski sürüm korundu: {error}"))
        }
    }
}

/// Install a verified Inno Setup package without replacing a running EXE.
/// The portable file (if any) remains untouched. The installed copy is then
/// opened from the fixed per-user installation directory.
#[cfg(windows)]
fn apply_setup_helper(parent_pid: u32, setup: &Path) -> Result<(), String> {
    use sysinfo::{Pid, ProcessesToUpdate, System};
    let parent = Pid::from_u32(parent_pid);
    let mut system = System::new();
    let mut stopped = false;
    for _ in 0..160 {
        system.refresh_processes(ProcessesToUpdate::Some(&[parent]), true);
        if system.process(parent).is_none() {
            stopped = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    if !stopped {
        return Err("Market kapatılmadığı için kurulum başlatılmadı.".into());
    }

    let status = std::process::Command::new(setup)
        .args(["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART", "/SP-"])
        .status()
        .map_err(|e| format!("Market Setup başlatılamadı: {e}"))?;
    if !status.success() {
        return Err(format!("Market Setup başarısız oldu: {status}"));
    }
    let local = std::env::var_os("LOCALAPPDATA")
        .ok_or("Windows kullanıcı kurulum klasörü bulunamadı.")?;
    let installed = PathBuf::from(local)
        .join("Programs").join("Umay").join("Market").join("Umay Market.exe");
    if !installed.is_file() {
        return Err("Setup tamamlandı ama kurulan Market dosyası bulunamadı.".into());
    }
    std::process::Command::new(&installed)
        .current_dir(installed.parent().ok_or("Market kurulum dizini yok.")?)
        .spawn()
        .map_err(|e| format!("Kurulan Market başlatılamadı: {e}"))?;
    let _ = fs::remove_file(setup);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> Value {
        serde_json::json!({
            "tag_name": "v0.1.2", "draft": false, "prerelease": false,
            "assets": [{
                "name": "Umay-Market-v0.1.2.exe",
                "size": 123456,
                "digest": format!("sha256:{}", "a".repeat(64)),
                "browser_download_url": "https://github.com/uurcanfdn1/umay-app-store/releases/download/v0.1.2/Umay-Market-v0.1.2.exe"
            }]
        })
    }
    #[test]
    fn accepts_only_expected_release_binary_and_sha256() {
        let valid = fixture();
        assert_eq!(parse_release(&valid).unwrap().version, "v0.1.2");
        assert!(!parse_release(&valid).unwrap().installer);
        let mut installer = valid.clone();
        installer["assets"][0]["name"] = "Umay-Market-v0.1.2-Setup.exe".into();
        installer["assets"][0]["browser_download_url"] = "https://github.com/uurcanfdn1/umay-app-store/releases/download/v0.1.2/Umay-Market-v0.1.2-Setup.exe".into();
        assert!(parse_release(&installer).unwrap().installer);
        let mut both = valid.clone();
        both["assets"].as_array_mut().unwrap().push(installer["assets"][0].clone());
        assert!(parse_release(&both).unwrap().installer);
        let mut bad = valid.clone();
        bad["assets"][0]["browser_download_url"] = "https://evil.example/app.exe".into();
        assert!(parse_release(&bad).is_err());
        bad = valid.clone();
        bad["assets"][0]["digest"] = "sha256:123".into();
        assert!(parse_release(&bad).is_err());
        bad = valid.clone();
        bad["assets"][0]["name"] = "Umay-Market-Setup.exe".into();
        assert!(parse_release(&bad).is_err());
        bad = valid.clone();
        bad["assets"][0]["size"] = 0.into();
        assert!(parse_release(&bad).is_err());
        bad = valid.clone();
        bad["prerelease"] = true.into();
        assert!(parse_release(&bad).is_err());
    }
    #[test]
    fn versions_and_target_names_are_restricted() {
        assert!(allowed_version("v1.2.3"));
        assert!(!allowed_version("v1.2.3/evil"));
        assert!(!allowed_version("latest"));
        assert!(is_market_exe(Path::new("D:/apps/Umay Market.exe")));
        assert!(is_market_exe(Path::new("D:/apps/umay-market.EXE")));
        assert!(is_market_exe(Path::new("D:/downloads/Umay-Market-v0.1.1.exe")));
        assert!(is_market_exe(Path::new("D:/downloads/Umay-Market-v0.1.3 (2).exe")));
        assert!(is_market_exe(Path::new("D:/downloads/Umay Market (1).exe")));
        assert!(!is_market_exe(Path::new("D:/apps/Umay-Market-v0.1.exe")));
        assert!(!is_market_exe(Path::new("D:/apps/Umay-Market-v0.1.1-hack.exe")));
        assert!(!is_market_exe(Path::new("D:/apps/Umay-Market-v0.1.1 (x).exe")));
        assert!(!is_market_exe(Path::new("D:/apps/Umay-Market-v0.1.1.exe.bak")));
        assert!(!is_market_exe(Path::new("D:/apps/Other.exe")));
    }
    #[test]
    fn file_checksum_is_checked_before_replacement() {
        let dir = stage_directory().unwrap();
        let p = dir.join("test.bin");
        fs::write(&p, b"hello").unwrap();
        assert!(verified_file(&p, "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824").is_ok());
        assert!(verified_file(&p, &"a".repeat(64)).is_err());
        fs::remove_dir_all(dir).unwrap();
    }
}
