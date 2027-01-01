use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Current USB connection mode reported by libimobiledevice / libirecovery / libusb.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DeviceMode {
    Disconnected,
    Normal,
    Recovery,
    Dfu,
    PwnedDfu,
    Unknown,
}

impl DeviceMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            DeviceMode::Disconnected => "Disconnected",
            DeviceMode::Normal => "Normal",
            DeviceMode::Recovery => "Recovery",
            DeviceMode::Dfu => "DFU",
            DeviceMode::PwnedDfu => "Pwned DFU",
            DeviceMode::Unknown => "Unknown",
        }
    }

    pub fn is_connected(&self) -> bool {
        !matches!(self, DeviceMode::Disconnected)
    }

    pub fn is_dfu_like(&self) -> bool {
        matches!(self, DeviceMode::Dfu | DeviceMode::PwnedDfu)
    }
}

/// Hardware family grouping matching surrealra1n's exact device handling branches.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ChipFamily {
    A7,
    A8,
    A8X,
    A11,
    A12,
    A13,
    Unknown,
}

impl ChipFamily {
    pub fn label(&self) -> &'static str {
        match self {
            ChipFamily::A7 => "Apple A7 (S5L8960)",
            ChipFamily::A8 => "Apple A8 (T7000)",
            ChipFamily::A8X => "Apple A8X (T7001)",
            ChipFamily::A11 => "Apple A11 Bionic (T8015)",
            ChipFamily::A12 => "Apple A12 Bionic (T8020)",
            ChipFamily::A13 => "Apple A13 Bionic (T8030)",
            ChipFamily::Unknown => "Unavailable",
        }
    }

    pub fn uses_home_button_dfu(&self) -> bool {
        matches!(self, ChipFamily::A7 | ChipFamily::A8 | ChipFamily::A8X)
    }

    pub fn requires_pico_usbliter8(&self) -> bool {
        matches!(self, ChipFamily::A12 | ChipFamily::A13)
    }
}

/// Visual form factor used strictly to select the right SVG silhouette.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DeviceFormFactor {
    None,
    IPhoneHome,
    IPhoneNotch,
    IPadHome,
    IPadModern,
    IPodTouch,
}

impl DeviceFormFactor {
    pub fn asset_key(&self) -> &'static str {
        match self {
            DeviceFormFactor::None => "disconnected",
            DeviceFormFactor::IPhoneHome => "iphone-home",
            DeviceFormFactor::IPhoneNotch => "iphone-notch",
            DeviceFormFactor::IPadHome => "ipad-home",
            DeviceFormFactor::IPadModern => "ipad-modern",
            DeviceFormFactor::IPodTouch => "ipod-touch",
        }
    }
}

/// Static hardware metadata extracted from surrealra1n.sh.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceCatalogEntry {
    pub product_type: &'static str,
    pub marketing_name: &'static str,
    pub board_id: &'static str,
    pub chip: ChipFamily,
    pub form_factor: DeviceFormFactor,
    pub has_baseband: bool,
    pub supported_by_surrealra1n: bool,
    pub support_notes: &'static str,
    pub supports_a7_1033_ota: bool,
    pub supports_sshrd_a12: bool,
    pub supports_mini4_ipados16: bool,
    pub supports_touch6_ios13_14: bool,
    pub supports_ios8_tethered: bool,
}

/// Live snapshot of a connected device. Any unavailable field is `None` and must
/// never be populated with fabricated values in the UI.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DeviceInfo {
    pub mode: DeviceMode,
    /// User-assigned name from lockdownd `DeviceName` (e.g. "sasha’s iPhone").
    pub device_name: Option<String>,
    /// Official hardware marketing model derived from `ProductType` (e.g. "iPhone 11 Pro Max").
    pub model_name: Option<String>,
    pub product_type: Option<String>,
    pub board_id: Option<String>,
    pub ios_version: Option<String>,
    pub build_number: Option<String>,
    pub cpu: Option<String>,
    pub chip_family: ChipFamily,
    pub ecid: Option<String>,
    pub udid: Option<String>,
    pub serial_number: Option<String>,
    pub ap_nonce: Option<String>,
    pub pwnd_tag: Option<String>,
    /// Raw DeviceColor / DeviceEnclosureColor code reported by lockdownd.
    pub device_color_code: Option<String>,
    /// Human-readable resolved enclosure color when reliably identified.
    pub enclosure_color: Option<String>,
    /// Local PNG asset key in `qrc:/assets/devices/<key>.png`.
    pub device_image_key: String,
    /// Screen aperture insets (top, right, bottom, left) as fractions 0.0..1.0.
    pub screen_inset_top: f32,
    pub screen_inset_right: f32,
    pub screen_inset_bottom: f32,
    pub screen_inset_left: f32,
    /// Screen corner radius as fraction of screen width.
    pub screen_corner_ratio: f32,
    pub detection_source: String,
    pub form_factor: DeviceFormFactor,
    pub supported_by_surrealra1n: bool,
    pub support_notes: String,
    pub has_baseband: Option<bool>,
    pub paired: Option<bool>,
    pub usb_vid: Option<u16>,
    pub usb_pid: Option<u16>,
    pub diagnostic_message: Option<String>,
    pub supports_a7_1033_ota: bool,
    pub supports_sshrd_a12: bool,
    pub supports_mini4_ipados16: bool,
    pub supports_touch6_ios13_14: bool,
}

impl DeviceInfo {
    /// Recovery queries can return a padded ECID and omit the model.
    pub fn same_device(&self, other: &Self) -> bool {
        fn id(d: &DeviceInfo) -> Option<u64> {
            let raw = d.ecid.as_deref()?;
            let hex = raw
                .strip_prefix("0x")
                .or_else(|| raw.strip_prefix("0X"))
                .unwrap_or(raw);
            u64::from_str_radix(hex, 16).ok().filter(|v| *v != 0)
        }
        id(self).is_some()
            && id(self) == id(other)
            && (other.product_type.is_none() || self.product_type == other.product_type)
    }
}

impl Default for DeviceInfo {
    fn default() -> Self {
        Self {
            mode: DeviceMode::Disconnected,
            device_name: None,
            model_name: None,
            product_type: None,
            board_id: None,
            ios_version: None,
            build_number: None,
            cpu: None,
            chip_family: ChipFamily::Unknown,
            ecid: None,
            udid: None,
            serial_number: None,
            ap_nonce: None,
            pwnd_tag: None,
            device_color_code: None,
            enclosure_color: None,
            device_image_key: String::new(),
            screen_inset_top: 0.03,
            screen_inset_right: 0.06,
            screen_inset_bottom: 0.03,
            screen_inset_left: 0.06,
            screen_corner_ratio: 0.12,
            detection_source: "none".to_string(),
            form_factor: DeviceFormFactor::None,
            supported_by_surrealra1n: false,
            support_notes: "No device detected.".to_string(),
            has_baseband: None,
            paired: None,
            usb_vid: None,
            usb_pid: None,
            diagnostic_message: None,
            supports_a7_1033_ota: false,
            supports_sshrd_a12: false,
            supports_mini4_ipados16: false,
            supports_touch6_ios13_14: false,
        }
    }
}

/// surrealra1n branch channel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BackendBranch {
    Stable,
    Development,
    Other,
    Unknown,
}

impl BackendBranch {
    pub fn as_str(&self) -> &'static str {
        match self {
            BackendBranch::Stable => "stable (main)",
            BackendBranch::Development => "development",
            BackendBranch::Other => "custom",
            BackendBranch::Unknown => "unknown",
        }
    }

    pub fn git_branch(&self) -> Option<&'static str> {
        match self {
            BackendBranch::Stable => Some("main"),
            BackendBranch::Development => Some("development"),
            _ => None,
        }
    }
}

/// Inspected metadata about the configured surrealra1n installation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BackendStatus {
    pub path: PathBuf,
    pub script_exists: bool,
    pub script_executable: bool,
    pub version: Option<String>,
    pub branch: BackendBranch,
    pub branch_name: Option<String>,
    pub commit_hash: Option<String>,
    pub commit_date: Option<String>,
    pub is_dirty: bool,
    pub has_rollback_backup: bool,
    pub rollback_version: Option<String>,
    pub latest_known_version: Option<String>,
    pub binaries_ready: bool,
    pub missing_binaries: Vec<String>,
    pub supported_cli_flags: Vec<String>,
    pub supports_mini4_ipados17: bool,
    pub error: Option<String>,
}

/// Compatibility classification for a device/operation/IPSW combination.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CompatibilityLevel {
    Compatible,
    Warning,
    Incompatible,
    Unknown,
}

impl CompatibilityLevel {
    pub fn as_str(&self) -> &'static str {
        match self {
            CompatibilityLevel::Compatible => "compatible",
            CompatibilityLevel::Warning => "warning",
            CompatibilityLevel::Incompatible => "incompatible",
            CompatibilityLevel::Unknown => "unknown",
        }
    }
}

/// Result of checking a device or IPSW against surrealra1n's real rules.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompatibilityReport {
    pub level: CompatibilityLevel,
    pub summary: String,
    pub details: Vec<String>,
}

/// Real operations exposed by surrealra1n.sh.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OperationKind {
    TetheredDowngrade,
    TetheredBoot,
    RestoreWithBlobs,
    RestoreA7To1033Ota,
    Mini4SpecialUpgrade,
    Touch6SpecialUpgrade,
    SshRamdiskA12,
    ClearBootAndRestoreFiles,
    ReinstallBackend,
    RollbackBackend,
    SwitchToDevelopment,
    SwitchToStable,
    InteractiveSession,
}

impl OperationKind {
    pub fn display_name(&self) -> &'static str {
        match self {
            OperationKind::TetheredDowngrade => "Tethered Downgrade",
            OperationKind::TetheredBoot => "Tethered Boot (Just Boot)",
            OperationKind::RestoreWithBlobs => "Restore with SHSH Blobs",
            OperationKind::RestoreA7To1033Ota => "Restore A7 to iOS 10.3.3 (OTA)",
            OperationKind::Mini4SpecialUpgrade => "iPad mini 4 iPadOS 16/17 Upgrade",
            OperationKind::Touch6SpecialUpgrade => "iPod touch 6 iOS 13/14 Upgrade",
            OperationKind::SshRamdiskA12 => "surrealSSHRD (A12/A13)",
            OperationKind::ClearBootAndRestoreFiles => "Clear Boot & Restore Files",
            OperationKind::ReinstallBackend => "Reinstall surrealra1n",
            OperationKind::RollbackBackend => "Rollback surrealra1n",
            OperationKind::SwitchToDevelopment => "Switch Backend to Development",
            OperationKind::SwitchToStable => "Switch Backend to Stable",
            OperationKind::InteractiveSession => "Interactive Backend Session",
        }
    }

    pub fn is_destructive(&self) -> bool {
        matches!(
            self,
            OperationKind::TetheredDowngrade
                | OperationKind::RestoreWithBlobs
                | OperationKind::RestoreA7To1033Ota
                | OperationKind::Mini4SpecialUpgrade
                | OperationKind::Touch6SpecialUpgrade
                | OperationKind::ClearBootAndRestoreFiles
                | OperationKind::ReinstallBackend
                | OperationKind::RollbackBackend
                | OperationKind::SwitchToDevelopment
                | OperationKind::SwitchToStable
        )
    }

    pub fn requires_device(&self) -> bool {
        matches!(
            self,
            OperationKind::TetheredDowngrade
                | OperationKind::TetheredBoot
                | OperationKind::RestoreWithBlobs
                | OperationKind::RestoreA7To1033Ota
                | OperationKind::Mini4SpecialUpgrade
                | OperationKind::Touch6SpecialUpgrade
                | OperationKind::SshRamdiskA12
        )
    }
}

/// Parameters supplied when launching an operation via the backend adapter.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OperationParams {
    pub target_ipsw: Option<PathBuf>,
    pub base_ipsw: Option<PathBuf>,
    pub donor_ipsw: Option<PathBuf>,
    pub shsh_path: Option<PathBuf>,
    pub target_version: Option<String>,
    pub skip_blob: bool,
    pub enable_jailbreak: bool,
    pub legacy_apfs_handling: bool,
    pub custom_menu_note: Option<String>,
}

/// Active operation lifecycle state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OperationState {
    Idle,
    Running,
    WaitingForUser,
    BackendExited,
    Succeeded,
    Failed,
    Cancelled,
}

impl OperationState {
    pub fn as_str(&self) -> &'static str {
        match self {
            OperationState::Idle => "Idle",
            OperationState::Running => "Running",
            OperationState::WaitingForUser => "Waiting for Input",
            OperationState::BackendExited => "Backend exited normally",
            OperationState::Succeeded => "Completed",
            OperationState::Failed => "Failed",
            OperationState::Cancelled => "Cancelled",
        }
    }

    pub fn is_active(&self) -> bool {
        matches!(
            self,
            OperationState::Running | OperationState::WaitingForUser
        )
    }
}

/// Recognized interactive prompt types parsed from surrealra1n PTY output.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum PromptKind {
    Password,
    YesNo {
        default_yes: Option<bool>,
    },
    PressEnter,
    PressAnyKey,
    MenuChoice {
        min: u32,
        max: u32,
        options: Vec<String>,
    },
    ExplicitYesConsent,
    FilePath {
        title: String,
    },
    TextInput,
    UnknownInteractive,
}

/// Structured interactive prompt extracted from the backend output stream.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InteractivePrompt {
    pub id: u64,
    pub kind: PromptKind,
    pub message: String,
    pub raw_line: String,
    pub is_sensitive: bool,
}

/// Parsed IPSW metadata read directly from BuildManifest.plist inside the ZIP archive.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IpswInfo {
    pub path: PathBuf,
    pub file_name: String,
    pub file_size_bytes: u64,
    pub product_version: Option<String>,
    pub product_build_version: Option<String>,
    pub supported_product_types: Vec<String>,
    pub sha1: Option<String>,
    pub sha256: Option<String>,
    pub valid_archive: bool,
    pub error: Option<String>,
}

/// System/backend dependency check entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DependencyItem {
    pub name: String,
    pub category: String,
    pub required: bool,
    pub installed: bool,
    pub version_or_detail: String,
    pub install_hint: String,
}

/// USB diagnostic entry for Settings / Tools diagnostics.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UsbDiagnosticItem {
    pub label: String,
    pub status: String,
    pub ok: bool,
    pub detail: String,
}

/// Log severity level.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LogLevel {
    Debug,
    Info,
    Warn,
    Error,
    Backend,
}

impl LogLevel {
    pub fn as_str(&self) -> &'static str {
        match self {
            LogLevel::Debug => "DEBUG",
            LogLevel::Info => "INFO",
            LogLevel::Warn => "WARN",
            LogLevel::Error => "ERROR",
            LogLevel::Backend => "BACKEND",
        }
    }
}

/// Single structured log record.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogEntry {
    pub timestamp: String,
    pub level: LogLevel,
    pub source: String,
    pub message: String,
}

/// Persistent application settings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppSettings {
    pub surrealra1n_path: String,
    pub preferred_branch: String,
    pub ipsw_directory: String,
    pub log_directory: String,
    pub theme: String,
    /// Material 3 Expressive accent palette key: "blue" | "indigo" | "teal" | "emerald" | "amber" | "rose" | "slate"
    #[serde(default = "default_accent_color")]
    pub accent_color: String,
    pub auto_save_logs: bool,
    pub legacy_apfs_handling: bool,
    pub max_log_files: usize,
}

fn default_accent_color() -> String {
    "indigo".to_string()
}

impl Default for AppSettings {
    fn default() -> Self {
        let base_data = directories::ProjectDirs::from("org", "rustra1n", "RustRa1n")
            .map(|d| d.data_local_dir().to_path_buf())
            .unwrap_or_else(|| PathBuf::from(".local/share/RustRa1n"));
        let home = directories::BaseDirs::new()
            .map(|d| d.home_dir().to_path_buf())
            .unwrap_or_else(|| PathBuf::from("."));

        Self {
            surrealra1n_path: home.join("surrealra1n").to_string_lossy().to_string(),
            preferred_branch: "main".to_string(),
            ipsw_directory: home.join("Downloads").to_string_lossy().to_string(),
            log_directory: base_data.join("logs").to_string_lossy().to_string(),
            theme: "dark".to_string(),
            accent_color: default_accent_color(),
            auto_save_logs: true,
            legacy_apfs_handling: false,
            max_log_files: 20,
        }
    }
}

/// Live signed firmware summary fetched from api.ipsw.me/v4 (never hardcoded).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SignedFirmwareEntry {
    pub version: String,
    pub build_id: String,
    pub size_bytes: u64,
    pub sha1: Option<String>,
    pub sha256: Option<String>,
    pub signed: bool,
    pub url: String,
}

/// Result of querying live IPSW signing status.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SigningStatusReport {
    pub product_type: String,
    pub fetched_at: String,
    pub signed_versions: Vec<SignedFirmwareEntry>,
    pub error: Option<String>,
}

/// Information about existing tethered boot artifacts stored by surrealra1n.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BootArtifactsInfo {
    pub ecid_hint_version: Option<String>,
    pub available_versions: Vec<String>,
    pub sshrd_available: bool,
    pub sshrd_version: Option<String>,
}
