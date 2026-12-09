//! Public Umay GitHub releases: discovery, version checks and Windows installers.
//! Only repositories listed below are trusted; URLs and hashes come from their
//! GitHub Releases API, never from arbitrary search results or repository code.

use crate::catalog::{AppInfo, Category};
use crate::winget::{Action, Operation, PackageRow, ProgressUpdate, CANCELLED_MESSAGE};
use serde_json::Value;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fs::{self, OpenOptions};
use std::io::{Read, Write};
use std::path::PathBuf;
#[cfg(windows)]
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const UMAY_OWNER: &str = "uurcanfdn1";
const CACHE_TTL_SECS: u64 = 15 * 60;
const REFRESH_COOLDOWN_SECS: u64 = 30;
const COOLDOWN_NOTICE: &str = "GitHub sürümleri son 30 saniyede denetlendi. Yeni bir sürüm yayınladıysanız kısa süre sonra yeniden kontrol edin.";
const RATE_LIMIT_NOTICE: &str = "GitHub saatlik sürüm sorgulama sınırına ulaştı. Önceden doğrulanmış sürümler kullanılabilir; yeni sorgu sınır sıfırlanınca yapılacak.";
const ACCESS_NOTICE: &str = "GitHub sürüm bilgilerine şu anda erişilemiyor. Kayıtlı sürümler korunuyor; daha sonra yeniden deneyin.";

pub struct Spec {
    pub owner: &'static str,
    pub repo: &'static str,
    pub name: &'static str,
    pub summary: &'static str,
    pub registry_name: &'static str,
    pub registry_id: &'static str,
    pub accent: u32,
}

pub const APPS: &[Spec] = &[
    Spec {
        owner: UMAY_OWNER,
        repo: "umay-hesap-makinesi",
        name: "Hesap Makinesi",
        summary: "Standart ve bilimsel hesaplamalar için modern hesap makinesi.",
        registry_name: "Hesap Makinesi",
        registry_id: "{5F0D65F1-7A59-4D13-BC35-A8221B9DAA72}",
        accent: 0x387bea,
    },
    Spec {
        owner: UMAY_OWNER,
        repo: "umay-hizli-komut-paleti",
        name: "Hızlı Komut Paleti",
        summary: "Uygulamaları ve komutları klavyeden hızla açın.",
        registry_name: "Hızlı Komut Paleti",
        registry_id: "{0D243D07-6E61-48B3-9F92-202A76D3FBA5}",
        accent: 0x9775df,
    },
    Spec {
        owner: UMAY_OWNER,
        repo: "umay-not-defteri",
        name: "Not Defteri",
        summary: "Hızlı ve sade bir Windows metin düzenleyicisi.",
        registry_name: "Not Defteri",
        registry_id: "{E32A5B70-BC5D-4B65-AB89-8E79FD24B126}",
        accent: 0x41aa91,
    },
    Spec {
        owner: UMAY_OWNER,
        repo: "umay-paint",
        name: "Paint",
        summary: "Çizim ve resim düzenleme uygulaması.",
        registry_name: "Paint",
        registry_id: "{AE836F25-8B49-407F-A24B-5F2917C8C8A2}",
        accent: 0xf28d6d,
    },
    Spec {
        owner: UMAY_OWNER,
        repo: "performans-gosterge-araci",
        name: "Performans",
        summary: "CPU, GPU ve bellek kullanımını canlı takip edin.",
        registry_name: "Performans",
        registry_id: "{96B9670E-B175-4864-B6D5-2A6CA6363143}",
        accent: 0x30b9c7,
    },
    Spec {
        owner: UMAY_OWNER,
        repo: "umay-dock",
        name: "Umay Dock",
        summary: "Windows için özelleştirilebilir dock; Hızlı Komut Paleti ve WinSS içerir.",
        registry_name: "Umay Dock",
        registry_id: "",
        accent: 0x35b8cb,
    },
    Spec {
        owner: UMAY_OWNER,
        repo: "umay-ekran-alinti-araci",
        name: "Ekran Alıntı Aracı",
        summary: "Bağımsız ekran alıntısı; Umay Dock içinde de bulunur.",
        registry_name: "Ekran Alıntı Aracı",
        registry_id: "",
        accent: 0x35b8cb,
    },
    Spec {
        owner: "Farketmezzz",
        repo: "BedikOcr-releases",
        name: "BedikOcr",
        summary: "Oyun altyazılarını ve Webtoon metinlerini ekrandan okuyup Türkçeye çevirir.",
        registry_name: "BedikOcr",
        registry_id: "",
        accent: 0x6379ca,
    },
];

pub const WINSS_ID: &str = "bundled:umay-dock/winss";
pub const DOCK_REPO: &str = "umay-dock";
pub const WINSS_REPO: &str = "umay-ekran-alinti-araci";
pub const BEDIK_REPO: &str = "BedikOcr-releases";

fn is_bedik(spec: &Spec) -> bool {
    spec.owner == "Farketmezzz" && spec.repo == BEDIK_REPO
}

pub fn is_winss(id: &str) -> bool {
    id.eq_ignore_ascii_case(WINSS_ID)
}

pub fn is_dock(spec: &Spec) -> bool {
    spec.repo == DOCK_REPO
}

fn is_winss_spec(spec: &Spec) -> bool {
    spec.repo == WINSS_REPO
}

pub fn id(spec: &Spec) -> String {
    if is_winss_spec(spec) {
        // Preserve the installed user's existing catalog/favourite/icon ID.
        WINSS_ID.to_owned()
    } else {
        format!("github:{}/{}", spec.owner, spec.repo)
    }
}

pub fn spec_for_id(app_id: &str) -> Option<&'static Spec> {
    APPS.iter().find(|spec| id(spec).eq_ignore_ascii_case(app_id))
}

pub fn catalog_entries() -> Vec<AppInfo> {
    let entries: Vec<_> = APPS.iter()
        .map(|spec| {
            let mut app = AppInfo::new(
                &id(spec),
                spec.name,
                if spec.owner == UMAY_OWNER { "Umay • GitHub Releases" } else { "Farketmezzz • GitHub Releases" },
                spec.summary,
                Category::Umay,
                spec.accent,
            );
            app.description = format!(
                "{} GitHub hesabında yayınlanan {} uygulaması. {} Market, GitHub'daki yayınlanmış Windows kurulumlarını doğrulayarak indirir; yeni sürümleri bu sayfadan yükleyebilirsiniz.",
                spec.owner, spec.name, spec.summary
            );
            if is_winss_spec(spec) {
                app.description = "WinSS, Umay Dock içinde de bulunan bağımsız ekran alıntısı aracıdır. Dock yüklüyse Market aracı yüklü gösterir; Dock olmadan da WinSS GitHub Release kurulumu kullanılabilir.".into();
            }
            app
        })
        .collect();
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
    let Some(rest) = suffix.strip_prefix(version)
        .or_else(|| suffix.strip_prefix('v').and_then(|s| s.strip_prefix(version)))
        .or_else(|| suffix.strip_prefix('V').and_then(|s| s.strip_prefix(version))) else {
        return false;
    };
    !version.is_empty() && (rest.is_empty() || rest.trim().eq_ignore_ascii_case("sürümü"))
}

// New installers use the short display names, but existing installations
// must still be recognized until the user upgrades them.
fn matches_registered_name(spec: &Spec, display: &str, version: &str) -> bool {
    if display_name_matches(display, spec.registry_name, version) {
        return true;
    }
    if is_bedik(spec) {
        return display_name_matches(display, "Bedik OCR", version);
    }
    let legacy = match spec.repo {
        "umay-hesap-makinesi" => "Umay Hesap Makinesi",
        "umay-hizli-komut-paleti" => "Umay Hızlı Komut Paleti",
        "umay-not-defteri" => "Umay Not Defteri",
        "umay-paint" => "Umay Paint",
        WINSS_REPO => "WinSS",
        _ => return false,
    };
    display_name_matches(display, legacy, version)
        || (is_winss_spec(spec)
            && display_name_matches(display, "Umay Ekran Alıntısı (WinSS)", version))
}

#[derive(Clone, Debug)]
pub struct Release {
    pub version: String,
    pub file_name: String,
    pub url: String,
    pub sha256: String,
    pub size: u64,
}

fn installer_name(spec: &Spec, name: &str) -> bool {
    if is_bedik(spec) {
        // This repository publishes its Windows installer with a platform
        // suffix, not the '*Setup.exe' pattern used by the Umay projects.
        return name == "BedikOcr-Setup-windows-x64.exe";
    }
    name.to_ascii_lowercase().ends_with("setup.exe")
}

fn valid_download_url(spec: &Spec, url: &str) -> bool {
    // The download address must match the validated repository, release tag
    // and asset name exactly; a prefix alone admits unrelated path suffixes.
    let prefix = format!("https://github.com/{}/{}/releases/download/", spec.owner, spec.repo);
    url.starts_with(&prefix) && !url[prefix.len()..].contains('?') && !url[prefix.len()..].contains('#')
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
        .find(|asset| asset["name"].as_str().is_some_and(|name| installer_name(spec, name)))
        .ok_or("Bu sürümde Windows Setup.exe kurulum dosyası yayınlanmamış.")?;
    let file_name = asset["name"].as_str().unwrap();
    let url = asset["browser_download_url"]
        .as_str()
        .ok_or("Kurulum dosyasının indirme adresi yok.")?;
    if !valid_download_url(spec, url) {
        return Err("GitHub indirme adresi beklenen depoya ait değil.".into());
    }
    if url != format!(
        "https://github.com/{}/{}/releases/download/{version}/{file_name}",
        spec.owner, spec.repo
    ) {
        return Err("GitHub kurulum adresi sürüm ve dosya adıyla eşleşmiyor.".into());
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

#[derive(Clone)]
struct CachedRelease {
    release: Release,
    fetched_at: u64,
    etag: Option<String>,
}

#[derive(Default)]
struct ReleaseCache {
    entries: HashMap<String, CachedRelease>,
    blocked_until: u64,
    last_refresh_attempt: u64,
}

fn now_secs() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs()
}

fn cache_path() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA")
        .or_else(|| std::env::var_os("APPDATA"))
        .map(|root| PathBuf::from(root).join("UmayMarket").join("github-releases.json"))
}

fn release_json(release: &Release) -> Value {
    json!({"tag_name": release.version, "assets": [{
        "name": release.file_name, "browser_download_url": release.url,
        "digest": format!("sha256:{}", release.sha256), "size": release.size
    }]})
}

fn decode_cache(json: &Value) -> ReleaseCache {
    let mut state = ReleaseCache {
        blocked_until: json["blocked_until"].as_u64().unwrap_or(0),
        last_refresh_attempt: json["last_refresh_attempt"].as_u64().unwrap_or(0),
        ..Default::default()
    };
    for spec in APPS {
        let item = &json["entries"][spec.repo];
        if let Ok(release) = parse_release(spec, &item["release"]) {
            let etag = item["etag"].as_str().filter(|s| s.len() < 256).map(str::to_owned);
            state.entries.insert(spec.repo.into(), CachedRelease {
                release, fetched_at: item["fetched_at"].as_u64().unwrap_or(0), etag,
            });
        }
    }
    state
}

fn encode_cache(state: &ReleaseCache) -> Value {
    let mut entries = serde_json::Map::new();
    for spec in APPS {
        if let Some(item) = state.entries.get(spec.repo) {
            entries.insert(spec.repo.into(), json!({
                "release": release_json(&item.release),
                "fetched_at": item.fetched_at, "etag": item.etag,
            }));
        }
    }
    json!({"format":1,"entries":entries,"blocked_until":state.blocked_until,
        "last_refresh_attempt":state.last_refresh_attempt})
}

fn built_in_cache() -> ReleaseCache {
    // A small, authenticated GitHub Release snapshot allows first installation
    // even if the user's anonymous API quota is already exhausted. Entries
    // are subjected to the same repository/URL/SHA-256 checks as live data.
    serde_json::from_str::<Value>(include_str!("../assets/github_release_fallback.json"))
        .map(|json| decode_cache(&json)).unwrap_or_default()
}

fn merge_cached_releases(seeded: &mut ReleaseCache, persisted: ReleaseCache) {
    // A persisted entry can be older than a newer snapshot bundled with a
    // Market update. Keep whichever validated release has the higher version.
    for (repo, item) in persisted.entries {
        let snapshot_is_newer = seeded.entries.get(&repo)
            .is_some_and(|built_in| newer(&built_in.release.version, &item.release.version));
        if !snapshot_is_newer {
            seeded.entries.insert(repo, item);
        }
    }
    seeded.blocked_until = persisted.blocked_until;
    seeded.last_refresh_attempt = persisted.last_refresh_attempt;
}

fn read_cache() -> ReleaseCache {
    let mut seeded = built_in_cache();
    let Some(path) = cache_path() else { return seeded; };
    if fs::metadata(&path).map_or(true, |m| m.len() > 1024 * 1024) {
        return seeded;
    }
    let Ok(bytes) = fs::read(&path) else { return seeded; };
    let Ok(json) = serde_json::from_slice::<Value>(&bytes) else { return seeded; };
    merge_cached_releases(&mut seeded, decode_cache(&json));
    seeded
}

fn save_cache(state: &ReleaseCache) {
    let Some(path) = cache_path() else { return; };
    let Some(parent) = path.parent() else { return; };
    if fs::create_dir_all(parent).is_err() { return; }
    let temporary = path.with_extension(format!("{}.tmp", std::process::id()));
    if fs::write(&temporary, encode_cache(state).to_string()).is_ok() {
        // Windows rename does not replace an existing destination. Keep the
        // previous completed cache until the new version is in place.
        let backup = path.with_extension(format!("{}.bak", std::process::id()));
        if path.exists() {
            let _ = fs::remove_file(&backup);
            if fs::rename(&path, &backup).is_err() {
                let _ = fs::remove_file(&temporary);
                return;
            }
        }
        if fs::rename(&temporary, &path).is_ok() {
            let _ = fs::remove_file(&backup);
        } else {
            let _ = fs::rename(&backup, &path);
            let _ = fs::remove_file(&temporary);
        }
    }
}

fn cache() -> &'static Mutex<ReleaseCache> {
    static CACHE: OnceLock<Mutex<ReleaseCache>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(read_cache()))
}

fn rate_limit_until(status: u16, remaining: Option<u64>, reset: Option<u64>,
    retry_after: Option<u64>, body: &str, now: u64) -> Option<u64> {
    let limited = status == 429 || (status == 403 &&
        (remaining == Some(0) || body.to_ascii_lowercase().contains("rate limit")));
    if limited || (remaining == Some(0) && reset.is_some()) {
        Some(reset.filter(|&t| t > now).unwrap_or(now.saturating_add(
            retry_after.unwrap_or(300).max(60))))
    } else { None }
}

enum FetchOutcome {
    Updated(Release, Option<String>, Option<u64>),
    Unchanged(Option<String>, Option<u64>),
}

struct FetchFailure {
    message: String,
    blocked_until: Option<u64>,
}

fn fetch_remote(spec: &Spec, etag: Option<&str>, now: u64) -> Result<FetchOutcome, FetchFailure> {
    let url = format!("https://api.github.com/repos/{}/{}/releases/latest", spec.owner, spec.repo);
    let mut request = ureq::get(&url)
        .set("User-Agent", "UmayMarket/1.2")
        .set("Accept", "application/vnd.github+json")
        .timeout(Duration::from_secs(12));
    if let Some(etag) = etag { request = request.set("If-None-Match", etag); }
    let response = match request.call() {
        Ok(response) => response,
        Err(ureq::Error::Status(304, response)) => response,
        Err(ureq::Error::Status(status, response)) => {
            let remaining = response.header("X-RateLimit-Remaining").and_then(|s| s.parse().ok());
            let reset = response.header("X-RateLimit-Reset").and_then(|s| s.parse().ok());
            let retry = response.header("Retry-After").and_then(|s| s.parse().ok());
            let mut body = String::new();
            let _ = response.into_reader().take(8192).read_to_string(&mut body);
            let blocked_until = rate_limit_until(status, remaining, reset, retry, &body, now);
            let message = if blocked_until.is_some() { RATE_LIMIT_NOTICE.into() }
                else if status == 404 { "Bu uygulamanın yayınlanmış GitHub Release sürümü bulunamadı.".into() }
                else { ACCESS_NOTICE.into() };
            return Err(FetchFailure { message, blocked_until });
        }
        Err(_) => return Err(FetchFailure { message: ACCESS_NOTICE.into(), blocked_until: None }),
    };
    let remaining = response.header("X-RateLimit-Remaining").and_then(|s| s.parse().ok());
    let reset = response.header("X-RateLimit-Reset").and_then(|s| s.parse().ok());
    let blocked_until = rate_limit_until(response.status(), remaining, reset, None, "", now);
    let new_etag = response.header("ETag").filter(|s| s.len() < 256).map(str::to_owned);
    if response.status() == 304 {
        return Ok(FetchOutcome::Unchanged(new_etag, blocked_until));
    }
    let json: Value = response.into_json().map_err(|_| FetchFailure {
        message: "GitHub sürüm yanıtı okunamadı.".into(), blocked_until: None
    })?;
    let release = parse_release(spec, &json).map_err(|message| FetchFailure {
        message, blocked_until: None
    })?;
    Ok(FetchOutcome::Updated(release, new_etag, blocked_until))
}

fn refresh_one(state: &mut ReleaseCache, spec: &Spec, now: u64) -> Result<Release, String> {
    let saved = state.entries.get(spec.repo).cloned();
    let result = fetch_remote(spec, saved.as_ref().and_then(|c| c.etag.as_deref()), now);
    match result {
        Ok(FetchOutcome::Updated(release, etag, blocked)) => {
            state.entries.insert(spec.repo.into(), CachedRelease {
                release: release.clone(), fetched_at: now, etag,
            });
            if let Some(until) = blocked { state.blocked_until = until; }
            save_cache(state);
            Ok(release)
        }
        Ok(FetchOutcome::Unchanged(etag, blocked)) if saved.is_some() => {
            let mut cached = saved.unwrap();
            cached.fetched_at = now;
            cached.etag = etag.or(cached.etag);
            let release = cached.release.clone();
            state.entries.insert(spec.repo.into(), cached);
            if let Some(until) = blocked { state.blocked_until = until; }
            save_cache(state);
            Ok(release)
        }
        Ok(FetchOutcome::Unchanged(_, _)) => Err("GitHub önbelleği bulunamadı; tekrar sorgulayın.".into()),
        Err(err) => {
            if let Some(until) = err.blocked_until { state.blocked_until = until; }
            save_cache(state);
            Err(err.message)
        }
    }
}

/// A verified entry can be used for installing without another API request.
/// Download still checks the complete SHA-256 digest before running the EXE.
pub fn fetch_release(spec: &Spec) -> Result<Release, String> {
    let mut state = cache().lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some(item) = state.entries.get(spec.repo) { return Ok(item.release.clone()); }
    let now = now_secs();
    if state.blocked_until > now { return Err(RATE_LIMIT_NOTICE.into()); }
    refresh_one(&mut state, spec, now)
}

pub fn fetch_all(force: bool) -> (HashMap<String, Release>, HashMap<String, String>) {
    let mut state = cache().lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let now = now_secs();
    let mut errors = HashMap::new();
    let mut network_unavailable = false;
    let recently_checked = force && state.last_refresh_attempt != 0
        && now.saturating_sub(state.last_refresh_attempt) < REFRESH_COOLDOWN_SECS;
    // Startup's automatic refresh must not block a later manual refresh.
    if force && !recently_checked { state.last_refresh_attempt = now; save_cache(&state); }
    for spec in APPS {
        let key = id(spec).to_lowercase();
        let fresh = state.entries.get(spec.repo).is_some_and(|c|
            now.saturating_sub(c.fetched_at) < CACHE_TTL_SECS);
        if state.blocked_until > now {
            errors.insert(key, RATE_LIMIT_NOTICE.into());
            continue;
        }
        if recently_checked {
            errors.insert(key, COOLDOWN_NOTICE.into());
            continue;
        }
        if !force && fresh { continue; }
        if network_unavailable {
            errors.insert(key, ACCESS_NOTICE.into());
            continue;
        }
        if let Err(err) = refresh_one(&mut state, spec, now) {
            network_unavailable = err == ACCESS_NOTICE;
            errors.insert(key, err);
        }
    }
    // Return the last validated releases even when the latest fetch fails.
    let releases = APPS.iter().filter_map(|spec| {
        state.entries.get(spec.repo).map(|cached| (id(spec).to_lowercase(), cached.release.clone()))
    }).collect();
    (releases, errors)
}

pub fn error_summary(errors: &HashMap<String, String>) -> Option<String> {
    if errors.is_empty() { return None; }
    if errors.values().any(|value| value == RATE_LIMIT_NOTICE) {
        return Some(RATE_LIMIT_NOTICE.into());
    }
    if errors.values().any(|value| value == COOLDOWN_NOTICE) {
        return Some(COOLDOWN_NOTICE.into());
    }
    let missing = errors.values().filter(|v| v.contains("yayınlanmış GitHub Release")).count();
    if missing == errors.len() {
        Some(format!("{} uygulamanın GitHub Release sürümü henüz bulunamadı.", missing))
    } else {
        Some(format!("{} uygulamanın sürüm bilgisi geçici olarak alınamadı. Önceki başarılı bilgiler korundu.", errors.len()))
    }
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

fn same_version(first: &str, second: &str) -> bool {
    match (version_numbers(first), version_numbers(second)) {
        (Some(mut a), Some(mut b)) => {
            let count = a.len().max(b.len());
            a.resize(count, 0);
            b.resize(count, 0);
            a == b
        }
        _ => false,
    }
}

#[cfg(windows)]
fn uninstall_key(spec: &Spec) -> Option<winreg::RegKey> {
    use winreg::{enums::*, RegKey};
    if is_dock(spec) || is_winss_spec(spec) || is_bedik(spec) {
        return [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE].iter().find_map(|root| {
            let parent = RegKey::predef(*root)
                .open_subkey_with_flags(r"Software\Microsoft\Windows\CurrentVersion\Uninstall", KEY_READ).ok()?;
            parent.enum_keys().flatten().find_map(|name| {
                let key = parent.open_subkey_with_flags(&name, KEY_READ).ok()?;
                let display: String = key.get_value("DisplayName").ok()?;
                let version: String = key.get_value("DisplayVersion").ok()?;
                if matches_registered_name(spec, &display, &version) {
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
            if !matches_registered_name(spec, &display_name, &version) {
                return None;
            }
            // A removed installation can leave an Inno Setup uninstall entry
            // behind. Do not claim the EXE is installed when it is gone.
            if crate::orphans::is_broken_registry_entry(&key) {
                return None;
            }
            // A leftover uninstall entry alone cannot prove that a Dock is installed.
            if is_dock(spec) {
                let dir: String = key.get_value("InstallLocation").ok()?;
                let dir = PathBuf::from(dir);
                if !dir.join("Umay-Dock.exe").is_file()
                    || (version_numbers(&version).is_some_and(|v| v >= vec![0, 2, 40])
                        && !dir.join("kenar_tray_observer.dll").is_file())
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
    mark_dock_components(&mut installed);
    installed
}

// A Dock installation makes the embedded tools available, but must not
// overwrite a separately installed tool or invent independent uninstallers.
fn mark_dock_components(installed: &mut HashMap<String, PackageRow>) {
    let dock_id = format!("github:{UMAY_OWNER}/{DOCK_REPO}").to_lowercase();
    if !installed.contains_key(&dock_id) {
        return;
    }
    for repo in ["umay-hizli-komut-paleti", WINSS_REPO] {
        let spec = APPS.iter().find(|spec| spec.repo == repo).expect("bundled spec");
        let key = id(spec).to_lowercase();
        installed.entry(key.clone()).or_insert_with(|| PackageRow {
            id: id(spec),
            name: spec.name.to_owned(),
            version: "Dock içinde".into(),
            available: None,
        });
    }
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

// The upgrade may replace a running EXE or DLL. Inno Setup cannot reliably
// replace those files while a tray application or its helper process is alive.
// Scope shutdown to the registered installation directory. Dock is an explicit
// exception: users can run portable Dock previews while the registered Dock
// is updated, so every Umay-Dock.exe instance must exit to show the new build.
#[cfg(windows)]
fn installed_directory(spec: &Spec) -> Option<PathBuf> {
    let directory: String = uninstall_key(spec)?.get_value("InstallLocation").ok()?;
    let directory = fs::canonicalize(directory.trim().trim_matches('"')).ok()?;
    // A malformed registry location must not authorize stopping processes in
    // a shared Windows directory or at the drive root.
    if directory.parent().is_none() || directory.parent()?.parent().is_none() {
        return None;
    }
    Some(directory)
}

#[cfg(windows)]
fn belongs_to_install(executable: &std::path::Path, directory: &std::path::Path) -> bool {
    executable
        .parent()
        .and_then(|parent| fs::canonicalize(parent).ok())
        .is_some_and(|parent| parent.to_string_lossy().eq_ignore_ascii_case(&directory.to_string_lossy()))
}

#[cfg(windows)]
fn belongs_to_app(spec: &Spec, executable: &std::path::Path, directory: &std::path::Path) -> bool {
    belongs_to_install(executable, directory)
        || (is_dock(spec) && executable.file_name().is_some_and(|name|
            name.to_string_lossy().eq_ignore_ascii_case("Umay-Dock.exe")))
}

#[cfg(windows)]
fn running_processes_in(spec: &Spec, directory: &std::path::Path, system: &sysinfo::System) -> Vec<(sysinfo::Pid, PathBuf)> {
    system.processes().iter().filter_map(|(pid, process)| {
        if *pid == sysinfo::Pid::from_u32(std::process::id()) { return None; }
        let path = process.exe()?;
        // Inno's uninstaller and temporary setup helpers must never become
        // restart candidates.
        if path.file_name()?.to_string_lossy().to_ascii_lowercase().starts_with("unins") {
            return None;
        }
        belongs_to_app(spec, path, directory).then(|| (*pid, path.to_path_buf()))
    }).collect()
}

#[cfg(windows)]
struct StoppedApps {
    // Inno Setup updates the registered install, not a portable preview.
    resume_on_success: Vec<PathBuf>,
    resume_on_failure: Vec<PathBuf>,
}

#[cfg(windows)]
fn stop_running_app(
    spec: &Spec,
    cancel: &AtomicBool,
    on_progress: &mut impl FnMut(ProgressUpdate),
) -> Result<StoppedApps, String> {
    use std::os::windows::process::CommandExt;
    use sysinfo::{ProcessesToUpdate, System};

    let Some(directory) = installed_directory(spec) else {
        if is_bedik(spec) {
            // Third-party installers may omit InstallLocation. Never kill a
            // process using name alone; require the user to close it instead.
            let mut system = sysinfo::System::new();
            system.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
            let running = system.processes().values().any(|process| {
                process.name().to_string_lossy().eq_ignore_ascii_case("BedikOcr.exe")
            });
            if !running {
                return Ok(StoppedApps { resume_on_success: Vec::new(), resume_on_failure: Vec::new() });
            }
            return Err("BedikOcr açık. Güncellemeden önce uygulamayı kapatıp tekrar deneyin.".into());
        }
        return Err(format!(
            "{} için kayıtlı kurulum klasörü bulunamadı. Çalışan uygulama güvenle kapatılamadığı için işlem durduruldu.",
            spec.name
        ));
    };
    let mut system = System::new();
    system.refresh_processes(ProcessesToUpdate::All, true);
    let processes = running_processes_in(spec, &directory, &system);
    if processes.is_empty() {
        return Ok(StoppedApps { resume_on_success: Vec::new(), resume_on_failure: Vec::new() });
    }
    check_cancel(cancel)?;

    let mut relaunch = Vec::new();
    for (_, executable) in &processes {
        if !relaunch.iter().any(|path: &PathBuf| path.to_string_lossy().eq_ignore_ascii_case(&executable.to_string_lossy())) {
            relaunch.push(executable.clone());
        }
    }
    let stopped = StoppedApps {
        resume_on_success: if is_dock(spec) {
            vec![directory.join("Umay-Dock.exe")]
        } else {
            relaunch.clone()
        },
        resume_on_failure: relaunch,
    };
    on_progress(ProgressUpdate {
        stage: format!("{} kapatılıyor, açık dosyalar serbest bırakılıyor...", spec.name),
        percent: None, transfer: None, speed_bps: None,
    });

    let pids: Vec<_> = processes.iter().map(|(pid, _)| *pid).collect();
    // First request an ordinary window close so applications can shut down
    // their own helpers. Tray apps that do not respond are stopped afterwards.
    for pid in &pids {
        let _ = Command::new("taskkill")
            .args(["/PID", &pid.as_u32().to_string()])
            .creation_flags(0x0800_0000)
            .stdout(Stdio::null()).stderr(Stdio::null()).status();
    }
    let gentle_deadline = Instant::now() + Duration::from_secs(4);
    loop {
        system.refresh_processes(ProcessesToUpdate::Some(&pids), true);
        if running_processes_in(spec, &directory, &system).is_empty() { return Ok(stopped); }
        if Instant::now() >= gentle_deadline { break; }
        std::thread::sleep(Duration::from_millis(150));
    }

    // Force-stop only the PIDs whose executable still belongs to this app's
    // registered directory. Never use taskkill /IM (global process-name match).
    for (pid, _) in running_processes_in(spec, &directory, &system) {
        if let Some(process) = system.process(pid) {
            if !process.kill() {
                return Err(format!("{} kapatılamadı (PID {}). Güncelleme uygulanmadı.", spec.name, pid));
            }
        }
    }
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        system.refresh_processes(ProcessesToUpdate::Some(&pids), true);
        if running_processes_in(spec, &directory, &system).is_empty() { return Ok(stopped); }
        if Instant::now() >= deadline {
            return Err(format!("{} hâlâ çalışıyor. Dosyalar değiştirilmedi.", spec.name));
        }
        std::thread::sleep(Duration::from_millis(150));
    }
}

#[cfg(windows)]
fn restart_apps(executables: &[PathBuf]) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    for path in executables {
        if !path.is_file() {
            return Err(format!("Güncelleme sonrasında uygulama bulunamadı: {}", path.display()));
        }
        Command::new(path)
            .current_dir(path.parent().ok_or("Uygulama klasörü bulunamadı.")?)
            .creation_flags(0x0800_0000)
            .stdin(Stdio::null())
            .spawn()
            .map_err(|error| format!("Uygulama yeniden açılamadı ({}): {error}", path.display()))?;
    }
    Ok(())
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
    spec: &Spec,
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
    let mut command = Command::new(path);
    // BedikOcr is independently packaged. Its installer is not documented as
    // Inno Setup, so never pass Inno-only switches to a third-party EXE.
    if !is_bedik(spec) {
        command.args(["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART", "/SP-"]);
    }
    let mut child = command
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
        // OCR packages embed models and can be hundreds of MB. A 30-second
        // total deadline is insufficient on typical home connections.
        .timeout(Duration::from_secs(if release.size > 50_000_000 { 15 * 60 } else { 60 }))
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
        let running = stop_running_app(spec, cancel, &mut on_progress)?;
        let result = (|| {
            run_installer(spec, &path, cancel, "Uygulama kaldırılıyor...", &mut on_progress)?;
            if installed_versions().contains_key(&id(spec).to_lowercase()) {
                return Err("Windows kaldırma kaydı hâlâ mevcut; kaldırma doğrulanamadı.".into());
            }
            Ok(())
        })();
        if result.is_err() {
            // If an uninstaller failed, restore the previously running app.
            let _ = restart_apps(&running.resume_on_failure);
        }
        return result;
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
        let running = if installed_versions().contains_key(&id(spec).to_lowercase()) {
            stop_running_app(spec, cancel, &mut on_progress)?
        } else {
            StoppedApps { resume_on_success: Vec::new(), resume_on_failure: Vec::new() }
        };
        let result = (|| {
            check_cancel(cancel)?;
            run_installer(spec, &file.0, cancel, "Kurulum çalışıyor...", &mut on_progress)?;
            let installed = installed_versions();
            let Some(current) = installed.get(&id(spec).to_lowercase()) else {
                return Err("Kurulum tamamlandı ancak Windows kurulumu doğrulanamadı.".into());
            };
            if !same_version(&release.version, &current.version) {
                return Err(format!(
                    "Kurulum sonrası sürüm uyuşmadı (GitHub: {}, Windows: {}).",
                    release.version, current.version
                ));
            }
            Ok(())
        })();
        // Restore the app after both a successful update and a failed install,
        // so the user is not left with an unexpectedly stopped Dock.
        if !running.resume_on_success.is_empty() {
            on_progress(ProgressUpdate {
                stage: format!("{} yeniden başlatılıyor...", spec.name),
                percent: None, transfer: None, speed_bps: None,
            });
        }
        let restarted = if result.is_ok() {
            restart_apps(&running.resume_on_success)
        } else {
            restart_apps(&running.resume_on_failure)
        };
        match (result, restarted) {
            (Ok(()), Ok(())) => Ok(()),
            (Err(error), Ok(())) => Err(error),
            (Ok(()), Err(error)) => Err(format!("Güncelleme kuruldu ancak {error}")),
            (Err(error), Err(restart)) => Err(format!("{error} Ayrıca {restart}")),
        }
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
        assert!(newer("v0.2.45", "0.2.43"));
        assert!(newer("v0.1.12", "0.1.11"));
        assert!(!newer("v0.1.12", "0.1.12"));
        assert!(same_version("v0.1.12", "0.1.12.0"));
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
    fn renamed_apps_keep_existing_installation_detection() {
        for (repo, new_name, old_name) in [
            ("umay-hesap-makinesi", "Hesap Makinesi", "Umay Hesap Makinesi"),
            ("umay-hizli-komut-paleti", "Hızlı Komut Paleti", "Umay Hızlı Komut Paleti"),
            ("umay-not-defteri", "Not Defteri", "Umay Not Defteri"),
            ("umay-paint", "Paint", "Umay Paint"),
            ("umay-ekran-alinti-araci", "Ekran Alıntı Aracı", "WinSS"),
        ] {
            let spec = APPS.iter().find(|app| app.repo == repo).unwrap();
            assert_eq!(spec.name, new_name);
            assert!(matches_registered_name(spec, new_name, "0.1.2"));
            assert!(matches_registered_name(spec, old_name, "0.1.1"));
        }
        let dock = APPS.iter().find(|app| app.repo == DOCK_REPO).unwrap();
        assert_eq!(dock.name, "Umay Dock");
    }

    #[cfg(windows)]
    #[test]
    fn process_shutdown_only_matches_the_registered_install_directory() {
        let base = std::env::temp_dir().join(format!(
            "umay-process-scope-{}-{}",
            std::process::id(), now_secs()
        ));
        let install = base.join("Dock");
        let another = base.join("Dock-preview");
        fs::create_dir_all(&install).unwrap();
        fs::create_dir_all(&another).unwrap();
        let canonical_install = fs::canonicalize(&install).unwrap();
        assert!(belongs_to_install(&install.join("Umay-Dock.exe"), &canonical_install));
        assert!(!belongs_to_install(&another.join("Umay-Dock.exe"), &canonical_install));
        assert!(!belongs_to_install(&base.join("Umay-Dock.exe"), &canonical_install));
        let dock = APPS.iter().find(|spec| is_dock(spec)).unwrap();
        assert!(belongs_to_app(dock, &another.join("Umay-Dock.exe"), &canonical_install));
        assert!(!belongs_to_app(dock, &another.join("Other.exe"), &canonical_install));
        assert!(!belongs_to_app(&APPS[0], &another.join("Umay-Dock.exe"), &canonical_install));
        fs::remove_dir_all(base).unwrap();
    }

    #[test]
    fn dock_and_winss_are_catalogued_with_separate_install_capability() {
        let dock = APPS.iter().find(|spec| is_dock(spec)).unwrap();
        assert_eq!(id(dock), "github:uurcanfdn1/umay-dock");
        assert!(catalog_entries().iter().any(|app| app.id == WINSS_ID));
        assert_eq!(spec_for_id(WINSS_ID).unwrap().repo, WINSS_REPO);
        assert_eq!(catalog_entries().len(), APPS.len());
    }

    #[test]
    fn bedik_ocr_external_owner_and_windows_setup_are_verified() {
        let spec = APPS.iter().find(|s| is_bedik(s)).unwrap();
        assert_eq!(id(spec), "github:Farketmezzz/BedikOcr-releases");
        assert!(catalog_entries().iter().any(|app| app.id == id(spec)));
        assert!(matches_registered_name(spec, "BedikOcr", "0.1.12"));
        assert!(matches_registered_name(spec, "Bedik OCR", "0.1.11"));
        assert!(!matches_registered_name(spec, "BedikOcr Trojan", "0.1.12"));
        let sample = json!({
            "tag_name": "v0.1.12",
            "assets": [
                {"name":"BedikOcr-windows-x64.zip","digest":format!("sha256:{}", "a".repeat(64)),
                 "browser_download_url":"https://github.com/Farketmezzz/BedikOcr-releases/releases/download/v0.1.12/BedikOcr-windows-x64.zip"},
                {"name":"BedikOcr-Setup-windows-x64.exe","size":210248509u64,
                 "digest":"sha256:42182dbb576c9f22b9bc3ee3745b23de67fa0139c02b39d04cefe31cdc309787",
                 "browser_download_url":"https://github.com/Farketmezzz/BedikOcr-releases/releases/download/v0.1.12/BedikOcr-Setup-windows-x64.exe"}
            ]
        });
        let release = parse_release(spec, &sample).unwrap();
        assert_eq!(release.version, "v0.1.12");
        assert_eq!(release.file_name, "BedikOcr-Setup-windows-x64.exe");
        assert_eq!(release.size, 210248509);
        let mut altered = sample.clone();
        altered["assets"][1]["browser_download_url"] =
            json!("https://github.com/uurcanfdn1/BedikOcr-releases/releases/download/v0.1.12/BedikOcr-Setup-windows-x64.exe");
        assert!(parse_release(spec, &altered).is_err());
        altered["assets"][1]["browser_download_url"] =
            sample["assets"][1]["browser_download_url"].clone();
        altered["assets"][1]["digest"] = json!("sha256:missing");
        assert!(parse_release(spec, &altered).is_err());
    }

    #[test]
    fn bedik_ocr_embeds_original_windows_exe_icon() {
        // Extracted from the SHA-256-verified official v0.1.12 BedikOcr.exe.
        // Prevent a future release from silently reverting to a mock icon.
        let bytes = crate::icon_assets::embedded_icon("github:farketmezzz/bedikocr-releases")
            .expect("BedikOcr must have an embedded icon");
        assert_eq!(
            format!("{:x}", Sha256::digest(bytes)),
            "f4dc4ef256975f3f2f7325138a5c5d2aa795d94de36a195bf1ceb219956df185"
        );
        let picture = image::load_from_memory(bytes).expect("BedikOcr icon must decode as PNG");
        assert_eq!((picture.width(), picture.height()), (256, 256));
    }

    #[test]
    fn umay_app_catalog_embeds_current_official_artwork() {
        // Approved published icons, not the old copies in market-assets.zip.
        let official = [
            ("github:uurcanfdn1/umay-dock", "434d09e014db4cffad3c567bbb114974e9b9c99dfb64e614b497c4af7af4a95f"),
            ("github:uurcanfdn1/umay-hizli-komut-paleti", "13d402e4e630aa69370363b834845948b03eda4eb5979c3269705922215e9574"),
            ("github:uurcanfdn1/umay-not-defteri", "320fc85f7fc7e6eee38003e50e9a6485dd4763a7fb94c885b6b52d5f2a8efb66"),
            ("github:uurcanfdn1/umay-paint", "5314c529854177b044f0da869d5005b5ce2fa41de04027daaa4be3665b036d6f"),
        ];
        for (id, digest) in official {
            let bytes = crate::icon_assets::embedded_icon(id)
                .unwrap_or_else(|| panic!("No Umay artwork for {id}"));
            assert_eq!(format!("{:x}", Sha256::digest(bytes)), digest, "{id}");
            let png = image::load_from_memory(bytes)
                .unwrap_or_else(|_| panic!("Invalid PNG for {id}"));
            assert_eq!((png.width(), png.height()), (256, 256), "{id}");
        }
        // Every Umay Applications listing must have an icon, including the
        // standalone screenshot tool; don't show initials as a fallback.
        for spec in APPS {
            let id = id(spec).to_lowercase();
            assert!(crate::icon_assets::embedded_icon(&id).is_some(), "{id}");
        }
    }
    #[test]
    fn dock_marks_tools_installed_without_hiding_standalone_versions() {
        let dock = APPS.iter().find(|spec| is_dock(spec)).unwrap();
        let mut installed = HashMap::new();
        mark_dock_components(&mut installed);
        assert!(!installed.contains_key(WINSS_ID));
        installed.insert(id(dock).to_lowercase(), PackageRow {
            id: id(dock), name: dock.name.into(), version: "0.2.40".into(), available: None,
        });
        mark_dock_components(&mut installed);
        assert_eq!(installed[WINSS_ID].version, "Dock içinde");
        let palette = APPS.iter().find(|spec| spec.repo == "umay-hizli-komut-paleti").unwrap();
        let palette_id = id(palette).to_lowercase();
        assert_eq!(installed[&palette_id].version, "Dock içinde");
        installed.insert(WINSS_ID.into(), PackageRow {
            id: WINSS_ID.into(), name: "WinSS".into(), version: "0.7.4".into(), available: None,
        });
        mark_dock_components(&mut installed);
        assert_eq!(installed[WINSS_ID].version, "0.7.4");
    }

    #[test]
    fn only_trusted_setup_downloads_are_accepted() {
        let spec = &APPS[0];
        let json = serde_json::json!({
            "tag_name": "v0.1.1",
            "assets": [
                {"name":"Umay-Hesap-Makinesi.exe", "browser_download_url":"https://bad.example/app.exe"},
                {"name":"Umay-Hesap-Makinesi-Setup.exe", "size":2000,
                 "browser_download_url":"https://github.com/uurcanfdn1/umay-hesap-makinesi/releases/download/v0.1.1/Umay-Hesap-Makinesi-Setup.exe",
                 "digest":format!("sha256:{}", "a".repeat(64))}
            ]
        });
        let release = parse_release(spec, &json).unwrap();
        assert!(installer_name(spec, &release.file_name));
        assert_eq!(release.size, 2000);
        let mut malicious = json.clone();
        malicious["assets"][1]["browser_download_url"] = serde_json::json!("https://other.example/setup.exe");
        assert!(parse_release(spec, &malicious).is_err());
    }

    #[test]
    fn recognizes_github_rate_limits_and_reset_headers() {
        assert_eq!(rate_limit_until(403, Some(0), Some(1300), None, "", 1000), Some(1300));
        assert_eq!(rate_limit_until(429, None, None, Some(180), "", 1000), Some(1180));
        assert_eq!(rate_limit_until(403, Some(12), None, None, "secondary rate limit", 1000), Some(1300));
        assert_eq!(rate_limit_until(403, Some(12), None, None, "forbidden", 1000), None);
        assert_eq!(rate_limit_until(200, Some(0), Some(1500), None, "", 1000), Some(1500));
    }

    #[test]
    fn cached_releases_are_revalidated_and_untrusted_urls_rejected() {
        let spec = &APPS[0];
        let release = Release {
            version: "v0.1.5".into(),
            file_name: "Calculator-Setup.exe".into(),
            url: "https://github.com/uurcanfdn1/umay-hesap-makinesi/releases/download/v0.1.5/Calculator-Setup.exe".into(),
            sha256: "b".repeat(64), size: 34567,
        };
        let mut cache = ReleaseCache::default();
        cache.entries.insert(spec.repo.into(), CachedRelease {
            release: release.clone(), fetched_at: 1234, etag: Some("\"etag\"".into()),
        });
        cache.blocked_until = 9999;
        let encoded = encode_cache(&cache);
        let recovered = decode_cache(&encoded);
        assert_eq!(recovered.entries[spec.repo].release.sha256, release.sha256);
        assert_eq!(recovered.entries[spec.repo].etag.as_deref(), Some("\"etag\""));
        assert_eq!(recovered.blocked_until, 9999);

        let mut corrupted = encoded.clone();
        corrupted["entries"][spec.repo]["release"]["assets"][0]["browser_download_url"] =
            json!("https://evil.example/Calculator-Setup.exe");
        assert!(!decode_cache(&corrupted).entries.contains_key(spec.repo));
        let mut no_digest = encoded;
        no_digest["entries"][spec.repo]["release"]["assets"][0]["digest"] = json!("sha256:missing");
        assert!(!decode_cache(&no_digest).entries.contains_key(spec.repo));
    }

    #[test]
    fn newer_builtin_release_is_not_overridden_by_stale_disk_cache() {
        let spec = APPS.iter().find(|spec| is_dock(spec)).unwrap();
        let mut built_in = built_in_cache();
        let current = built_in.entries[spec.repo].release.version.clone();
        assert_eq!(current, "v0.2.45");
        let mut disk = built_in.entries[spec.repo].clone();
        disk.release.version = "v0.2.41".into();
        disk.release.url = format!(
            "https://github.com/{}/{}/releases/download/v0.2.41/Umay-Dock-v0.2.41-Setup.exe",
            spec.owner, spec.repo
        );
        let old = disk.release.version.clone();
        assert!(newer(&current, &old));
        let mut persisted = ReleaseCache::default();
        persisted.entries.insert(spec.repo.into(), disk);
        merge_cached_releases(&mut built_in, persisted);
        assert_eq!(built_in.entries[spec.repo].release.version, current);
    }

    #[test]
    fn rate_limit_is_presented_as_one_user_friendly_notice() {
        let errors: HashMap<_, _> = APPS.iter().map(|spec| (id(spec), RATE_LIMIT_NOTICE.into())).collect();
        assert_eq!(error_summary(&errors).unwrap(), RATE_LIMIT_NOTICE);
        assert_eq!(error_summary(&HashMap::new()), None);
    }

    #[test]
    fn first_run_has_sha_verified_release_snapshots() {
        let state = built_in_cache();
        assert_eq!(state.entries.len(), APPS.len());
        for spec in APPS {
            let item = &state.entries[spec.repo];
            assert!(installer_name(spec, &item.release.file_name));
            assert!(valid_download_url(spec, &item.release.url));
            assert_eq!(item.release.sha256.len(), 64);
        }
    }
}
