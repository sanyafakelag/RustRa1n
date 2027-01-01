use crate::device_catalog::lookup_device;
use crate::models::{
    CompatibilityLevel, CompatibilityReport, DeviceInfo, IpswInfo, OperationKind,
    SignedFirmwareEntry, SigningStatusReport,
};
use anyhow::{Context, Result};
use chrono::Local;
use sha1::Sha1;
use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Command;
use zip::ZipArchive;

/// Inspects an IPSW archive by reading `BuildManifest.plist` directly inside the ZIP.
pub fn inspect_ipsw(path: &Path, compute_hashes: bool) -> IpswInfo {
    let file_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("")
        .to_string();

    let Some(meta) = fs::metadata(path).ok().filter(|m| {
        m.is_file()
            && path
                .extension()
                .is_some_and(|x| x.eq_ignore_ascii_case("ipsw"))
    }) else {
        return IpswInfo {
            path: path.to_path_buf(),
            file_name,
            file_size_bytes: 0,
            product_version: None,
            product_build_version: None,
            supported_product_types: Vec::new(),
            sha1: None,
            sha256: None,
            valid_archive: false,
            error: Some("Select a readable .ipsw file.".to_string()),
        };
    };

    let file = match File::open(path) {
        Ok(f) => f,
        Err(err) => {
            return IpswInfo {
                path: path.to_path_buf(),
                file_name,
                file_size_bytes: meta.len(),
                product_version: None,
                product_build_version: None,
                supported_product_types: Vec::new(),
                sha1: None,
                sha256: None,
                valid_archive: false,
                error: Some(format!("Cannot open IPSW: {err}")),
            };
        }
    };

    let mut archive = match ZipArchive::new(file) {
        Ok(a) => a,
        Err(err) => {
            return IpswInfo {
                path: path.to_path_buf(),
                file_name,
                file_size_bytes: meta.len(),
                product_version: None,
                product_build_version: None,
                supported_product_types: Vec::new(),
                sha1: None,
                sha256: None,
                valid_archive: false,
                error: Some(format!("Invalid ZIP/IPSW archive: {err}")),
            };
        }
    };

    let mut manifest_bytes = Vec::new();
    let manifest_result = archive.by_name("BuildManifest.plist").and_then(|entry| {
        const LIMIT: u64 = 32 * 1024 * 1024;
        entry.take(LIMIT + 1).read_to_end(&mut manifest_bytes)?;
        if manifest_bytes.len() as u64 > LIMIT {
            return Err(zip::result::ZipError::UnsupportedArchive(
                "Manifest exceeds 32 MiB",
            ));
        }
        Ok(())
    });

    if let Err(err) = manifest_result {
        return IpswInfo {
            path: path.to_path_buf(),
            file_name,
            file_size_bytes: meta.len(),
            product_version: None,
            product_build_version: None,
            supported_product_types: Vec::new(),
            sha1: None,
            sha256: None,
            valid_archive: false,
            error: Some(format!("Cannot read BuildManifest.plist: {err}")),
        };
    }

    let (version, build, supported_types) = parse_build_manifest(&manifest_bytes);
    let valid_archive = version.as_deref().is_some_and(valid_version)
        && build
            .as_ref()
            .is_some_and(|b| !b.is_empty() && b.chars().all(|c| c.is_ascii_alphanumeric()))
        && !supported_types.is_empty();
    let (sha1, sha256) = if compute_hashes && valid_archive {
        match compute_checksums(path) {
            Ok((s1, s2)) => (Some(s1), Some(s2)),
            Err(_) => (None, None),
        }
    } else {
        (None, None)
    };

    IpswInfo {
        path: path.to_path_buf(),
        file_name,
        file_size_bytes: meta.len(),
        product_version: version,
        product_build_version: build,
        supported_product_types: supported_types,
        sha1,
        sha256,
        valid_archive,
        error: (!valid_archive).then(|| "Invalid or incomplete BuildManifest.plist".into()),
    }
}

fn valid_version(ver: &str) -> bool {
    (2..=4).contains(&ver.split('.').count())
        && ver
            .split('.')
            .all(|s| !s.is_empty() && s.bytes().all(|c| c.is_ascii_digit()))
}

pub fn parse_build_manifest(bytes: &[u8]) -> (Option<String>, Option<String>, Vec<String>) {
    let Ok(value) = plist::Value::from_reader(std::io::Cursor::new(bytes)) else {
        return (None, None, Vec::new());
    };
    let Some(dict) = value.as_dictionary() else {
        return (None, None, Vec::new());
    };

    let version = dict
        .get("ProductVersion")
        .and_then(|v| v.as_string())
        .map(|s| s.to_string());
    let build = dict
        .get("ProductBuildVersion")
        .and_then(|v| v.as_string())
        .map(|s| s.to_string());
    let supported = dict
        .get("SupportedProductTypes")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|item| item.as_string().map(|s| s.to_string()))
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();

    (version, build, supported)
}

pub fn compute_checksums(path: &Path) -> Result<(String, String)> {
    let mut file = File::open(path)
        .with_context(|| format!("Failed to open {} for checksum", path.display()))?;
    let mut sha1 = Sha1::new();
    let mut sha256 = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        sha1.update(&buf[..n]);
        sha256.update(&buf[..n]);
    }
    Ok((hex_lower(&sha1.finalize()), hex_lower(&sha256.finalize())))
}

fn hex_lower(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        use std::fmt::Write;
        let _ = write!(&mut s, "{b:02x}");
    }
    s
}

/// Scans a directory for `.ipsw` files (non-recursive) and inspects their manifests.
pub fn scan_ipsw_directory(dir: &Path) -> Vec<IpswInfo> {
    let Ok(rd) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut paths: Vec<PathBuf> = rd
        .filter_map(|e| e.ok().map(|x| x.path()))
        .filter(|p| {
            p.is_file()
                && p.extension()
                    .and_then(|e| e.to_str())
                    .map(|e| e.eq_ignore_ascii_case("ipsw"))
                    .unwrap_or(false)
        })
        .collect();
    paths.sort();
    paths.into_iter().map(|p| inspect_ipsw(&p, false)).collect()
}

/// Validates compatibility of a device, operation, and optional IPSW using the exact rules
/// extracted from surrealra1n.sh (including `sep_checker`, A12/A13 caveats, A7 10.3.3 OTA, etc.).
pub fn check_compatibility(
    device: &DeviceInfo,
    op: OperationKind,
    target_ipsw: Option<&IpswInfo>,
    is_macos: bool,
    dev_branch: bool,
) -> CompatibilityReport {
    let mut details = Vec::new();
    let mut level = CompatibilityLevel::Compatible;

    if !op.requires_device() {
        return CompatibilityReport {
            level,
            summary: "Interactive session".into(),
            details,
        };
    }
    if !is_macos
        && matches!(
            op,
            OperationKind::SshRamdiskA12
                | OperationKind::Touch6SpecialUpgrade
                | OperationKind::Mini4SpecialUpgrade
        )
    {
        return CompatibilityReport {
            level: CompatibilityLevel::Incompatible,
            summary: "This operation requires macOS".into(),
            details,
        };
    }
    if !device.mode.is_connected() {
        return CompatibilityReport {
            level: CompatibilityLevel::Unknown,
            summary: "No device connected".to_string(),
            details: vec![
                "Connect a supported Apple device via USB to verify compatibility.".to_string(),
            ],
        };
    }

    let Some(pt) = device.product_type.as_deref() else {
        return CompatibilityReport {
            level: CompatibilityLevel::Unknown,
            summary: "ProductType unavailable".into(),
            details,
        };
    };
    let Some(entry) = lookup_device(pt) else {
        return CompatibilityReport {
            level: CompatibilityLevel::Unknown,
            summary: format!("{pt} is outside the verified catalog"),
            details,
        };
    };
    if !entry.supported_by_surrealra1n {
        return CompatibilityReport {
            level: CompatibilityLevel::Incompatible,
            summary: format!("{} is not supported", entry.marketing_name),
            details: vec![entry.support_notes.into()],
        };
    }
    if !entry.support_notes.is_empty() {
        details.push(entry.support_notes.into());
    }
    if op == OperationKind::RestoreWithBlobs && matches!(pt, "iPhone10,3" | "iPhone10,6") {
        return CompatibilityReport {
            level: CompatibilityLevel::Incompatible,
            summary: "The backend excludes iPhone X from blob restores".into(),
            details,
        };
    }

    if op.is_destructive() {
        if let Some(ipsw) = target_ipsw {
            if !ipsw.valid_archive || !ipsw.supported_product_types.iter().any(|id| id == pt) {
                return CompatibilityReport {
                    level: CompatibilityLevel::Incompatible,
                    summary: format!("Invalid IPSW or model mismatch for {pt}"),
                    details,
                };
            }
            if !ipsw.product_version.as_deref().is_some_and(valid_version)
                || ipsw.product_build_version.is_none()
            {
                return CompatibilityReport {
                    level: CompatibilityLevel::Unknown,
                    summary: "Incomplete firmware metadata".into(),
                    details,
                };
            }
        }
    }
    match op {
        OperationKind::SshRamdiskA12 => {
            if !entry.supports_sshrd_a12 {
                return CompatibilityReport {
                    level: CompatibilityLevel::Incompatible,
                    summary: format!(
                        "surrealSSHRD is only for A12/A13 iPhone/iPad11 ({pt} unsupported)"
                    ),
                    details: vec![
                        "surrealra1n.sh restricts sshrd_a12 to iPhone11*, iPhone12*, and iPad11*."
                            .to_string(),
                    ],
                };
            }
        }
        OperationKind::Mini4SpecialUpgrade => {
            if !entry.supports_mini4_ipados16 {
                return CompatibilityReport {
                    level: CompatibilityLevel::Incompatible,
                    summary: "Only available for iPad mini 4 (Wi-Fi, iPad5,1)".to_string(),
                    details: Vec::new(),
                };
            }
            if dev_branch {
                details.push(
                    "Development branch enables experimental iPadOS 16/17 support for iPad5,1."
                        .to_string(),
                );
            } else {
                details.push("Stable branch supports iPadOS 16 (16.7.x disabled).".to_string());
            }
            level = CompatibilityLevel::Warning;
        }
        OperationKind::Touch6SpecialUpgrade => {
            if !entry.supports_touch6_ios13_14 {
                return CompatibilityReport {
                    level: CompatibilityLevel::Incompatible,
                    summary: "Only available for iPod touch 6 (iPod7,1)".to_string(),
                    details: Vec::new(),
                };
            }
            level = CompatibilityLevel::Warning;
        }
        OperationKind::RestoreA7To1033Ota => {
            if !entry.supports_a7_1033_ota {
                return CompatibilityReport {
                    level: CompatibilityLevel::Incompatible,
                    summary: format!("iOS 10.3.3 OTA restore not available for {pt}"),
                    details: vec![
                        "Supported only on iPhone6,1, iPhone6,2, iPad4,1–iPad4,5.".to_string()
                    ],
                };
            }
            if let Some(ipsw) = target_ipsw {
                let ver_ok = ipsw.product_version.as_deref() == Some("10.3.3");
                let build_ok = ipsw.product_build_version.as_deref() == Some("14G60");
                if !ver_ok || !build_ok {
                    return CompatibilityReport {
                        level: CompatibilityLevel::Incompatible,
                        summary: "Requires exact iOS 10.3.3 (build 14G60) IPSW".to_string(),
                        details: vec![format!(
                            "Selected IPSW is {} ({}).",
                            ipsw.product_version.as_deref().unwrap_or("unknown"),
                            ipsw.product_build_version.as_deref().unwrap_or("unknown")
                        )],
                    };
                }
            } else {
                return CompatibilityReport {
                    level: CompatibilityLevel::Unknown,
                    summary: "Select iOS 10.3.3 (14G60) IPSW to validate".to_string(),
                    details,
                };
            }
        }
        OperationKind::TetheredDowngrade => {
            if entry.chip == crate::models::ChipFamily::A7 && !is_macos {
                level = CompatibilityLevel::Warning;
                details.push(
                    "A7 pwning on Linux may be unreliable; macOS is recommended by surrealra1n."
                        .to_string(),
                );
            }
            if let Some(ipsw) = target_ipsw {
                if let Some(ver) = ipsw.product_version.as_deref() {
                    use crate::ChipFamily::*;
                    let major = ver
                        .split('.')
                        .next()
                        .and_then(|v| v.parse::<u32>().ok())
                        .unwrap_or_default();
                    if (entry.chip == A7
                        && ver == "10.3.3"
                        && ipsw.product_build_version.as_deref() == Some("14G60"))
                        || (matches!(entry.chip, A12 | A13) && matches!(major, 18 | 26 | 27))
                        || (entry.chip == A12 && matches!(major, 12 | 13))
                        || (pt == "iPhone11,4" && ver.starts_with("14.1"))
                        || (pt.starts_with("iPad5,")
                            && ["13.1", "13.2", "13.3"].iter().any(|v| ver.starts_with(v)))
                        || ver.starts_with("8.3")
                        || ver.starts_with("8.4")
                    {
                        return CompatibilityReport {
                            level: CompatibilityLevel::Incompatible,
                            summary: format!(
                                "Backend excludes a tethered downgrade to {ver} on {pt}"
                            ),
                            details,
                        };
                    }
                    if !(7..=17).contains(&major) {
                        return CompatibilityReport {
                            level: CompatibilityLevel::Unknown,
                            summary: "No verified downgrade rule for this release".into(),
                            details,
                        };
                    }
                    if (ver.starts_with("13.") || ver.starts_with("14.") || ver.starts_with("15."))
                        && (pt.starts_with("iPhone12,") || pt.starts_with("iPad12,"))
                    {
                        return CompatibilityReport {
                            level: CompatibilityLevel::Incompatible,
                            summary: "iOS 15 and lower downgrades are broken on A13".to_string(),
                            details: vec!["surrealra1n explicitly aborts A13 downgrades to iOS 13–15 (use iOS 16+).".to_string()],
                        };
                    }
                    if ver.starts_with("8.") && !entry.supports_ios8_tethered {
                        return CompatibilityReport {
                            level: CompatibilityLevel::Incompatible,
                            summary: format!("iOS 8 tethered restore is not supported on {pt}"),
                            details: Vec::new(),
                        };
                    }
                    if ver.starts_with("8.") && !is_macos {
                        level = CompatibilityLevel::Warning;
                        details
                            .push("iOS 8 jailbreak option is not supported on Linux.".to_string());
                    }
                }
            } else {
                return CompatibilityReport {
                    level: CompatibilityLevel::Unknown,
                    summary: "Select a target and base IPSW".into(),
                    details,
                };
            }
        }
        OperationKind::RestoreWithBlobs => {
            if let Some(ipsw) = target_ipsw {
                if let Some(ver) = ipsw.product_version.as_deref() {
                    let sep = check_sep_compatibility(pt, ver, is_macos);
                    return sep;
                }
            } else {
                return CompatibilityReport {
                    level: CompatibilityLevel::Unknown,
                    summary: "Select a target IPSW and matching ticket".into(),
                    details,
                };
            }
        }
        _ => {}
    }

    let summary = match level {
        CompatibilityLevel::Compatible => format!("{} is compatible", entry.marketing_name),
        CompatibilityLevel::Warning => format!("{} compatible with notes", entry.marketing_name),
        CompatibilityLevel::Incompatible => format!("{} is incompatible", entry.marketing_name),
        CompatibilityLevel::Unknown => "Compatibility unknown".to_string(),
    };

    CompatibilityReport {
        level,
        summary,
        details,
    }
}

/// Direct port of `sep_checker()` from surrealra1n.sh.
pub fn check_sep_compatibility(pt: &str, ver: &str, is_macos: bool) -> CompatibilityReport {
    let is_a7_a8 = pt.starts_with("iPhone6,")
        || pt.starts_with("iPhone7,")
        || pt == "iPad5,1"
        || pt == "iPad5,2"
        || pt.starts_with("iPod7,")
        || matches!(
            pt,
            "iPad4,1" | "iPad4,2" | "iPad4,3" | "iPad4,4" | "iPad4,5"
        );

    if pt.starts_with("iPhone6,")
        && (ver.starts_with("8.0") || ver.starts_with("8.1") || ver.starts_with("8.2"))
        && is_macos
    {
        return CompatibilityReport {
            level: CompatibilityLevel::Warning,
            summary: "SEP incompatible (experimental untether on macOS)".to_string(),
            details: vec![
                "Touch ID, passcode, password-protected Wi-Fi, and battery life are affected."
                    .to_string(),
            ],
        };
    }

    if is_a7_a8
        && (ver.starts_with("7.")
            || ver.starts_with("8.")
            || ver.starts_with("9.")
            || ver.starts_with("10.0")
            || ver.starts_with("11.0")
            || ver.starts_with("11.1")
            || ver.starts_with("11.2"))
    {
        return CompatibilityReport {
            level: CompatibilityLevel::Incompatible,
            summary: format!("SEP incompatible for {pt} on iOS {ver}"),
            details: vec!["surrealra1n aborts SHSH restores for this version.".to_string()],
        };
    }

    if pt.starts_with("iPhone6,") && ver.starts_with("10.1") {
        return CompatibilityReport {
            level: CompatibilityLevel::Warning,
            summary: "SEP compatible, Touch ID will break".to_string(),
            details: Vec::new(),
        };
    }

    if (pt.starts_with("iPhone7,") || pt == "iPad5,1" || pt == "iPad5,2")
        && (ver.starts_with("10.1") || ver.starts_with("10.2") || ver.starts_with("10.3"))
    {
        return CompatibilityReport {
            level: CompatibilityLevel::Warning,
            summary: "SEP compatible with caveats".to_string(),
            details: vec![
                "Touch ID will break; boot may take 3–5 minutes and hang during Setup.".to_string(),
            ],
        };
    }

    if pt.starts_with("iPad5,") && ver.starts_with("13.") {
        return CompatibilityReport {
            level: CompatibilityLevel::Warning,
            summary: "SEP compatible with caveats".to_string(),
            details: vec!["Touch ID breaks; slow boot and likely deep sleep issues.".to_string()],
        };
    }

    if (pt == "iPad5,1" || pt == "iPad5,2")
        && (ver.starts_with("11.3") || ver.starts_with("11.4") || ver.starts_with("12."))
    {
        return CompatibilityReport {
            level: CompatibilityLevel::Warning,
            summary: "SEP compatible, Touch ID will break".to_string(),
            details: Vec::new(),
        };
    }

    if (pt == "iPad5,3" || pt == "iPad5,4")
        && (ver.starts_with("8.")
            || ver.starts_with("9.")
            || ver.starts_with("10.")
            || ver.starts_with("11.")
            || ver.starts_with("12."))
    {
        return CompatibilityReport {
            level: CompatibilityLevel::Incompatible,
            summary: format!("SEP incompatible for iPad Air 2 on iOS {ver}"),
            details: vec!["surrealra1n aborts SHSH restores for this version.".to_string()],
        };
    }

    if pt.starts_with("iPhone10,") {
        if ver.starts_with("11.")
            || ver.starts_with("12.")
            || ver.starts_with("13.")
            || ver.starts_with("14.0")
            || ver.starts_with("14.1")
            || ver.starts_with("14.2")
        {
            return CompatibilityReport {
                level: CompatibilityLevel::Incompatible,
                summary: format!("SEP incompatible for {pt} on iOS {ver}"),
                details: vec!["surrealra1n aborts SHSH restores below iOS 14.3 on A11.".to_string()],
            };
        }
        if ver.starts_with("14.") || ver.starts_with("15.") {
            return CompatibilityReport {
                level: CompatibilityLevel::Warning,
                summary: "SEP partially incompatible".to_string(),
                details: vec![
                    "Device will be unable to activate after restore; other features may break."
                        .to_string(),
                ],
            };
        }
    }

    CompatibilityReport {
        level: CompatibilityLevel::Compatible,
        summary: format!("SEP compatible for {pt} on iOS {ver}"),
        details: Vec::new(),
    }
}

/// Fetches live IPSW signing status from `api.ipsw.me/v4/ipsw/device/<ProductType>`.
/// Never uses hardcoded signed versions and never fails hard when offline.
pub fn fetch_signing_status(product_type: &str) -> SigningStatusReport {
    let pt = product_type.trim();
    let timestamp = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();

    if pt.is_empty() || !pt.chars().all(|c| c.is_ascii_alphanumeric() || c == ',') {
        return SigningStatusReport {
            product_type: pt.to_string(),
            fetched_at: timestamp,
            signed_versions: Vec::new(),
            error: Some("Invalid ProductType identifier.".to_string()),
        };
    }

    let url = format!("https://api.ipsw.me/v4/device/{pt}?type=ipsw");
    let out = Command::new("curl")
        .args([
            "-q",
            "-fsS",
            "--max-filesize",
            "8388608",
            "--max-time",
            "8",
            "-H",
            "accept: application/json",
            &url,
        ])
        .output();

    let Ok(output) = out else {
        return SigningStatusReport {
            product_type: pt.to_string(),
            fetched_at: timestamp,
            signed_versions: Vec::new(),
            error: Some("curl is not available to query api.ipsw.me.".to_string()),
        };
    };

    if !output.status.success() {
        return SigningStatusReport {
            product_type: pt.to_string(),
            fetched_at: timestamp,
            signed_versions: Vec::new(),
            error: Some("Unable to reach api.ipsw.me (network/timeout error).".to_string()),
        };
    }

    let body = String::from_utf8_lossy(&output.stdout);
    let parsed = serde_json::from_str::<serde_json::Value>(&body).ok();
    let result = if parsed.as_ref().and_then(|v| v["identifier"].as_str()) != Some(pt) {
        Err("Signing response has a missing or different ProductType".into())
    } else {
        parse_ipsw_me_signed(&body)
    };
    match result {
        Ok(entries) => SigningStatusReport {
            product_type: pt.to_string(),
            fetched_at: timestamp,
            signed_versions: entries,
            error: None,
        },
        Err(err) => SigningStatusReport {
            product_type: pt.to_string(),
            fetched_at: timestamp,
            signed_versions: Vec::new(),
            error: Some(err),
        },
    }
}

pub fn parse_ipsw_me_signed(
    json_text: &str,
) -> std::result::Result<Vec<SignedFirmwareEntry>, String> {
    let val: serde_json::Value = serde_json::from_str(json_text)
        .map_err(|e| format!("Invalid JSON from api.ipsw.me: {e}"))?;
    let arr = val
        .get("firmwares")
        .and_then(|v| v.as_array())
        .ok_or_else(|| "Missing 'firmwares' array in api.ipsw.me response.".to_string())?;

    let mut out = Vec::new();
    for item in arr {
        let signed = item
            .get("signed")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        if !signed {
            continue;
        }
        let version = item
            .get("version")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let build_id = item
            .get("buildid")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let size_bytes = item.get("filesize").and_then(|v| v.as_u64()).unwrap_or(0);
        let sha1 = item
            .get("sha1sum")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());
        let sha256 = item
            .get("sha256sum")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());
        let url = item
            .get("url")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        if valid_version(&version) && !build_id.is_empty() {
            out.push(SignedFirmwareEntry {
                version,
                build_id,
                size_bytes,
                sha1,
                sha256,
                signed,
                url,
            });
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{ChipFamily, DeviceFormFactor, DeviceMode};

    #[test]
    fn parses_xml_build_manifest() {
        let xml = br#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>ProductVersion</key><string>16.7.16</string>
  <key>ProductBuildVersion</key><string>20H390</string>
  <key>SupportedProductTypes</key>
  <array><string>iPhone10,3</string><string>iPhone10,6</string></array>
</dict>
</plist>"#;
        let (ver, build, types) = parse_build_manifest(xml);
        assert_eq!(ver.as_deref(), Some("16.7.16"));
        assert_eq!(build.as_deref(), Some("20H390"));
        assert_eq!(types, vec!["iPhone10,3", "iPhone10,6"]);
    }

    #[test]
    fn rejects_unsupported_ipad_mini_3() {
        let dev = DeviceInfo {
            mode: DeviceMode::Normal,
            product_type: Some("iPad4,7".to_string()),
            chip_family: ChipFamily::A7,
            form_factor: DeviceFormFactor::IPadHome,
            ..DeviceInfo::default()
        };
        let report =
            check_compatibility(&dev, OperationKind::TetheredDowngrade, None, false, false);
        assert_eq!(report.level, CompatibilityLevel::Incompatible);
    }

    #[test]
    fn rejects_a13_ios15_downgrade() {
        let dev = DeviceInfo {
            mode: DeviceMode::Normal,
            product_type: Some("iPhone12,1".to_string()),
            chip_family: ChipFamily::A13,
            form_factor: DeviceFormFactor::IPhoneNotch,
            ..DeviceInfo::default()
        };
        let ipsw = IpswInfo {
            path: PathBuf::from("test.ipsw"),
            file_name: "test.ipsw".to_string(),
            file_size_bytes: 100,
            product_version: Some("15.6".to_string()),
            product_build_version: Some("19G71".to_string()),
            supported_product_types: vec!["iPhone12,1".to_string()],
            sha1: None,
            sha256: None,
            valid_archive: true,
            error: None,
        };
        let report = check_compatibility(
            &dev,
            OperationKind::TetheredDowngrade,
            Some(&ipsw),
            false,
            false,
        );
        assert_eq!(report.level, CompatibilityLevel::Incompatible);
    }

    #[test]
    fn enforces_macos_for_sshrd_a12() {
        let dev = DeviceInfo {
            mode: DeviceMode::Normal,
            product_type: Some("iPhone11,8".to_string()),
            chip_family: ChipFamily::A12,
            form_factor: DeviceFormFactor::IPhoneNotch,
            ..DeviceInfo::default()
        };
        let linux = check_compatibility(&dev, OperationKind::SshRamdiskA12, None, false, false);
        assert_eq!(linux.level, CompatibilityLevel::Incompatible);
        let mac = check_compatibility(&dev, OperationKind::SshRamdiskA12, None, true, false);
        assert_eq!(mac.level, CompatibilityLevel::Compatible);
    }

    #[test]
    fn matches_sep_checker_rules() {
        assert_eq!(
            check_sep_compatibility("iPhone10,6", "14.2", false).level,
            CompatibilityLevel::Incompatible
        );
        assert_eq!(
            check_sep_compatibility("iPhone10,6", "14.3", false).level,
            CompatibilityLevel::Warning
        );
        assert_eq!(
            check_sep_compatibility("iPad5,3", "12.5.8", false).level,
            CompatibilityLevel::Incompatible
        );
    }

    #[test]
    fn parses_ipsw_me_signed_only() {
        let sample = r#"{
            "firmwares": [
                {"version":"18.7.1","buildid":"22H31","filesize":7000000000,"signed":true,"url":"https://example.com/1.ipsw"},
                {"version":"17.3.1","buildid":"21D61","filesize":6000000000,"signed":false,"url":"https://example.com/2.ipsw"}
            ]
        }"#;
        let signed = parse_ipsw_me_signed(sample).expect("parse ok");
        assert_eq!(signed.len(), 1);
        assert_eq!(signed[0].version, "18.7.1");
        assert_eq!(signed[0].build_id, "22H31");
    }
}
