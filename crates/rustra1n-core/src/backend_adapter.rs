use crate::ansi::strip_ansi;
use crate::models::{
    BackendBranch, BackendStatus, BootArtifactsInfo, InteractivePrompt, OperationKind,
    OperationParams, PromptKind,
};
use regex::Regex;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

/// Known internal binaries checked by surrealra1n.sh.
const EXPECTED_BINARIES: &[&str] = &[
    "bin/img4",
    "bin/img4tool",
    "bin/irecovery",
    "bin/kairos",
    "bin/kerneldiff",
    "bin/KPlooshFinder",
    "bin/gaster",
    "bin/Kernel64Patcher",
    "bin/Kernel64Patcher2",
    "bin/dmg",
    "bin/pzb",
    "bin/iBoot64Patcher",
    "bin/asr64_patcher",
    "bin/ipx_restored_patcher",
    "bin/restored_external64_patcher",
    "bin/restoredpatcher",
    "bin/hfsplus",
    "bin/tsschecker",
    "bin/ipatcher",
    "bin/iproxy",
    "bin/dtree_patcher",
    "bin/sshpass",
    "bin/dsc64patcher",
    "bin/idevicerestore",
    "bin/ldid",
    "activate.sh",
    "backup.sh",
    "futurerestore/futurerestore",
];

/// Inspects a local surrealra1n directory without modifying any files or running the script.
pub fn inspect_backend(path: &Path) -> BackendStatus {
    let script = path.join("surrealra1n.sh");
    let script_exists = script.is_file();
    let script_executable = fs::metadata(&script)
        .map(|m| m.permissions().mode() & 0o111 != 0)
        .unwrap_or(false);

    if !script_exists {
        return BackendStatus {
            path: path.to_path_buf(),
            script_exists: false,
            script_executable: false,
            version: None,
            branch: BackendBranch::Unknown,
            branch_name: None,
            commit_hash: None,
            commit_date: None,
            is_dirty: false,
            has_rollback_backup: false,
            rollback_version: None,
            latest_known_version: None,
            binaries_ready: false,
            missing_binaries: EXPECTED_BINARIES.iter().map(|s| (*s).to_string()).collect(),
            supported_cli_flags: Vec::new(),
            supports_mini4_ipados17: false,
            error: Some(format!("surrealra1n.sh not found in {}", path.display())),
        };
    }

    let script_text = fs::read_to_string(&script).unwrap_or_default();
    let version = extract_script_version(&script_text);
    let supports_mini4_ipados17 = script_text.contains("Install iPadOS 16 / 17");
    let mut supported_cli_flags = Vec::new();
    if script_text.contains("--legacy-apfs-handling") {
        supported_cli_flags.push("--legacy-apfs-handling".to_string());
    }

    // Git metadata (safe read-only commands)
    let branch_name = git_output(path, &["rev-parse", "--abbrev-ref", "HEAD"]);
    let branch = match branch_name.as_deref() {
        Some("main") => BackendBranch::Stable,
        Some("development") => BackendBranch::Development,
        Some(_) => BackendBranch::Other,
        None => {
            if script_text.contains("switch_to_main") {
                BackendBranch::Development
            } else if script_text.contains("switch_to_development") {
                BackendBranch::Stable
            } else {
                BackendBranch::Unknown
            }
        }
    };
    let commit_hash = git_output(path, &["rev-parse", "--short", "HEAD"]);
    let commit_date = git_output(path, &["log", "-1", "--format=%cs"]);
    let is_dirty = git_output(path, &["status", "--porcelain"])
        .map(|s| !s.trim().is_empty())
        .unwrap_or(false);

    let rollback_dir = path.join("surrealra1n.old");
    let has_rollback_backup = rollback_dir.is_dir();
    let rollback_version = fs::read_to_string(rollback_dir.join("oldversion.txt"))
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    let latest_known_version = fs::read_to_string(path.join("update").join("latest.txt"))
        .ok()
        .and_then(|s| s.lines().next().map(|l| l.trim().to_string()))
        .filter(|s| !s.is_empty());

    let missing_binaries: Vec<String> = EXPECTED_BINARIES
        .iter()
        .filter(|rel| !path.join(rel).is_file())
        .map(|rel| (*rel).to_string())
        .collect();
    let binaries_ready = missing_binaries.is_empty();

    BackendStatus {
        path: path.to_path_buf(),
        script_exists,
        script_executable,
        version,
        branch,
        branch_name,
        commit_hash,
        commit_date,
        is_dirty,
        has_rollback_backup,
        rollback_version,
        latest_known_version,
        binaries_ready,
        missing_binaries,
        supported_cli_flags,
        supports_mini4_ipados17,
        error: (!script_executable).then(|| "surrealra1n.sh is not executable".into()),
    }
}

fn git_output(repo: &Path, args: &[&str]) -> Option<String> {
    if !repo.join(".git").exists() {
        return None;
    }
    let out = Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(args)
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if s.is_empty() {
        None
    } else {
        Some(s)
    }
}

fn extract_script_version(script_text: &str) -> Option<String> {
    static VER_RE: OnceLock<Regex> = OnceLock::new();
    let re = VER_RE.get_or_init(|| {
        Regex::new(r#"(?m)^CURRENT_VERSION="([^"]+)""#).expect("valid version regex")
    });
    re.captures(script_text)
        .and_then(|c| c.get(1))
        .map(|m| m.as_str().trim().to_string())
}

// v2.3.4 Just Boot reads different files for each family.
fn valid_boot_set(path: &Path, product: &str, version: &str) -> bool {
    if !matches!(version.split('.').count(), 2..=3)
        || !version
            .split('.')
            .all(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
    {
        return false;
    }
    let file = |name: &str| {
        path.join(name)
            .metadata()
            .is_ok_and(|m| m.is_file() && m.len() > 0)
    };
    match product.split(',').next().unwrap_or("") {
        "iPhone11" | "iPhone12" | "iPad11" | "iPad12" => file("iBSS.boot"),
        "iPhone10" => file("iBSS.img4"),
        "iPad5" if version.starts_with("16.") => file("iBSS.img4") && file("iBEC.img4"),
        _ => {
            [
                "iBSS.img4",
                "iBEC.img4",
                "DeviceTree.img4",
                "Kernelcache.img4",
            ]
            .iter()
            .all(|f| file(f))
                && (!matches!(version.split('.').next(), Some("12" | "13" | "14" | "15"))
                    || file("Trustcache.img4"))
        }
    }
}

/// Inspects existing boot and SSHRD artifacts under `<surrealra1n_path>/boot` and `SSHRD`.
pub fn inspect_boot_artifacts(
    surrealra1n_path: &Path,
    product_type: Option<&str>,
    ecid: Option<&str>,
) -> BootArtifactsInfo {
    let mut ecid_hint_version = None;
    if let Some(ecid_raw) = ecid.filter(|s| {
        s.trim_start_matches("0x")
            .trim_start_matches("0X")
            .chars()
            .all(|c| c.is_ascii_hexdigit())
    }) {
        let hex = ecid_raw.trim_start_matches("0x").trim_start_matches("0X");
        let value = u64::from_str_radix(hex, 16).ok();
        let candidates = [
            ecid_raw.to_string(),
            value.map(|v| v.to_string()).unwrap_or_default(),
            value.map(|v| format!("0x{v:016x}")).unwrap_or_default(),
            value.map(|v| format!("0x{v:x}")).unwrap_or_default(),
            ecid_raw
                .trim_start_matches("0x")
                .trim_start_matches("0X")
                .to_string(),
        ];
        for cand in candidates.into_iter().filter(|s| !s.is_empty()) {
            let p = surrealra1n_path.join("boot").join(format!("{cand}.txt"));
            if let Ok(content) = fs::read_to_string(p) {
                let v = content.trim().to_string();
                if v.is_empty() || ecid_hint_version.as_ref().is_some_and(|known| known != &v) {
                    ecid_hint_version = Some("Invalid or conflicting ECID records".into());
                    break;
                }
                ecid_hint_version = Some(v);
            }
        }
    }

    let mut available_versions = Vec::new();
    let mut sshrd_available = false;
    let mut sshrd_version = None;

    if let Some(pt) =
        product_type.filter(|s| s.chars().all(|c| c.is_ascii_alphanumeric() || c == ','))
    {
        let boot_dir = surrealra1n_path.join("boot").join(pt);
        if let Ok(rd) = fs::read_dir(&boot_dir) {
            for entry in rd.filter_map(|e| e.ok()) {
                if entry.path().is_dir() {
                    if let Some(name) = entry.file_name().to_str() {
                        if valid_boot_set(&entry.path(), pt, name) {
                            available_versions.push(name.to_string());
                        }
                    }
                }
            }
            available_versions.sort();
        }

        let sshrd_dir = surrealra1n_path.join("SSHRD").join(pt);
        if sshrd_dir.join("ramdisk.img4").is_file() && sshrd_dir.join("iBSS.patch").is_file() {
            sshrd_available = true;
            sshrd_version = fs::read_to_string(sshrd_dir.join("version.txt"))
                .ok()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty());
        }
    }

    BootArtifactsInfo {
        ecid_hint_version,
        available_versions,
        sshrd_available,
        sshrd_version,
    }
}

/// Validates and constructs the exact command line for launching `surrealra1n.sh`.
/// Only real flags supported by surrealra1n are ever emitted; never uses a shell string.
pub fn build_launch_command(
    surrealra1n_path: &Path,
    params: &OperationParams,
) -> (PathBuf, Vec<String>) {
    let script = surrealra1n_path.join("surrealra1n.sh");
    let mut args = Vec::new();
    if params.legacy_apfs_handling {
        args.push("--legacy-apfs-handling".to_string());
    }
    (script, args)
}

/// Returns true when the backend output indicates a critical flashing/restoring stage
/// where accidental abort could leave the device in Recovery/broken state.
pub fn is_critical_stage_line(line: &str) -> bool {
    let l = line.to_ascii_lowercase();
    l.contains("futurerestore")
        || l.contains("idevicerestore")
        || l.contains("sending filesystem")
        || l.contains("updating baseband")
        || l.contains("updating sep")
        || l.contains("verifying restore")
        || l.contains("flashing")
        || l.contains("restoring image")
        || l.contains("unmounting filesystems")
        || l.contains("checking filesystems")
        || l.contains("writing data")
}

/// Classifies the current human-readable stage from real backend stdout/stderr lines.
pub fn detect_stage(line: &str) -> Option<&'static str> {
    let l = strip_ansi(line).to_ascii_lowercase();
    match l.trim() {
        "device is pwned!" => return Some("Pwned DFU detected"),
        "device has not pwned successfully" => return Some("Pwned DFU not detected"),
        "device has not entered dfu mode successfully" => return Some("DFU not detected"),
        "device is now in dfu mode!" | "the device has entered dfu successfully!" => return Some("DFU detected"),
        "checking if this device is in pwned dfu already"
        | "checking if this device has pwned successfully"
        | "press enter to continue once device is pwned successfully and reconnected to the computer" => return Some("Waiting for Pwned DFU"),
        "preparing firmware" | "preparing firmware..." => return Some("Preparing firmware"),
        "preparing device" | "preparing device..." => return Some("Preparing device"),
        "device should now boot" => return Some("Finalizing"),
        "operation completed" | "operation completed!" => return Some("Operation completed"),
        _ => {}
    }
    if l.contains("put your device into recovery mode") || l.contains("once device is in recovery")
    {
        Some("Waiting for Recovery mode")
    } else if l.contains("instructions will begin in:") {
        Some("Get ready for DFU")
    } else if l.contains("hold volume down + power buttons.")
        || l.contains("hold power + home buttons.")
    {
        Some("Hold both buttons")
    } else if l.contains("release the power button now") {
        Some("Release power")
    } else if l.contains("detecting device") || l.contains("trying recovery/dfu mode") {
        Some("Detecting device")
    } else if l.contains("checking firmware compatibility") {
        Some("Checking firmware compatibility")
    } else if l.contains("checking for required dependencies")
        || l.contains("installing missing dependencies")
    {
        Some("Checking dependencies")
    } else if l.contains("checking for updates") {
        Some("Checking backend updates")
    } else if l.contains("checking for existing binaries") || l.contains("downloading binaries") {
        Some("Preparing surrealra1n binaries")
    } else if l.contains("please select a method to obtain") {
        Some("Selecting IPSW firmware")
    } else if l.contains("downloading firmware") {
        Some("Downloading IPSW")
    } else if l.contains("verifying") && l.contains("checksum") {
        Some("Verifying firmware checksum")
    } else if l.contains("put your device into dfu") || l.contains("checking for dfu devices") {
        Some("Entering DFU mode")
    } else if l.trim_start().starts_with("attempting to pwn") {
        Some("Waiting for Pwned DFU")
    } else if l.contains("fetching shsh") || l.contains("tsschecker") {
        Some("Fetching SHSH blobs")
    } else if l.contains("making custom") || l.contains("creating custom") || l.contains("patching")
    {
        Some("Patching firmware components")
    } else if l.contains("sending ibss")
        || l.contains("sending ibec")
        || l.contains("sending devicetree")
        || l.contains("sending kernelcache")
    {
        Some("Booting patched chain")
    } else if l.contains("restoring firmware")
        || l.contains("restoring image")
        || l.contains("sending filesystem")
    {
        Some("Restoring device firmware")
    } else if l.contains("updating sep") || l.contains("updating baseband") {
        Some("Updating SEP / baseband")
    } else if l.contains("ssh ramdisk should now be booting") || l.contains("connect to ssh") {
        Some("Booting SSH Ramdisk")
    } else if l.contains("switching to development") || l.contains("switching to stable") {
        Some("Switching backend branch")
    } else if l.contains("restore has finished") || l.contains("restore has completed") {
        Some("Finalizing")
    } else if l.contains("enter your user password when prompted") {
        Some("Awaiting privilege elevation")
    } else {
        None
    }
}

/// Extracts real percentage progress ONLY if the backend actually prints one (e.g. `42%` or `Progress: 42.5%`).
/// Returns `None` when unknown so the UI uses an indeterminate indicator instead of faking progress.
pub fn parse_real_progress(line: &str) -> Option<f32> {
    static PCT_RE: OnceLock<Regex> = OnceLock::new();
    let re = PCT_RE.get_or_init(|| {
        Regex::new(r"(?i)(?:progress[:\s]+|\[\s*|^\s*|\s)(\d{1,3}(?:\.\d+)?)\s*%")
            .expect("valid percentage regex")
    });
    let clean = strip_ansi(line);
    // Avoid confusing version numbers or unrelated text
    if clean.to_ascii_lowercase().contains("http") {
        return None;
    }
    let cap = re.captures(&clean)?;
    let val: f32 = cap.get(1)?.as_str().parse().ok()?;
    if (0.0..=100.0).contains(&val) {
        Some(val)
    } else {
        None
    }
}

/// Matches known interactive prompts emitted by surrealra1n.sh (plus sudo password prompts).
/// Never guesses or blindly answers unknown prompts; returns `UnknownInteractive` if a line
/// looks like a prompt but doesn't match a known signature.
pub fn detect_prompt(prompt_id: u64, recent_tail: &str) -> Option<InteractivePrompt> {
    let clean = strip_ansi(recent_tail);
    let last_line = clean.lines().rev().find(|l| !l.trim().is_empty())?.trim();
    let lower = last_line.to_ascii_lowercase();

    // sudo / password prompt
    if lower.starts_with("[sudo] password")
        || lower.ends_with("password:")
        || lower.contains("enter the ssh password")
    {
        return Some(InteractivePrompt {
            id: prompt_id,
            kind: PromptKind::Password,
            message: if lower.contains("ssh password") {
                "Enter your device SSH password:".to_string()
            } else {
                "Administrator password required by surrealra1n (sudo):".to_string()
            },
            raw_line: last_line.to_string(),
            is_sensitive: true,
        });
    }

    // Explicit YES APFS consent prompt
    if lower.contains("type yes to continue") {
        return Some(InteractivePrompt {
            id: prompt_id,
            kind: PromptKind::ExplicitYesConsent,
            message: last_line.to_string(),
            raw_line: last_line.to_string(),
            is_sensitive: false,
        });
    }

    // Press any key
    if lower.contains("press any key to continue") {
        return Some(InteractivePrompt {
            id: prompt_id,
            kind: PromptKind::PressAnyKey,
            message: last_line.to_string(),
            raw_line: last_line.to_string(),
            is_sensitive: false,
        });
    }

    // Press enter
    if lower.contains("press enter to continue")
        || lower.contains("press enter to proceed")
        || lower.contains("press enter to go back")
    {
        return Some(InteractivePrompt {
            id: prompt_id,
            kind: PromptKind::PressEnter,
            message: last_line.to_string(),
            raw_line: last_line.to_string(),
            is_sensitive: false,
        });
    }

    // Yes/No prompt
    if lower.contains("(y/n):") || lower.contains("[y/n]") {
        let default_yes = if last_line.contains("(Y/n)") || last_line.contains("[Y/n]") {
            Some(true)
        } else if last_line.contains("(y/N)") || last_line.contains("[y/N]") {
            Some(false)
        } else {
            None
        };
        return Some(InteractivePrompt {
            id: prompt_id,
            kind: PromptKind::YesNo { default_yes },
            message: last_line.to_string(),
            raw_line: last_line.to_string(),
            is_sensitive: false,
        });
    }

    // Menu choice prompt e.g. `Please input an option (1-5):`
    static MENU_RE: OnceLock<Regex> = OnceLock::new();
    let menu_re = MENU_RE.get_or_init(|| {
        Regex::new(r"(?i)(?:option|select an option)\s*\((\d+)\s*-\s*(\d+)\)\s*:")
            .expect("valid menu regex")
    });
    if let Some(cap) = menu_re.captures(last_line) {
        let min = cap
            .get(1)
            .and_then(|m| m.as_str().parse().ok())
            .unwrap_or(1);
        let max = cap
            .get(2)
            .and_then(|m| m.as_str().parse().ok())
            .unwrap_or(1);
        let options = extract_menu_options(&clean, min, max);
        return Some(InteractivePrompt {
            id: prompt_id,
            kind: PromptKind::MenuChoice { min, max, options },
            message: last_line.to_string(),
            raw_line: last_line.to_string(),
            is_sensitive: false,
        });
    }

    // File path fallback from pick_file()
    if lower.contains("enter absolute path (blank to cancel):") {
        return Some(InteractivePrompt {
            id: prompt_id,
            kind: PromptKind::FilePath {
                title: last_line.to_string(),
            },
            message: last_line.to_string(),
            raw_line: last_line.to_string(),
            is_sensitive: false,
        });
    }

    // Specific known text prompts from surrealra1n.sh
    if lower.contains("which version would you like to download:")
        || lower.contains("which 16.x version would you like to download:")
        || lower.contains("input the version you'd like to boot:")
        || lower.contains("insert the ip of your device")
    {
        return Some(InteractivePrompt {
            id: prompt_id,
            kind: PromptKind::TextInput,
            message: last_line.to_string(),
            raw_line: last_line.to_string(),
            is_sensitive: false,
        });
    }

    None
}

fn extract_menu_options(clean_tail: &str, min: u32, max: u32) -> Vec<String> {
    let mut found = Vec::new();
    for line in clean_tail
        .lines()
        .rev()
        .take(25)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
    {
        let trimmed = line.trim();
        if let Some((num_s, label)) = trimmed.split_once('.') {
            if let Ok(n) = num_s.trim().parse::<u32>() {
                if (min..=max).contains(&n) && !label.trim().is_empty() {
                    if n == min {
                        found.clear();
                    }
                    found.push(format!("{n}. {}", label.trim()));
                }
            }
        }
    }
    found
}

/// Maps a high-level RustRa1n `OperationKind` to an informative human checklist of menu steps
/// inside `surrealra1n.sh`, so users always know what to expect without fragile auto-keystrokes.
pub fn describe_operation_flow(op: OperationKind) -> &'static str {
    match op {
        OperationKind::TetheredDowngrade => {
            "Main Menu → 1. Downgrade Options → 2. Restore (Tethered)"
        }
        OperationKind::TetheredBoot => "Main Menu → 1. Downgrade Options → 4. Just Boot",
        OperationKind::RestoreWithBlobs => {
            "Main Menu → 1. Downgrade Options → 1. Restore (with SHSH blobs)"
        }
        OperationKind::RestoreA7To1033Ota => {
            "Main Menu → 1. Downgrade Options → 3. Restore to 10.3.3 untethered"
        }
        OperationKind::Mini4SpecialUpgrade => {
            "Main Menu → 1. Downgrade Options → 5. Install iPadOS 16 / 17"
        }
        OperationKind::Touch6SpecialUpgrade => {
            "Main Menu → 1. Downgrade Options → 5. Install iOS 13 / 14"
        }
        OperationKind::SshRamdiskA12 => "Main Menu → 3. surrealSSHRD (A12/A13)",
        OperationKind::ClearBootAndRestoreFiles => {
            "Main Menu → 2. Misc Utilities → 2. Clear all created boot files and restore files"
        }
        OperationKind::ReinstallBackend => {
            "Main Menu → 2. Misc Utilities → 1. Reinstall surrealra1n"
        }
        OperationKind::RollbackBackend => {
            "Main Menu → 2. Misc Utilities → 3. Go back to previous version of surrealra1n"
        }
        OperationKind::SwitchToDevelopment => "Main Menu → 4. Switch to development branch",
        OperationKind::SwitchToStable => "Main Menu → 4. Switch to main branch",
        OperationKind::InteractiveSession => "Direct interactive surrealra1n.sh session",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_real_progress_only_when_present() {
        assert_eq!(parse_real_progress("[===] 42.5%"), Some(42.5));
        assert_eq!(parse_real_progress("Progress: 100%"), Some(100.0));
        assert_eq!(parse_real_progress("Downloading firmware..."), None);
        assert_eq!(
            parse_real_progress("https://example.com/100%20file.ipsw"),
            None
        );
    }

    #[test]
    fn detects_known_surrealra1n_prompts() {
        let sudo = detect_prompt(1, "[sudo] password for user:").unwrap();
        assert_eq!(sudo.kind, PromptKind::Password);
        assert!(sudo.is_sensitive);

        let yn = detect_prompt(2, "Are you sure you want to clear these files? (y/N):").unwrap();
        assert_eq!(
            yn.kind,
            PromptKind::YesNo {
                default_yes: Some(false)
            }
        );

        let menu = detect_prompt(
            3,
            "Options:\n1. Downgrade Options\n2. Misc Utilities\n3. surrealSSHRD (A12/A13)\n4. Switch to development branch\n5. Exit\nPlease input an option (1-5):",
        )
        .unwrap();
        match menu.kind {
            PromptKind::MenuChoice { min, max, options } => {
                assert_eq!((min, max), (1, 5));
                assert_eq!(options.len(), 5);
            }
            _ => panic!("expected MenuChoice"),
        }

        let consent = detect_prompt(4, "Type YES to continue, anything else to abort:").unwrap();
        assert_eq!(consent.kind, PromptKind::ExplicitYesConsent);
    }

    #[test]
    fn detects_stage_and_critical_flags() {
        assert_eq!(detect_stage("Sending iBSS"), Some("Booting patched chain"));
        assert!(is_critical_stage_line(
            "Running ./futurerestore/futurerestore -t blob.shsh2"
        ));
        assert!(!is_critical_stage_line("Checking for updates..."));
    }
}
