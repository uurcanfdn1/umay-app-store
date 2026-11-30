//! Windows Add/Remove Programs entries can outlive an externally deleted app.
//! We only classify a record as abandoned when it is an Inno Setup entry with
//! a missing uninstaller and a missing or empty, matching install directory.
//! Never remove anything automatically; a confirmed cleanup deletes one
//! independently revalidated uninstall registry subkey, not user files.

use crate::winget::PackageRow;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OrphanedRegistration {
    pub name: String,
    pub version: String,
    pub subkey: String,
    pub machine: bool,
    pub wow32: bool,
}

impl OrphanedRegistration {
    pub fn identity(&self) -> String {
        format!(
            "{}:{}:{}",
            if self.machine { "HKLM" } else { "HKCU" },
            if self.wow32 { "32" } else { "64" },
            self.subkey
        )
    }
}

fn uninstaller_executable(command: &str) -> Option<std::path::PathBuf> {
    let text = command.trim();
    let executable = if let Some(rest) = text.strip_prefix('"') {
        rest.split_once('"')?.0
    } else {
        let end = text.to_ascii_lowercase().find(".exe")? + 4;
        text.get(..end)?
    };
    let path = std::path::PathBuf::from(executable);
    // MsiExec, cmd /c, WindowsApps and relative commands aren't evidence of
    // an abandoned program, even if their current path is unavailable.
    if !path.is_absolute() {
        return None;
    }
    let file = path.file_name()?.to_string_lossy().to_ascii_lowercase();
    let suffix = file.strip_prefix("unins")?.strip_suffix(".exe")?;
    if suffix.len() < 3 || !suffix.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    Some(path)
}

fn absent_installation(install: &str, uninstall: &str) -> bool {
    use std::path::Path;
    let dir = Path::new(install.trim().trim_matches('"'));
    let Some(uninstaller) = uninstaller_executable(uninstall) else {
        return false;
    };
    if !dir.is_absolute() || uninstaller.exists() {
        return false;
    }
    // Do not classify shared/system directories as an app installation.
    if dir.components().count() < 4 {
        return false;
    }
    let Some(parent) = uninstaller.parent() else {
        return false;
    };
    if !parent.to_string_lossy().trim_end_matches(['\\', '/'])
        .eq_ignore_ascii_case(dir.to_string_lossy().trim_end_matches(['\\', '/']))
    {
        return false;
    }
    if !dir.exists() {
        return true;
    }
    // A partially broken installation with other files remaining is NOT
    // an orphan. Don't remove its entry or its uninstall path.
    std::fs::read_dir(dir)
        .map(|mut items| items.next().is_none())
        .unwrap_or(false)
}

#[cfg(windows)]
pub fn is_broken_registry_entry(key: &winreg::RegKey) -> bool {
    let Ok(install) = key.get_value::<String, _>("InstallLocation") else {
        return false;
    };
    let Ok(command) = key.get_value::<String, _>("UninstallString") else {
        return false;
    };
    absent_installation(&install, &command)
}

#[cfg(windows)]
pub fn scan() -> Vec<OrphanedRegistration> {
    use std::collections::HashSet;
    use winreg::enums::{
        HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_WOW64_32KEY, KEY_WOW64_64KEY,
    };
    use winreg::RegKey;
    let path = r"Software\Microsoft\Windows\CurrentVersion\Uninstall";
    let mut unique = HashSet::new();
    let mut result = Vec::new();
    for (machine, wow32, hive, view) in [
        (false, false, HKEY_CURRENT_USER, KEY_WOW64_64KEY),
        (false, true, HKEY_CURRENT_USER, KEY_WOW64_32KEY),
        (true, false, HKEY_LOCAL_MACHINE, KEY_WOW64_64KEY),
        (true, true, HKEY_LOCAL_MACHINE, KEY_WOW64_32KEY),
    ] {
        let Ok(root) = RegKey::predef(hive).open_subkey_with_flags(path, KEY_READ | view) else {
            continue;
        };
        for subkey in root.enum_keys().flatten() {
            let Ok(entry) = root.open_subkey(&subkey) else { continue };
            let Ok(name) = entry.get_value::<String, _>("DisplayName") else { continue };
            if name.trim().is_empty() || !is_broken_registry_entry(&entry) {
                continue;
            }
            let version: String = entry.get_value("DisplayVersion").unwrap_or_default();
            let row = OrphanedRegistration { name, version, subkey, machine, wow32 };
            if unique.insert(row.identity().to_ascii_lowercase()) {
                result.push(row);
            }
        }
    }
    result.sort_by_key(|entry| entry.name.to_lowercase());
    result
}

#[cfg(not(windows))]
pub fn scan() -> Vec<OrphanedRegistration> {
    Vec::new()
}

fn normalize_label(value: &str, version: &str) -> String {
    let trimmed = value.trim();
    let stripped = trimmed.strip_suffix(" sürümü").unwrap_or(trimmed).trim();
    let stripped = stripped.strip_suffix(version).filter(|_| !version.is_empty())
        .unwrap_or(stripped).trim();
    stripped.chars().filter(|ch| ch.is_alphanumeric())
        .flat_map(char::to_lowercase).collect()
}

// Filter only the corresponding stale ARP/winget row, never a real Store
// package or a working installation/shortcut with the same display name.
pub fn is_stale_winget_row(
    row: &PackageRow,
    orphans: &[OrphanedRegistration],
    live_entries: &[PackageRow],
) -> bool {
    if row.id.starts_with("Appx\\") || row.id.starts_with("Shortcut\\") {
        return false;
    }
    orphans.iter().any(|orphan| {
        let orphan_label = normalize_label(&orphan.name, &orphan.version);
        let row_label = normalize_label(&row.name, &row.version);
        let same_id = (row.id.starts_with("ARP\\") || row.id.starts_with("Registry\\"))
            && row.id.split('\\').next_back()
                .is_some_and(|id| id.eq_ignore_ascii_case(&orphan.subkey));
        let same_name_and_version = !orphan_label.is_empty()
            && orphan_label == row_label
            && (orphan.version.is_empty()
                || row.version.is_empty()
                || row.version.eq_ignore_ascii_case(&orphan.version));
        (same_id || same_name_and_version) && !live_entries.iter().any(|live| {
            normalize_label(&live.name, &live.version) == orphan_label
        })
    })
}

#[cfg(windows)]
pub fn clear_confirmed(record: &OrphanedRegistration) -> Result<(), String> {
    use winreg::enums::{
        HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_WRITE,
        KEY_WOW64_32KEY, KEY_WOW64_64KEY,
    };
    use winreg::RegKey;
    if record.subkey.contains('\\') || record.subkey.contains('/') || record.subkey.is_empty() {
        return Err("Kaldırma kaydı yolu güvenilir değil.".into());
    }
    let hive = if record.machine { HKEY_LOCAL_MACHINE } else { HKEY_CURRENT_USER };
    let view = if record.wow32 { KEY_WOW64_32KEY } else { KEY_WOW64_64KEY };
    let parent = RegKey::predef(hive)
        .open_subkey_with_flags(r"Software\Microsoft\Windows\CurrentVersion\Uninstall",
            KEY_READ | KEY_WRITE | view)
        .map_err(|_| "Kayıt açılmadı. Sistem kaydı için yönetici izni gerekebilir.".to_owned())?;
    let entry = parent.open_subkey_with_flags(&record.subkey, KEY_READ)
        .map_err(|_| "Kayıt zaten silinmiş; listeyi yenileyin.".to_owned())?;
    let name: String = entry.get_value("DisplayName").unwrap_or_default();
    let version: String = entry.get_value("DisplayVersion").unwrap_or_default();
    if name != record.name || version != record.version || !is_broken_registry_entry(&entry) {
        return Err("Kurulum durumu değişmiş. Güvenlik için işlem durduruldu; listeyi yenileyin.".into());
    }
    drop(entry);
    parent.delete_subkey(&record.subkey)
        .map_err(|_| "Bozuk Windows kaldırma kaydı temizlenemedi. Yönetici izni gerekebilir.".to_owned())
}

#[cfg(not(windows))]
pub fn clear_confirmed(_record: &OrphanedRegistration) -> Result<(), String> {
    Err("Bu işlem yalnızca Windows'ta destekleniyor.".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_missing_inno_installs_are_orphans() {
        let base = std::env::temp_dir().join(format!(
            "umay-orphan-test-{}", std::process::id()));
        let missing = base.join("Missing");
        let expected = missing.join("unins000.exe");
        assert!(absent_installation(&missing.to_string_lossy(),
            &format!("\"{}\" /SILENT", expected.display())));
        assert!(!absent_installation(&missing.to_string_lossy(), "MsiExec.exe /X {GUID}"));
        assert!(!absent_installation(&missing.to_string_lossy(), "cmd /c delete.exe"));
        assert!(!absent_installation(&missing.to_string_lossy(),
            &format!("\"{}\"", base.join("Different").join("unins000.exe").display())));
        let populated = base.join("Populated");
        std::fs::create_dir_all(&populated).unwrap();
        std::fs::write(populated.join("App.exe"), b"not a real program").unwrap();
        assert!(!absent_installation(&populated.to_string_lossy(),
            &format!("\"{}\"", populated.join("unins000.exe").display())));
        let working = base.join("Working");
        std::fs::create_dir_all(&working).unwrap();
        std::fs::write(working.join("unins000.exe"), b"uninstaller exists").unwrap();
        assert!(!absent_installation(&working.to_string_lossy(),
            &format!("\"{}\"", working.join("unins000.exe").display())));
        std::fs::remove_dir_all(base).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn revalidates_a_temporary_orphan_before_registry_cleanup() {
        use winreg::enums::{HKEY_CURRENT_USER, KEY_READ};
        use winreg::RegKey;
        let root = RegKey::predef(HKEY_CURRENT_USER);
        let parent = r"Software\Microsoft\Windows\CurrentVersion\Uninstall";
        let name = format!("UmayMarketOrphanTest-{}", std::process::id());
        let path = format!("{parent}\\{name}");
        let (key, _) = root.create_subkey(&path).unwrap();
        let location = std::env::temp_dir()
            .join(format!("umay-market-orphan-fixture-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&location);
        key.set_value("DisplayName", &name).unwrap();
        key.set_value("DisplayVersion", &"1.0").unwrap();
        key.set_value("InstallLocation", &location.to_string_lossy().to_string()).unwrap();
        key.set_value("UninstallString", &format!("\"{}\"", location.join("unins000.exe").display())).unwrap();
        drop(key);
        let entry = scan().into_iter().find(|entry| entry.subkey == name).unwrap();
        // Files are back: the old cleanup request must not remove the key.
        std::fs::create_dir_all(&location).unwrap();
        std::fs::write(location.join("App.exe"), b"still installed").unwrap();
        assert!(clear_confirmed(&entry).is_err());
        assert!(root.open_subkey_with_flags(&path, KEY_READ).is_ok());
        std::fs::remove_dir_all(&location).unwrap();
        clear_confirmed(&entry).unwrap();
        assert!(root.open_subkey_with_flags(&path, KEY_READ).is_err());
    }

    #[test]
    fn filters_only_orphan_matching_rows_without_live_evidence() {
        let orphan = OrphanedRegistration {
            name: "Paint 0.1.2 sürümü".into(), version: "0.1.2".into(),
            subkey: "{TEST}_is1".into(), machine: false, wow32: false,
        };
        let row = PackageRow { id: r"ARP\User\X64\{TEST}_is1".into(),
            name: "Paint".into(), version: "0.1.2".into(), available: None };
        assert!(is_stale_winget_row(&row, &[orphan.clone()], &[]));
        let other = PackageRow { id: "Other.Package".into(), name: "Paint Tool".into(), ..row.clone() };
        assert!(!is_stale_winget_row(&other, &[orphan.clone()], &[]));
        let live = PackageRow { id: "Shortcut\\Paint".into(), ..row.clone() };
        assert!(!is_stale_winget_row(&row, &[orphan.clone()], &[live]));
        assert!(!is_stale_winget_row(&PackageRow {
            id: "Appx\\Paint".into(), ..row }, &[orphan], &[]));
    }
}
