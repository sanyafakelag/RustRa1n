//! Shared launch checks for the QML action model and the real PTY entry point.
use crate::backend_adapter::inspect_boot_artifacts;
use crate::dependency_checker::{command_path, HostPlatform};
use crate::ipsw_manager::check_compatibility;
use crate::models::*;

pub struct Preflight<'a> {
    pub device: &'a DeviceInfo,
    pub backend: &'a BackendStatus,
    pub platform: HostPlatform,
    pub params: &'a OperationParams,
    pub target: Option<&'a IpswInfo>,
    pub base: Option<&'a IpswInfo>,
    pub signing: Option<&'a SigningStatusReport>,
}

fn blocked(level: CompatibilityLevel, reason: &str) -> CompatibilityReport {
    CompatibilityReport {
        level,
        summary: reason.into(),
        details: vec![],
    }
}

impl Preflight<'_> {
    pub fn check(&self, op: OperationKind) -> CompatibilityReport {
        use CompatibilityLevel::*;
        use OperationKind::*;
        let b = self.backend;
        let mac = self.platform.is_macos();
        let mut result =
            check_compatibility(self.device, op, self.target, mac, b.supports_mini4_ipados17);
        if matches!(result.level, Incompatible | Unknown) {
            return result;
        }
        if !b.script_exists || !b.script_executable || !b.path.is_absolute() {
            return blocked(
                Unknown,
                "Select an executable surrealra1n installation in Settings",
            );
        }
        if !matches!(b.version.as_deref(), Some("v2.3.4" | "v2.4 beta 3")) {
            return blocked(
                Unknown,
                "No verified operation rules for this backend version",
            );
        }
        if self.platform == HostPlatform::Other || (!mac && !cfg!(target_arch = "x86_64")) {
            return blocked(Unknown, "Unverified backend platform or architecture");
        }
        if !mac
            && matches!(
                self.platform,
                HostPlatform::OtherLinux | HostPlatform::SuseLinux
            )
            && !["apt-get", "pacman", "dnf"]
                .iter()
                .any(|n| command_path(n).is_some())
        {
            return blocked(
                Unknown,
                "Backend package manager unverified. This version has no native zypper installer.",
            );
        }
        if command_path("bash").is_none() {
            return blocked(Unknown, "Bash is missing from PATH");
        }
        if self.params.legacy_apfs_handling
            && (mac
                || !b
                    .supported_cli_flags
                    .iter()
                    .any(|f| f == "--legacy-apfs-handling"))
        {
            return blocked(Incompatible, "Legacy APFS handling is unavailable here");
        }
        match op {
            RollbackBackend if !b.has_rollback_backup => {
                return blocked(Incompatible, "No rollback backup found")
            }
            SwitchToDevelopment if b.branch != BackendBranch::Stable => {
                return blocked(Unknown, "Requires the main branch")
            }
            SwitchToStable if b.branch != BackendBranch::Development => {
                return blocked(Unknown, "Requires the development branch")
            }
            _ => (),
        }
        if !op.requires_device() {
            return result;
        }
        let pt = self.device.product_type.as_deref().unwrap_or_default();
        if self.device.mode == DeviceMode::Unknown {
            return blocked(Unknown, "Unknown USB mode");
        }
        if op == TetheredBoot {
            let artifacts = inspect_boot_artifacts(&b.path, Some(pt), self.device.ecid.as_deref());
            if artifacts.available_versions.is_empty() {
                return blocked(Unknown, "No complete boot files for this model");
            }
            if artifacts
                .ecid_hint_version
                .is_some_and(|v| !artifacts.available_versions.contains(&v))
            {
                return blocked(
                    Unknown,
                    "Boot files for this device’s saved version are missing or incomplete",
                );
            }
        }
        if !op.is_destructive() {
            return result;
        }
        let Some(target) = self.target else {
            return blocked(Unknown, "Select a target IPSW");
        };
        let version = target.product_version.as_deref().unwrap_or_default();
        match op {
            RestoreWithBlobs => {
                let Some(path) = self.params.shsh_path.as_ref() else {
                    return blocked(Unknown, "Select a matching SHSH or SHSH2 file");
                };
                if !path.is_absolute()
                    || !path.extension().is_some_and(|x| {
                        x.eq_ignore_ascii_case("shsh") || x.eq_ignore_ascii_case("shsh2")
                    })
                    || !path
                        .metadata()
                        .is_ok_and(|m| m.is_file() && m.len() > 0 && m.len() <= 16 * 1024 * 1024)
                    || !plist::Value::from_file(path).ok().is_some_and(|v| {
                        v.as_dictionary().is_some_and(|d| {
                            ["ApImg4Ticket", "APTicket"].iter().any(|k| {
                                d.get(k)
                                    .and_then(|v| v.as_data())
                                    .is_some_and(|data| !data.is_empty())
                            })
                        })
                    })
                {
                    return blocked(Incompatible, "Invalid or unreadable SHSH ticket file");
                }
                result.level = Warning;
                result
                    .summary
                    .push_str(" · Ticket validity must be verified by the backend");
            }
            TetheredDowngrade => {
                let Some(base) = self.base else {
                    return blocked(Unknown, "Select a signed base IPSW");
                };
                if !base.valid_archive
                    || !base.supported_product_types.iter().any(|id| id == pt)
                    || target.product_build_version == base.product_build_version
                {
                    return blocked(
                        Incompatible,
                        "Base IPSW must match the model and differ from the target build",
                    );
                }
                let Some(report) = self
                    .signing
                    .filter(|r| r.product_type == pt && r.error.is_none())
                else {
                    return blocked(
                        Unknown,
                        "Check the base signing status on IPSW before launch",
                    );
                };
                if !report.signed_versions.iter().any(|s| {
                    s.signed
                        && Some(&s.version) == base.product_version.as_ref()
                        && Some(&s.build_id) == base.product_build_version.as_ref()
                }) {
                    return blocked(Incompatible, "Base build is not listed as signed");
                }
            }
            Mini4SpecialUpgrade
                if !(version.starts_with("16.") && !version.starts_with("16.7")
                    || b.supports_mini4_ipados17
                        && version.starts_with("17.")
                        && version
                            .split('.')
                            .nth(1)
                            .and_then(|s| s.parse::<u32>().ok())
                            .is_some_and(|n| n <= 7)) =>
            {
                return blocked(Incompatible, "Unsupported iPadOS version for this backend")
            }
            Touch6SpecialUpgrade if !(version.starts_with("13.") || version.starts_with("14.")) => {
                return blocked(Incompatible, "Requires iOS 13 or 14")
            }
            _ => (),
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{backend_adapter::inspect_backend, CompatibilityLevel::*, OperationKind::*};

    fn firmware(model: &str, version: &str, build: &str) -> IpswInfo {
        IpswInfo {
            path: format!("/test/{build}.ipsw").into(),
            file_name: format!("{build}.ipsw"),
            file_size_bytes: 32,
            product_version: Some(version.into()),
            product_build_version: Some(build.into()),
            supported_product_types: vec![model.into()],
            sha1: None,
            sha256: None,
            valid_archive: true,
            error: None,
        }
    }

    fn backend() -> BackendStatus {
        let mut b = inspect_backend(std::path::Path::new("/test/nonexistent"));
        b.script_exists = true;
        b.script_executable = true;
        b.version = Some("v2.3.4".into());
        b
    }
    fn phone(pt: &str) -> DeviceInfo {
        DeviceInfo {
            mode: DeviceMode::Normal,
            product_type: Some(pt.into()),
            ..Default::default()
        }
    }

    #[test]
    fn rejects_missing_or_unknown_inputs() {
        let mut b = backend();
        let device = phone("iPhone12,5");
        let p = OperationParams::default();
        let mut checks = Preflight {
            device: &device,
            params: &p,
            backend: &b,
            platform: HostPlatform::DebianLinux,
            target: None,
            base: None,
            signing: None,
        };
        for op in [RestoreWithBlobs, TetheredBoot, TetheredDowngrade] {
            assert_eq!(checks.check(op).level, Unknown);
        }
        for op in [
            RestoreA7To1033Ota,
            Mini4SpecialUpgrade,
            Touch6SpecialUpgrade,
            SshRamdiskA12,
            RollbackBackend,
        ] {
            assert_eq!(checks.check(op).level, Incompatible);
        }
        let target = firmware("iPhone12,5", "16.1", "20B82");
        checks.target = Some(&target);
        assert_eq!(checks.check(RestoreWithBlobs).level, Unknown);
        assert_eq!(checks.check(TetheredDowngrade).level, Unknown);
        let other = phone("iPhone99,1");
        checks.device = &other;
        assert_eq!(checks.check(RestoreWithBlobs).level, Unknown);
        assert_eq!(checks.check(InteractiveSession).level, Compatible);
        b.version = Some("unknown-build".into());
        assert_eq!(
            Preflight {
                backend: &b,
                device: &device,
                params: &p,
                platform: HostPlatform::FedoraLinux,
                target: Some(&target),
                base: None,
                signing: None
            }
            .check(InteractiveSession)
            .level,
            Unknown
        );
    }

    #[test]
    fn ota_checks_model_and_build() {
        let b = backend();
        let dev = phone("iPhone6,1");
        let params = OperationParams::default();
        let check = |target: &IpswInfo| {
            Preflight {
                backend: &b,
                platform: HostPlatform::ArchLinux,
                device: &dev,
                params: &params,
                target: Some(target),
                base: None,
                signing: None,
            }
            .check(RestoreA7To1033Ota)
            .level
        };
        assert_eq!(
            check(&firmware("iPhone6,2", "10.3.3", "14G60")),
            Incompatible
        );
        assert_eq!(
            check(&firmware("iPhone6,1", "10.3.3", "14G61")),
            Incompatible
        );
        assert_eq!(check(&firmware("iPhone6,1", "10.3.3", "14G60")), Compatible);
    }

    #[test]
    fn rejects_upstream_operation_exclusions() {
        let x = phone("iPhone10,3");
        assert_eq!(
            check_compatibility(&x, RestoreWithBlobs, None, false, false).level,
            Incompatible
        );
        for (pt, v, b) in [
            ("iPhone12,5", "18.0", "22A1"),
            ("iPhone6,1", "10.3.3", "14G60"),
            ("iPhone11,4", "14.1", "18A1"),
        ] {
            assert_eq!(
                check_compatibility(
                    &phone(pt),
                    TetheredDowngrade,
                    Some(&firmware(pt, v, b)),
                    false,
                    false
                )
                .level,
                Incompatible
            );
        }
    }

    #[test]
    fn requires_signed_base_for_this_product_and_build() {
        let b = backend();
        let dev = phone("iPhone12,5");
        let params = OperationParams::default();
        let target = firmware("iPhone12,5", "16.1", "20B82");
        let base = firmware("iPhone12,5", "17.3.1", "21D61");
        let check = |signing: &SigningStatusReport| {
            Preflight {
                backend: &b,
                platform: HostPlatform::ArchLinux,
                device: &dev,
                params: &params,
                target: Some(&target),
                base: Some(&base),
                signing: Some(signing),
            }
            .check(TetheredDowngrade)
            .level
        };
        let mut report = SigningStatusReport {
            product_type: "iPhone12,1".into(),
            fetched_at: String::new(),
            error: None,
            signed_versions: crate::ipsw_manager::parse_ipsw_me_signed(
                r#"{"firmwares":[{"version":"17.3.1","buildid":"21D61","signed":true}]}"#,
            )
            .unwrap(),
        };
        assert_eq!(check(&report), Unknown);
        report.product_type = "iPhone12,5".into();
        assert_eq!(check(&report), Compatible);
        report.signed_versions[0].build_id = "TEST".into();
        assert_eq!(check(&report), Incompatible);
        report.error = Some("offline".into());
        assert_eq!(check(&report), Unknown);
    }
}
