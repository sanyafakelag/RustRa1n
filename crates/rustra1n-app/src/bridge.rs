use cxx_qt::CxxQtType;
use cxx_qt_lib::QString;
use rustra1n_core::backend_adapter::{inspect_backend, inspect_boot_artifacts};
use rustra1n_core::dependency_checker::{check_all_dependencies, command_path, HostPlatform};
use rustra1n_core::device_manager::{detect_device_with_backend, diagnostics_for, DeviceWatcher};
use rustra1n_core::ipsw_manager::{
    compute_checksums, fetch_signing_status, inspect_ipsw, scan_ipsw_directory,
};
use rustra1n_core::logging::AppLogger;
use rustra1n_core::models::{
    AppSettings, BackendBranch, DeviceInfo, IpswInfo, OperationKind, OperationParams, PromptKind,
};
use rustra1n_core::operation_manager::OperationManager;
use rustra1n_core::settings::{load_settings, save_settings};
use rustra1n_core::{preflight::Preflight, BackendStatus, CompatibilityLevel, SigningStatusReport};
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        include!("application_icon.h");
        #[rust_name = "apply_application_icon"]
        fn applyRustRa1nIcon() -> bool;
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(QString, device_name)]
        #[qproperty(QString, device_image_key)]
        #[qproperty(QString, device_color)]
        #[qproperty(QString, action_status)]
        #[qproperty(QString, setting_accent)]
        #[qproperty(QString, notification)]
        #[qproperty(QString, signing_text)]
        #[qproperty(QString, log_text)]
        #[qproperty(QString, boot_check)]
        #[qproperty(bool, pwned_confirmed)]
        #[qproperty(bool, session_device_matches)]
        #[qproperty(bool, recovery_available)]
        #[qproperty(bool, hardware_prompt)]
        #[qproperty(QString, stages_json)]
        #[qproperty(QString, recovery_status)]
        #[qproperty(QString, recovery_issue)]
        #[qproperty(QString, boot_choice)]
        #[qproperty(QString, exit_status)]
        // Device telemetry
        #[qproperty(bool, device_connected)]
        #[qproperty(QString, device_mode)]
        #[qproperty(QString, device_model_name)]
        #[qproperty(QString, device_product_type)]
        #[qproperty(QString, device_board_id)]
        #[qproperty(QString, device_ios_version)]
        #[qproperty(QString, device_build_number)]
        #[qproperty(QString, device_cpu)]
        #[qproperty(QString, device_ecid)]
        #[qproperty(QString, device_udid)]
        #[qproperty(QString, device_ap_nonce)]
        #[qproperty(QString, device_form_factor)]
        #[qproperty(QString, device_detection_source)]
        #[qproperty(bool, device_supported)]
        #[qproperty(QString, device_support_notes)]
        #[qproperty(QString, device_diagnostic_message)]
        // Compatibility
        #[qproperty(QString, downgrade_compat_level)]
        #[qproperty(QString, downgrade_compat_summary)]
        #[qproperty(QString, downgrade_compat_details)]
        #[qproperty(QString, restore_compat_level)]
        #[qproperty(QString, restore_compat_summary)]
        // Boot / SSHRD artifacts
        #[qproperty(QString, boot_ecid_hint)]
        #[qproperty(QString, boot_available_versions)]
        #[qproperty(bool, sshrd_available)]
        #[qproperty(QString, sshrd_version)]
        // IPSW selection & library
        #[qproperty(QString, target_ipsw_path)]
        #[qproperty(QString, target_ipsw_meta)]
        #[qproperty(QString, target_ipsw_version)]
        #[qproperty(QString, target_ipsw_build)]
        #[qproperty(bool, target_ipsw_valid)]
        #[qproperty(QString, target_ipsw_hashes)]
        #[qproperty(QString, base_ipsw_path)]
        #[qproperty(QString, base_ipsw_meta)]
        #[qproperty(QString, base_ipsw_version)]
        #[qproperty(QString, base_ipsw_build)]
        #[qproperty(bool, base_ipsw_valid)]
        #[qproperty(QString, shsh_path)]
        #[qproperty(QString, ipsw_library_json)]
        // Backend status
        #[qproperty(bool, backend_ready)]
        #[qproperty(bool, backend_is_dev)]
        #[qproperty(bool, backend_has_rollback)]
        #[qproperty(bool, backend_supports_mini4_17)]
        #[qproperty(QString, backend_version)]
        #[qproperty(QString, backend_branch_label)]
        #[qproperty(QString, backend_commit)]
        #[qproperty(QString, backend_binaries_status)]
        #[qproperty(QString, backend_error)]
        // Active operation
        #[qproperty(bool, operation_active)]
        #[qproperty(QString, operation_name)]
        #[qproperty(QString, operation_state)]
        #[qproperty(QString, operation_stage)]
        #[qproperty(QString, operation_expected_flow)]
        #[qproperty(f32, operation_progress)]
        #[qproperty(QString, operation_elapsed_text)]
        #[qproperty(bool, operation_critical)]
        #[qproperty(bool, operation_interactive_fallback)]
        #[qproperty(QString, operation_output)]
        #[qproperty(QString, operation_error)]
        // Prompt dialog state
        #[qproperty(bool, prompt_active)]
        #[qproperty(QString, prompt_kind)]
        #[qproperty(QString, prompt_message)]
        #[qproperty(QString, prompt_options_json)]
        #[qproperty(bool, prompt_sensitive)]
        // Settings & diagnostics
        #[qproperty(QString, setting_backend_path)]
        #[qproperty(QString, setting_ipsw_dir)]
        #[qproperty(QString, setting_theme)]
        #[qproperty(bool, setting_legacy_apfs)]
        #[qproperty(QString, current_log_file)]
        #[qproperty(QString, dependencies_json)]
        #[qproperty(QString, usb_diagnostics_json)]
        type RustRa1nController = super::RustRa1nControllerRust;

        #[qinvokable]
        fn change_accent(self: Pin<&mut RustRa1nController>, value: &QString);

        #[qinvokable]
        fn query_signing(self: Pin<&mut RustRa1nController>);

        #[qinvokable]
        fn poll_state(self: Pin<&mut RustRa1nController>);

        #[qinvokable]
        fn refresh_device(self: Pin<&mut RustRa1nController>);

        #[qinvokable]
        fn refresh_backend(self: Pin<&mut RustRa1nController>);

        #[qinvokable]
        fn refresh_dependencies(self: Pin<&mut RustRa1nController>);

        #[qinvokable]
        fn refresh_diagnostics(self: Pin<&mut RustRa1nController>);

        #[qinvokable]
        fn select_target_ipsw(self: Pin<&mut RustRa1nController>, raw_path: &QString);

        #[qinvokable]
        fn clear_target_ipsw(self: Pin<&mut RustRa1nController>);

        #[qinvokable]
        fn select_base_ipsw(self: Pin<&mut RustRa1nController>, raw_path: &QString);

        #[qinvokable]
        fn clear_base_ipsw(self: Pin<&mut RustRa1nController>);

        #[qinvokable]
        fn select_shsh_file(self: Pin<&mut RustRa1nController>, raw_path: &QString);

        #[qinvokable]
        fn clear_shsh_file(self: Pin<&mut RustRa1nController>);

        #[qinvokable]
        fn verify_target_ipsw_checksums(self: Pin<&mut RustRa1nController>);

        #[qinvokable]
        fn scan_ipsw_folder(self: Pin<&mut RustRa1nController>);

        #[qinvokable]
        fn enter_recovery(self: Pin<&mut RustRa1nController>);
        #[qinvokable]
        fn transcript(self: &RustRa1nController) -> QString;
        #[qinvokable]
        fn start_operation(self: Pin<&mut RustRa1nController>, op_key: &QString) -> bool;

        #[qinvokable]
        fn send_operation_input(
            self: Pin<&mut RustRa1nController>,
            value: &QString,
            sensitive: bool,
        );

        #[qinvokable]
        fn cancel_operation(self: Pin<&mut RustRa1nController>, force: bool);

        #[qinvokable]
        fn set_backend_path(self: Pin<&mut RustRa1nController>, raw_path: &QString);

        #[qinvokable]
        fn set_ipsw_dir(self: Pin<&mut RustRa1nController>, raw_path: &QString);

        #[qinvokable]
        fn set_theme(self: Pin<&mut RustRa1nController>, theme: &QString);

        #[qinvokable]
        fn set_legacy_apfs(self: Pin<&mut RustRa1nController>, enabled: bool);

        #[qinvokable]
        fn export_logs(self: Pin<&mut RustRa1nController>, raw_path: &QString);

        #[qinvokable]
        fn copy_logs(self: Pin<&mut RustRa1nController>);

        #[qinvokable]
        fn copy_to_clipboard(self: Pin<&mut RustRa1nController>, text: &QString);

        #[qinvokable]
        fn clear_logs(self: Pin<&mut RustRa1nController>);
    }

    impl cxx_qt::Initialize for RustRa1nController {}
}

struct SharedState {
    settings: AppSettings,
    logger: AppLogger,
    op_manager: OperationManager,
    latest_device: Arc<Mutex<DeviceInfo>>,
    device_dirty: Arc<Mutex<bool>>,
    watcher: Option<DeviceWatcher>,
    target_ipsw: Option<IpswInfo>,
    base_ipsw: Option<IpswInfo>,
    last_hashes: Arc<Mutex<Option<String>>>,
    last_output_len: usize,
    session_device: DeviceInfo,
    recovery: Arc<Mutex<String>>,
    last_prompt_id: u64,
    displayed: DeviceInfo,
    backend: Option<BackendStatus>,
    signing: Option<(Instant, SigningStatusReport)>,
    pending_signing: Arc<Mutex<Option<SigningStatusReport>>>,
    log_revision: u64,
}

impl Default for SharedState {
    fn default() -> Self {
        let settings = load_settings(None);
        let logger = AppLogger::new(
            PathBuf::from(&settings.log_directory),
            settings.auto_save_logs,
            settings.max_log_files,
        );
        logger.info(
            "app",
            concat!("RustRa1n ", env!("CARGO_PKG_VERSION"), " initialized"),
        );
        let op_manager = OperationManager::new(logger.clone());
        let latest_device = Arc::new(Mutex::new(DeviceInfo::default()));
        let device_dirty = Arc::new(Mutex::new(true));

        let dev_ref = Arc::clone(&latest_device);
        let dirty_ref = Arc::clone(&device_dirty);
        let backend_path = Some(PathBuf::from(&settings.surrealra1n_path));
        let observer = op_manager.clone();
        let watcher =
            DeviceWatcher::start(Duration::from_millis(1200), backend_path, move |info| {
                observer.observe_usb(&info);
                if let Ok(mut g) = dev_ref.lock() {
                    *g = info;
                }
                if let Ok(mut d) = dirty_ref.lock() {
                    *d = true;
                }
            });

        Self {
            settings,
            logger,
            op_manager,
            latest_device,
            device_dirty,
            watcher: Some(watcher),
            target_ipsw: None,
            base_ipsw: None,
            last_hashes: Arc::new(Mutex::new(None)),
            last_output_len: usize::MAX,
            session_device: DeviceInfo::default(),
            recovery: Default::default(),
            last_prompt_id: 0,
            displayed: DeviceInfo::default(),
            backend: None,
            signing: None,
            pending_signing: Arc::default(),
            log_revision: 0,
        }
    }
}

pub struct RustRa1nControllerRust {
    state: SharedState,

    // Device telemetry
    device_name: QString,
    device_image_key: QString,
    device_color: QString,
    action_status: QString,
    setting_accent: QString,
    notification: QString,
    signing_text: QString,
    log_text: QString,
    boot_check: QString,
    pwned_confirmed: bool,
    session_device_matches: bool,
    recovery_available: bool,
    hardware_prompt: bool,
    stages_json: QString,
    recovery_status: QString,
    recovery_issue: QString,
    boot_choice: QString,
    exit_status: QString,
    device_connected: bool,
    device_mode: QString,
    device_model_name: QString,
    device_product_type: QString,
    device_board_id: QString,
    device_ios_version: QString,
    device_build_number: QString,
    device_cpu: QString,
    device_ecid: QString,
    device_udid: QString,
    device_ap_nonce: QString,
    device_form_factor: QString,
    device_detection_source: QString,
    device_supported: bool,
    device_support_notes: QString,
    device_diagnostic_message: QString,
    // Compatibility
    downgrade_compat_level: QString,
    downgrade_compat_summary: QString,
    downgrade_compat_details: QString,
    restore_compat_level: QString,
    restore_compat_summary: QString,
    // Boot / SSHRD
    boot_ecid_hint: QString,
    boot_available_versions: QString,
    sshrd_available: bool,
    sshrd_version: QString,
    // IPSW
    target_ipsw_path: QString,
    target_ipsw_meta: QString,
    target_ipsw_version: QString,
    target_ipsw_build: QString,
    target_ipsw_valid: bool,
    target_ipsw_hashes: QString,
    base_ipsw_path: QString,
    base_ipsw_meta: QString,
    base_ipsw_version: QString,
    base_ipsw_build: QString,
    base_ipsw_valid: bool,
    shsh_path: QString,
    ipsw_library_json: QString,
    // Backend
    backend_ready: bool,
    backend_is_dev: bool,
    backend_has_rollback: bool,
    backend_supports_mini4_17: bool,
    backend_version: QString,
    backend_branch_label: QString,
    backend_commit: QString,
    backend_binaries_status: QString,
    backend_error: QString,
    // Operation
    operation_active: bool,
    operation_name: QString,
    operation_state: QString,
    operation_stage: QString,
    operation_expected_flow: QString,
    operation_progress: f32,
    operation_elapsed_text: QString,
    operation_critical: bool,
    operation_interactive_fallback: bool,
    operation_output: QString,
    operation_error: QString,
    // Prompt
    prompt_active: bool,
    prompt_kind: QString,
    prompt_message: QString,
    prompt_options_json: QString,
    prompt_sensitive: bool,
    // Settings & diagnostics
    setting_backend_path: QString,
    setting_ipsw_dir: QString,
    setting_theme: QString,
    setting_legacy_apfs: bool,
    current_log_file: QString,
    dependencies_json: QString,
    usb_diagnostics_json: QString,
}

impl Default for RustRa1nControllerRust {
    fn default() -> Self {
        let state = SharedState::default();
        let bp = QString::from(&state.settings.surrealra1n_path);
        let id = QString::from(&state.settings.ipsw_directory);
        let th = QString::from(&state.settings.theme);
        let legacy = state.settings.legacy_apfs_handling;
        let log_file = state
            .logger
            .current_log_file()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_default();

        Self {
            device_name: QString::default(),
            device_image_key: QString::default(),
            device_color: QString::default(),
            action_status: QString::from("{}"),
            setting_accent: QString::from(&state.settings.accent_color),
            notification: QString::default(),
            signing_text: QString::from("Signing status unknown"),
            log_text: QString::default(),
            boot_check: QString::default(),
            pwned_confirmed: false,
            session_device_matches: false,
            recovery_available: false,
            hardware_prompt: false,
            stages_json: QString::from("[]"),
            recovery_status: QString::default(),
            recovery_issue: QString::default(),
            boot_choice: QString::default(),
            exit_status: QString::default(),
            state,
            device_connected: false,
            device_mode: QString::from("Disconnected"),
            device_model_name: QString::from("Unavailable"),
            device_product_type: QString::from("Unavailable"),
            device_board_id: QString::from("Unavailable"),
            device_ios_version: QString::from("Unavailable"),
            device_build_number: QString::from("Unavailable"),
            device_cpu: QString::from("Unavailable"),
            device_ecid: QString::from("Unavailable"),
            device_udid: QString::from("Unavailable"),
            device_ap_nonce: QString::from("Unavailable"),
            device_form_factor: QString::from("disconnected"),
            device_detection_source: QString::from("none"),
            device_supported: false,
            device_support_notes: QString::from("No device connected."),
            device_diagnostic_message: QString::default(),
            downgrade_compat_level: QString::from("unknown"),
            downgrade_compat_summary: QString::from("No device connected"),
            downgrade_compat_details: QString::default(),
            restore_compat_level: QString::from("unknown"),
            restore_compat_summary: QString::from("No device connected"),
            boot_ecid_hint: QString::from("Unavailable"),
            boot_available_versions: QString::from("None"),
            sshrd_available: false,
            sshrd_version: QString::from("Unavailable"),
            target_ipsw_path: QString::default(),
            target_ipsw_meta: QString::default(),
            target_ipsw_version: QString::default(),
            target_ipsw_build: QString::default(),
            target_ipsw_valid: false,
            target_ipsw_hashes: QString::default(),
            base_ipsw_path: QString::default(),
            base_ipsw_meta: QString::default(),
            base_ipsw_version: QString::default(),
            base_ipsw_build: QString::default(),
            base_ipsw_valid: false,
            shsh_path: QString::default(),
            ipsw_library_json: QString::from("[]"),
            backend_ready: false,
            backend_is_dev: false,
            backend_has_rollback: false,
            backend_supports_mini4_17: false,
            backend_version: QString::from("Unavailable"),
            backend_branch_label: QString::from("not set"),
            backend_commit: QString::from("Unavailable"),
            backend_binaries_status: QString::from("Unavailable"),
            backend_error: QString::default(),
            operation_active: false,
            operation_name: QString::default(),
            operation_state: QString::from("Idle"),
            operation_stage: QString::from("Ready"),
            operation_expected_flow: QString::default(),
            operation_progress: -1.0,
            operation_elapsed_text: QString::from("00:00"),
            operation_critical: false,
            operation_interactive_fallback: false,
            operation_output: QString::default(),
            operation_error: QString::default(),
            prompt_active: false,
            prompt_kind: QString::default(),
            prompt_message: QString::default(),
            prompt_options_json: QString::from("[]"),
            prompt_sensitive: false,
            setting_backend_path: bp,
            setting_ipsw_dir: id,
            setting_theme: th,
            setting_legacy_apfs: legacy,
            current_log_file: QString::from(&log_file),
            dependencies_json: QString::from("[]"),
            usb_diagnostics_json: QString::from("[]"),
        }
    }
}

fn clean_local_path(raw: &str) -> String {
    let path = if raw.starts_with("file:") {
        let url = cxx_qt_lib::QUrl::from(raw);
        if !url.host_or_default().to_string().is_empty() {
            return String::new();
        }
        url.to_local_file()
            .map(|p| p.to_string())
            .unwrap_or_default()
    } else {
        raw.to_owned()
    };
    if Path::new(&path).is_absolute() && !path.chars().any(char::is_control) {
        path
    } else {
        String::new()
    }
}

fn opt_qstr(opt: &Option<String>) -> QString {
    match opt.as_deref() {
        Some(s) if !s.trim().is_empty() => QString::from(s),
        _ => QString::from("Unavailable"),
    }
}

fn format_bytes(bytes: u64) -> String {
    const GIB: f64 = 1024.0 * 1024.0 * 1024.0;
    const MIB: f64 = 1024.0 * 1024.0;
    if bytes as f64 >= GIB {
        format!("{:.2} GB", bytes as f64 / GIB)
    } else {
        format!("{:.1} MB", bytes as f64 / MIB)
    }
}

fn format_elapsed(secs: u64) -> String {
    let h = secs / 3600;
    let m = (secs % 3600) / 60;
    let s = secs % 60;
    if h > 0 {
        format!("{h:02}:{m:02}:{s:02}")
    } else {
        format!("{m:02}:{s:02}")
    }
}

const ACTIONS: &[(&str, OperationKind)] = &[
    ("tethered_downgrade", OperationKind::TetheredDowngrade),
    ("tethered_boot", OperationKind::TetheredBoot),
    ("restore_blobs", OperationKind::RestoreWithBlobs),
    ("restore_a7_1033", OperationKind::RestoreA7To1033Ota),
    ("mini4_special", OperationKind::Mini4SpecialUpgrade),
    ("touch6_special", OperationKind::Touch6SpecialUpgrade),
    ("sshrd_a12", OperationKind::SshRamdiskA12),
    ("clear_files", OperationKind::ClearBootAndRestoreFiles),
    ("reinstall_backend", OperationKind::ReinstallBackend),
    ("rollback_backend", OperationKind::RollbackBackend),
    ("switch_dev", OperationKind::SwitchToDevelopment),
    ("switch_stable", OperationKind::SwitchToStable),
    ("interactive", OperationKind::InteractiveSession),
];
fn parse_op_key(key: &str) -> Option<OperationKind> {
    ACTIONS.iter().find(|(k, _)| *k == key).map(|(_, op)| *op)
}

fn copy_text_to_clipboard(text: &str) {
    use std::io::Write;
    use std::process::{Command, Stdio};
    // Try wl-copy (Wayland), xclip (X11), xsel, pbcopy (macOS) without invoking a shell
    let candidates: &[(&str, &[&str])] = &[
        ("wl-copy", &[]),
        ("xclip", &["-selection", "clipboard"]),
        ("xsel", &["--clipboard", "--input"]),
        ("pbcopy", &[]),
    ];
    for (bin, args) in candidates {
        if let Ok(mut child) = Command::new(bin)
            .args(*args)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        {
            if let Some(mut stdin) = child.stdin.take() {
                let _ = stdin.write_all(text.as_bytes());
            }
            let _ = child.wait();
            return;
        }
    }
}

impl cxx_qt::Initialize for qobject::RustRa1nController {
    fn initialize(mut self: Pin<&mut Self>) {
        self.as_mut().refresh_backend();
        self.as_mut().refresh_device();
        self.as_mut().refresh_dependencies();
        self.as_mut().scan_ipsw_folder();
    }
}

impl qobject::RustRa1nController {
    fn apply_device_info(mut self: Pin<&mut Self>, info: &DeviceInfo) {
        if info.product_type != self.state.displayed.product_type
            || info.ecid != self.state.displayed.ecid
        {
            self.as_mut().reset_signing();
        }
        self.as_mut().data().displayed = info.clone();
        self.as_mut().set_device_name(opt_qstr(&info.device_name));
        self.as_mut()
            .set_device_image_key(QString::from(&info.device_image_key));
        self.as_mut()
            .set_device_color(opt_qstr(&info.enclosure_color));
        self.as_mut().set_device_connected(info.mode.is_connected());
        self.as_mut().update_usb_label();
        self.as_mut()
            .set_device_model_name(opt_qstr(&info.model_name));
        self.as_mut()
            .set_device_product_type(opt_qstr(&info.product_type));
        self.as_mut().set_device_board_id(opt_qstr(&info.board_id));
        self.as_mut()
            .set_device_ios_version(opt_qstr(&info.ios_version));
        self.as_mut()
            .set_device_build_number(opt_qstr(&info.build_number));
        self.as_mut().set_device_cpu(opt_qstr(&info.cpu));
        self.as_mut().set_device_ecid(opt_qstr(&info.ecid));
        self.as_mut().set_device_udid(opt_qstr(&info.udid));
        self.as_mut().set_device_ap_nonce(opt_qstr(&info.ap_nonce));
        self.as_mut()
            .set_device_form_factor(QString::from(info.form_factor.asset_key()));
        self.as_mut()
            .set_device_detection_source(QString::from(&info.detection_source));
        self.as_mut()
            .set_device_supported(info.supported_by_surrealra1n);
        self.as_mut()
            .set_device_support_notes(QString::from(&info.support_notes));
        self.as_mut().set_device_diagnostic_message(QString::from(
            info.diagnostic_message.as_deref().unwrap_or(""),
        ));

        self.as_mut().recompute_compatibility(info);

        self.as_mut().refresh_diagnostics();
        // Refresh boot artifacts metadata from surrealra1n directory
        let backend_path = PathBuf::from(&self.as_ref().state.settings.surrealra1n_path);
        let artifacts = inspect_boot_artifacts(
            &backend_path,
            info.product_type.as_deref(),
            info.ecid.as_deref(),
        );
        self.as_mut()
            .set_boot_ecid_hint(opt_qstr(&artifacts.ecid_hint_version));
        let avail = if artifacts.available_versions.is_empty() {
            "None".to_string()
        } else {
            artifacts.available_versions.join(", ")
        };
        self.as_mut()
            .set_boot_available_versions(QString::from(&avail));
        self.as_mut().set_sshrd_available(artifacts.sshrd_available);
        self.as_mut()
            .set_sshrd_version(opt_qstr(&artifacts.sshrd_version));
    }

    fn data(self: Pin<&mut Self>) -> &mut SharedState {
        // Only mutate the unpinned Rust state, never move the QObject.
        &mut self.rust_mut().get_mut().state
    }
    fn notify(mut self: Pin<&mut Self>, message: &str) {
        self.as_mut().set_notification(QString::default());
        self.set_notification(QString::from(message));
    }
    fn persist(mut self: Pin<&mut Self>) {
        if let Err(e) = save_settings(&self.state.settings, None) {
            self.as_mut()
                .notify(&format!("Could not save settings. {e}"))
        }
    }
    pub fn change_accent(mut self: Pin<&mut Self>, value: &QString) {
        let key = value.to_string();
        if !matches!(
            key.as_str(),
            "indigo" | "blue" | "teal" | "emerald" | "rose" | "amber" | "slate"
        ) {
            return;
        }
        self.as_mut().data().settings.accent_color = key;
        self.as_mut().persist();
        self.set_setting_accent(value.clone());
    }
    fn reset_signing(mut self: Pin<&mut Self>) {
        self.as_mut().data().signing = None;
        self.as_mut().data().pending_signing = Arc::default();
        self.set_signing_text(QString::from("Signing status unknown"));
    }
    pub fn query_signing(mut self: Pin<&mut Self>) {
        let Some(pt) = self.state.displayed.product_type.clone() else {
            return;
        };
        self.as_mut().reset_signing();
        self.as_mut().recheck();
        self.as_mut().set_signing_text(QString::from("Checking…"));
        let dest = self.state.pending_signing.clone();
        std::thread::spawn(move || {
            let report = fetch_signing_status(&pt);
            if let Ok(mut g) = dest.lock() {
                *g = Some(report);
            }
        });
    }
    fn params(&self) -> OperationParams {
        let shsh = self.shsh_path().to_string();
        OperationParams {
            target_ipsw: self.state.target_ipsw.as_ref().map(|i| i.path.clone()),
            base_ipsw: self.state.base_ipsw.as_ref().map(|i| i.path.clone()),
            shsh_path: (!shsh.is_empty()).then(|| PathBuf::from(shsh)),
            legacy_apfs_handling: self.state.settings.legacy_apfs_handling,
            ..Default::default()
        }
    }
    fn recheck(self: Pin<&mut Self>) {
        let info = self.state.displayed.clone();
        self.recompute_compatibility(&info);
    }
    fn recompute_compatibility(mut self: Pin<&mut Self>, info: &DeviceInfo) {
        let Some(backend) = self.state.backend.as_ref() else {
            return;
        };
        let params = self.params();
        let checks = Preflight {
            device: info,
            backend,
            params: &params,
            platform: HostPlatform::detect(),
            target: self.state.target_ipsw.as_ref(),
            base: self.state.base_ipsw.as_ref(),
            signing: self.state.signing.as_ref().map(|(_, r)| r),
        };
        let mut actions = serde_json::Map::new();
        for &(key, op) in ACTIONS {
            let r = checks.check(op);
            actions.insert(key.into(),serde_json::json!({
                "allowed":matches!(r.level,CompatibilityLevel::Compatible|CompatibilityLevel::Warning),
                "summary":r.summary,
                "level":r.level.as_str(),
                "details":r.details.join("\n")
            }));
        }
        let dg = checks.check(OperationKind::TetheredDowngrade);
        let rs = checks.check(OperationKind::RestoreWithBlobs);
        self.as_mut().set_action_status(QString::from(
            &serde_json::Value::Object(actions).to_string(),
        ));
        self.as_mut()
            .set_downgrade_compat_level(QString::from(dg.level.as_str()));
        self.as_mut()
            .set_downgrade_compat_summary(QString::from(&dg.summary));
        self.as_mut()
            .set_downgrade_compat_details(QString::from(&dg.details.join("\n")));

        self.as_mut()
            .set_restore_compat_level(QString::from(rs.level.as_str()));
        self.as_mut()
            .set_restore_compat_summary(QString::from(&rs.summary));
    }

    pub fn poll_state(mut self: Pin<&mut Self>) {
        // 1. Apply device updates from background USB watcher
        let maybe_dev = {
            let dirty = self
                .as_ref()
                .state
                .device_dirty
                .lock()
                .map(|mut d| {
                    let prev = *d;
                    *d = false;
                    prev
                })
                .unwrap_or(false);
            if dirty {
                self.as_ref()
                    .state
                    .latest_device
                    .lock()
                    .ok()
                    .map(|g| g.clone())
            } else {
                None
            }
        };
        if let Some(info) = maybe_dev {
            if info != self.state.displayed {
                self.as_mut().apply_device_info(&info);
            }
        }
        let signed = self
            .state
            .pending_signing
            .lock()
            .ok()
            .and_then(|mut g| g.take());
        if let Some(report) = signed {
            let text = if let Some(error) = &report.error {
                format!("Signing status unknown. {error}")
            } else if report.signed_versions.is_empty() {
                "No signed builds reported".into()
            } else {
                format!(
                    "{} · {}",
                    report.fetched_at,
                    report
                        .signed_versions
                        .iter()
                        .map(|s| format!("{} ({})", s.version, s.build_id))
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            };
            self.as_mut().data().signing = Some((Instant::now(), report));
            self.as_mut().set_signing_text(QString::from(&text));
            self.as_mut().recheck();
        } else if self
            .state
            .signing
            .as_ref()
            .is_some_and(|(t, _)| t.elapsed().as_secs() >= 300)
        {
            self.as_mut().reset_signing();
            self.as_mut().recheck();
        }
        let revision = self.state.logger.revision();
        if revision != self.state.log_revision {
            self.as_mut().data().log_revision = revision;
            let text = self.state.logger.format_all();
            self.as_mut().set_log_text(QString::from(&text));
        }
        // 2. Apply background hash calculation result if completed
        let hash_update = self
            .as_ref()
            .state
            .last_hashes
            .lock()
            .ok()
            .and_then(|mut g| g.take());
        if let Some(h) = hash_update {
            self.as_mut().set_target_ipsw_hashes(QString::from(&h));
        }

        // 3. Apply live OperationManager snapshot
        let snap = self.as_ref().state.op_manager.snapshot();
        let finished = *self.operation_active() && !snap.state.is_active();
        if let Some(watcher) = &self.state.watcher {
            watcher.pause(snap.is_critical_stage);
        }
        self.as_mut().set_operation_active(snap.state.is_active());
        self.as_mut().set_operation_critical(snap.is_critical_stage);
        if finished {
            self.as_mut().refresh_backend();
        }
        self.as_mut().set_boot_check(QString::from(snap.boot_check));
        self.as_mut().set_pwned_confirmed(snap.pwned_confirmed);
        self.as_mut().update_usb_label();
        let hardware = snap.active_prompt.as_ref().is_some_and(|p| p.raw_line.trim().eq_ignore_ascii_case(
            "Press enter to continue once device is pwned successfully AND reconnected to the computer"));
        self.as_mut().set_hardware_prompt(hardware);
        let recovery = !snap.is_critical_stage
            && snap.active_prompt.as_ref().is_some_and(|p| {
                p.raw_line
                    .trim()
                    .eq_ignore_ascii_case("Press enter to continue once Device is in Recovery")
            });
        self.as_mut().set_recovery_available(recovery);
        let issue = if recovery {
            self.recovery_command().err().unwrap_or_default()
        } else {
            ""
        };
        self.as_mut().set_recovery_issue(QString::from(issue));
        let status = self.state.recovery.lock().unwrap().clone();
        self.as_mut().set_recovery_status(QString::from(&status));
        self.as_mut()
            .set_stages_json(QString::from(&serde_json::to_string(&snap.stages).unwrap()));
        self.as_mut().set_exit_status(QString::from(
            &snap
                .exit_code
                .map(|c| format!("Exit {c}"))
                .unwrap_or_default(),
        ));
        self.as_mut().set_operation_name(QString::from(
            snap.operation.map(|o| o.display_name()).unwrap_or(""),
        ));
        self.as_mut()
            .set_operation_state(QString::from(snap.state.as_str()));
        self.as_mut()
            .set_operation_stage(QString::from(&snap.stage));
        self.as_mut()
            .set_operation_expected_flow(QString::from(&snap.expected_flow));
        self.as_mut().set_operation_progress(snap.progress);
        self.as_mut()
            .set_operation_elapsed_text(QString::from(&format_elapsed(snap.elapsed_secs)));
        self.as_mut()
            .set_operation_interactive_fallback(snap.interactive_fallback);
        self.as_mut()
            .set_operation_error(QString::from(snap.error_message.as_deref().unwrap_or("")));

        let out_len = snap.output_buffer.len();
        if out_len != self.as_ref().state.last_output_len || out_len >= 199996 {
            self.as_mut().data().last_output_len = out_len;
            self.as_mut()
                .set_operation_output(QString::from(&snap.output_buffer));
        }

        if let Some(prompt) = snap.active_prompt {
            let pid = prompt.id;
            if pid != self.as_ref().state.last_prompt_id {
                self.as_mut().data().last_prompt_id = pid;
                let (kind_str, opts_json) = match &prompt.kind {
                    PromptKind::Password => ("password", "[]".to_string()),
                    PromptKind::YesNo { .. } => ("yesno", "[]".to_string()),
                    PromptKind::PressEnter => ("enter", "[]".to_string()),
                    PromptKind::PressAnyKey => ("anykey", "[]".to_string()),
                    PromptKind::MenuChoice { options, .. } => (
                        "menu",
                        serde_json::to_string(options).unwrap_or_else(|_| "[]".to_string()),
                    ),
                    PromptKind::ExplicitYesConsent => ("explicit_yes", "[]".to_string()),
                    PromptKind::FilePath { .. } => ("filepath", "[]".to_string()),
                    PromptKind::TextInput | PromptKind::UnknownInteractive => {
                        ("text", "[]".to_string())
                    }
                };
                self.as_mut().set_prompt_active(false);
                self.as_mut().set_prompt_kind(QString::from(kind_str));
                self.as_mut()
                    .set_prompt_message(QString::from(&prompt.message));
                self.as_mut()
                    .set_prompt_options_json(QString::from(&opts_json));
                self.as_mut().set_prompt_sensitive(prompt.is_sensitive);
                self.as_mut().set_prompt_active(true);
            }
        } else if *self.as_ref().prompt_active() {
            self.as_mut().data().last_prompt_id = 0;
            self.as_mut().set_prompt_active(false);
            self.as_mut().set_prompt_sensitive(false);
        }
    }

    pub fn refresh_device(mut self: Pin<&mut Self>) {
        let bp = PathBuf::from(&self.as_ref().state.settings.surrealra1n_path);
        let info = detect_device_with_backend(Some(&bp));
        self.state.op_manager.observe_usb(&info);
        if let Ok(mut g) = self.as_ref().state.latest_device.lock() {
            *g = info.clone();
        }
        self.as_mut().apply_device_info(&info);
    }

    pub fn refresh_backend(mut self: Pin<&mut Self>) {
        let bp = PathBuf::from(&self.as_ref().state.settings.surrealra1n_path);
        let status = inspect_backend(&bp);
        self.as_mut()
            .set_backend_ready(status.script_exists && status.script_executable);
        self.as_mut()
            .set_backend_is_dev(status.branch == BackendBranch::Development);
        self.as_mut()
            .set_backend_has_rollback(status.has_rollback_backup);
        self.as_mut()
            .set_backend_supports_mini4_17(status.supports_mini4_ipados17);
        self.as_mut().set_backend_version(opt_qstr(&status.version));
        self.as_mut()
            .set_backend_branch_label(QString::from(status.branch.as_str()));
        let commit_label = match (&status.commit_hash, status.is_dirty) {
            (Some(c), true) => format!("{c} (modified)"),
            (Some(c), false) => c.clone(),
            (None, _) => "Unavailable".to_string(),
        };
        self.as_mut()
            .set_backend_commit(QString::from(&commit_label));
        let bin_status = if !status.script_exists {
            "Unavailable".to_string()
        } else if status.binaries_ready {
            "All expected binaries present".to_string()
        } else {
            format!(
                "{} missing (fetched on first run)",
                status.missing_binaries.len()
            )
        };
        self.as_mut()
            .set_backend_binaries_status(QString::from(&bin_status));
        self.as_mut()
            .set_backend_error(QString::from(status.error.as_deref().unwrap_or("")));

        self.as_mut().data().backend = Some(status);
        let info = self.state.displayed.clone();
        self.apply_device_info(&info);
    }

    pub fn refresh_dependencies(mut self: Pin<&mut Self>) {
        let bp = PathBuf::from(&self.as_ref().state.settings.surrealra1n_path);
        let deps = check_all_dependencies(Some(&bp));
        let json_items: Vec<serde_json::Value> = deps
            .into_iter()
            .map(|d| {
                serde_json::json!({
                    "name": d.name,
                    "category": d.category,
                    "required": d.required,
                    "installed": d.installed,
                    "detail": d.version_or_detail,
                    "hint": d.install_hint,
                })
            })
            .collect();
        let json = serde_json::to_string(&json_items).unwrap_or_else(|_| "[]".to_string());
        self.as_mut().set_dependencies_json(QString::from(&json));
        self.as_mut().recheck();
    }

    pub fn refresh_diagnostics(mut self: Pin<&mut Self>) {
        if *self.operation_critical() {
            return;
        }
        let bp = PathBuf::from(&self.as_ref().state.settings.surrealra1n_path);
        let mut device = self.state.displayed.clone();
        if device.mode.is_dfu_like() {
            device.mode = rustra1n_core::DeviceMode::Dfu;
        }
        let items = diagnostics_for(Some(&bp), &device);
        let json_items: Vec<serde_json::Value> = items
            .into_iter()
            .map(|i| {
                serde_json::json!({
                    "label": i.label,
                    "status": i.status,
                    "ok": i.ok,
                    "detail": i.detail,
                })
            })
            .collect();
        let json = serde_json::to_string(&json_items).unwrap_or_else(|_| "[]".to_string());
        self.as_mut().set_usb_diagnostics_json(QString::from(&json));
    }

    pub fn select_target_ipsw(mut self: Pin<&mut Self>, raw_path: &QString) {
        let path_str = clean_local_path(&raw_path.to_string());
        let info = inspect_ipsw(Path::new(&path_str), false);
        let meta = if info.valid_archive {
            format!(
                "{} · Supports: {}",
                format_bytes(info.file_size_bytes),
                if info.supported_product_types.is_empty() {
                    "Unknown".to_string()
                } else {
                    info.supported_product_types.join(", ")
                }
            )
        } else {
            info.error.clone().unwrap_or_default()
        };
        self.as_mut().set_target_ipsw_path(QString::from(&path_str));
        self.as_mut().set_target_ipsw_meta(QString::from(&meta));
        self.as_mut().set_target_ipsw_version(QString::from(
            info.product_version.as_deref().unwrap_or("Unknown"),
        ));
        self.as_mut().set_target_ipsw_build(QString::from(
            info.product_build_version.as_deref().unwrap_or("Unknown"),
        ));
        self.as_mut().set_target_ipsw_valid(info.valid_archive);
        self.as_mut().data().last_hashes = Arc::default();
        self.as_mut().set_target_ipsw_hashes(QString::default());
        self.as_mut().data().target_ipsw = Some(info);
        self.as_mut().recheck();
    }

    pub fn clear_target_ipsw(mut self: Pin<&mut Self>) {
        self.as_mut().set_target_ipsw_path(QString::default());
        self.as_mut().set_target_ipsw_meta(QString::default());
        self.as_mut().set_target_ipsw_version(QString::default());
        self.as_mut().set_target_ipsw_build(QString::default());
        self.as_mut().set_target_ipsw_valid(false);
        self.as_mut().data().last_hashes = Arc::default();
        self.as_mut().set_target_ipsw_hashes(QString::default());
        self.as_mut().data().target_ipsw = None;
        self.as_mut().recheck();
    }

    pub fn select_base_ipsw(mut self: Pin<&mut Self>, raw_path: &QString) {
        let path_str = clean_local_path(&raw_path.to_string());
        let info = inspect_ipsw(Path::new(&path_str), false);
        let meta = if info.valid_archive {
            format!(
                "{} · Supports: {}",
                format_bytes(info.file_size_bytes),
                info.supported_product_types.join(", ")
            )
        } else {
            info.error.clone().unwrap_or_default()
        };
        self.as_mut().set_base_ipsw_path(QString::from(&path_str));
        self.as_mut().set_base_ipsw_meta(QString::from(&meta));
        self.as_mut().set_base_ipsw_version(QString::from(
            info.product_version.as_deref().unwrap_or("Unknown"),
        ));
        self.as_mut().set_base_ipsw_build(QString::from(
            info.product_build_version.as_deref().unwrap_or("Unknown"),
        ));
        self.as_mut().set_base_ipsw_valid(info.valid_archive);
        self.as_mut().data().base_ipsw = Some(info);
        self.as_mut().recheck();
    }

    pub fn clear_base_ipsw(mut self: Pin<&mut Self>) {
        self.as_mut().set_base_ipsw_path(QString::default());
        self.as_mut().set_base_ipsw_meta(QString::default());
        self.as_mut().set_base_ipsw_version(QString::default());
        self.as_mut().set_base_ipsw_build(QString::default());
        self.as_mut().set_base_ipsw_valid(false);
        self.as_mut().data().base_ipsw = None;
        self.as_mut().recheck();
    }

    pub fn select_shsh_file(mut self: Pin<&mut Self>, raw_path: &QString) {
        let path_str = clean_local_path(&raw_path.to_string());
        self.as_mut().set_shsh_path(QString::from(&path_str));
        self.as_mut().recheck();
    }

    pub fn clear_shsh_file(mut self: Pin<&mut Self>) {
        self.as_mut().set_shsh_path(QString::default());
        self.as_mut().recheck();
    }

    pub fn verify_target_ipsw_checksums(mut self: Pin<&mut Self>) {
        let p = self.as_ref().target_ipsw_path().to_string();
        if p.is_empty() || !*self.target_ipsw_valid() {
            return;
        }
        self.as_mut()
            .set_target_ipsw_hashes(QString::from("Computing SHA-1 & SHA-256..."));
        let dest = Arc::clone(&self.as_ref().state.last_hashes);
        std::thread::spawn(move || {
            let msg = match compute_checksums(Path::new(&p)) {
                Ok((s1, s2)) => format!("SHA-1: {s1}  |  SHA-256: {s2}"),
                Err(err) => format!("Checksum failed: {err}"),
            };
            if let Ok(mut g) = dest.lock() {
                *g = Some(msg);
            }
        });
    }

    pub fn scan_ipsw_folder(mut self: Pin<&mut Self>) {
        let dir = PathBuf::from(&self.as_ref().state.settings.ipsw_directory);
        let items = scan_ipsw_directory(&dir);
        let json_items: Vec<serde_json::Value> = items
            .into_iter()
            .map(|i| {
                serde_json::json!({
                    "name": i.file_name,
                    "path": i.path.to_string_lossy(),
                    "valid": i.valid_archive,
                    "version": i.product_version.unwrap_or_else(|| "?".to_string()),
                    "build": i.product_build_version.unwrap_or_else(|| "?".to_string()),
                    "size_label": format_bytes(i.file_size_bytes),
                    "types": i.supported_product_types.join(", "),
                    "error": i.error.unwrap_or_default(),
                })
            })
            .collect();
        let json = serde_json::to_string(&json_items).unwrap_or_else(|_| "[]".to_string());
        self.as_mut().set_ipsw_library_json(QString::from(&json));
    }

    pub fn transcript(&self) -> QString {
        QString::from(&self.state.op_manager.transcript())
    }

    fn same_session_device(&self) -> bool {
        self.state.session_device.same_device(&self.state.displayed)
    }

    fn update_usb_label(mut self: Pin<&mut Self>) {
        use rustra1n_core::DeviceMode;
        let matched = self.same_session_device();
        let mode = self.state.displayed.mode;
        let label = if mode == DeviceMode::PwnedDfu
            && !(matched && *self.pwned_confirmed() && *self.operation_active())
        {
            "DFU"
        } else {
            mode.as_str()
        };
        self.as_mut().set_session_device_matches(matched);
        self.as_mut().set_device_mode(QString::from(label));
    }

    fn recovery_command(&self) -> Result<(PathBuf, &str), &'static str> {
        let d = &self.state.displayed;
        let udid = d.udid.as_deref().unwrap_or_default();
        if d.mode != rustra1n_core::DeviceMode::Normal {
            return Err("Automatic entry requires Normal mode. Waiting for the original device in Recovery.");
        }
        if !self.same_session_device()
            || d.udid != self.state.session_device.udid
            || !(24..=40).contains(&udid.len())
            || udid.starts_with('-')
            || !udid.bytes().all(|c| c.is_ascii_hexdigit() || c == b'-')
        {
            return Err("Cannot verify the original device. Unlock it, check pairing and retry.");
        }
        let path = command_path("ideviceenterrecovery")
            .ok_or("Automatic entry needs ideviceenterrecovery. Check Dependencies or enter Recovery manually.")?;
        Ok((path, udid))
    }

    pub fn enter_recovery(mut self: Pin<&mut Self>) {
        use std::process::{Command, Stdio};
        let snap = self.state.op_manager.snapshot();
        if snap.is_critical_stage
            || !snap.active_prompt.is_some_and(|p| {
                p.id == self.state.last_prompt_id
                    && p.raw_line
                        .trim()
                        .eq_ignore_ascii_case("Press enter to continue once Device is in Recovery")
            })
        {
            self.as_mut()
                .notify("Check the original device, pairing and Recovery request.");
            return;
        }
        let (command, udid) = match self.recovery_command() {
            Ok((path, id)) => (path, id.to_owned()),
            Err(message) => {
                self.as_mut().set_recovery_issue(QString::from(message));
                return;
            }
        };
        let status = self.state.recovery.clone();
        if *status.lock().unwrap() == "Requesting" {
            return;
        }
        *status.lock().unwrap() = "Requesting".into();
        self.as_mut()
            .set_recovery_status(QString::from("Requesting"));
        std::thread::spawn(move || {
            let result = match Command::new(command)
                .arg(udid)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
            {
                Err(e) => format!("Cannot run ideviceenterrecovery: {e}"),
                Ok(mut child) => {
                    let start = Instant::now();
                    loop {
                        match child.try_wait() {
                            Ok(Some(s)) if s.success() => break "Waiting".to_string(),
                            Ok(Some(_)) => {
                                break "Request failed. Unlock and trust the computer, then retry."
                                    .into()
                            }
                            Ok(None) if start.elapsed() < Duration::from_secs(12) => {
                                std::thread::sleep(Duration::from_millis(150))
                            }
                            _ => {
                                let _ = child.kill();
                                let _ = child.wait();
                                break "Recovery request timed out.".into();
                            }
                        }
                    }
                }
            };
            *status.lock().unwrap() = result;
        });
    }

    fn valid_boot_choice(&self, device: &DeviceInfo, choice: &str) -> bool {
        let files = inspect_boot_artifacts(
            Path::new(&self.state.settings.surrealra1n_path),
            device.product_type.as_deref(),
            device.ecid.as_deref(),
        );
        files.available_versions.iter().any(|v| v == choice)
            && files
                .ecid_hint_version
                .as_deref()
                .is_none_or(|v| v == choice)
    }

    pub fn start_operation(mut self: Pin<&mut Self>, op_key: &QString) -> bool {
        let Some(op) = parse_op_key(&op_key.to_string()) else {
            return false;
        };
        let bp = PathBuf::from(&self.as_ref().state.settings.surrealra1n_path);
        let mut params = self.params();
        if op == OperationKind::TetheredBoot {
            params.target_version = Some(self.boot_choice().to_string());
        }
        let expected = self.state.displayed.clone();
        if op == OperationKind::TetheredBoot
            && !self.valid_boot_choice(&expected, &self.boot_choice().to_string())
        {
            self.as_mut()
                .notify("Select a complete boot version for this device.");
            return false;
        }
        let signing = self
            .state
            .signing
            .as_ref()
            .filter(|(t, _)| t.elapsed().as_secs() < 300)
            .map(|(_, r)| r);
        if let Err(err) = self
            .as_ref()
            .state
            .op_manager
            .start_surrealra1n(&bp, op, &params, &expected, signing)
        {
            self.as_ref()
                .state
                .logger
                .error("controller", format!("Failed to start operation: {err}"));
            self.as_mut().notify(&err.to_string());
            self.as_mut().refresh_backend();
            false
        } else {
            self.as_mut().data().session_device = expected;
            self.as_mut().data().recovery = Default::default();
            self.as_mut().data().last_output_len = usize::MAX;
            self.as_mut().data().last_prompt_id = 0;
            self.as_mut().poll_state();
            true
        }
    }

    pub fn send_operation_input(mut self: Pin<&mut Self>, value: &QString, sensitive: bool) {
        let text = value.to_string();
        let prompt = self.prompt_message().to_string().to_ascii_lowercase();
        if *self.hardware_prompt()
            && (!self.same_session_device() || !self.state.displayed.mode.is_dfu_like())
        {
            self.as_mut()
                .notify("Waiting for the original device to reconnect in DFU.");
            return;
        }
        if *self.prompt_active()
            && prompt.contains("once device is in recovery")
            && (!self.same_session_device() || self.state.displayed.mode.as_str() != "Recovery")
        {
            self.as_mut()
                .notify("Waiting for the original device in Recovery mode.");
            return;
        }
        if *self.prompt_active()
            && prompt.contains("input the version you'd like to boot:")
            && self.state.op_manager.snapshot().operation == Some(OperationKind::TetheredBoot)
            && (!self.same_session_device()
                || text != self.boot_choice().to_string()
                || !self.valid_boot_choice(&self.state.session_device, &text))
        {
            self.as_mut()
                .notify("Boot files or version changed. Check the original device.");
            return;
        }
        if let Err(err) = self.as_ref().state.op_manager.send_response(
            Some(self.state.last_prompt_id),
            &text,
            sensitive,
        ) {
            self.as_mut().notify(&err.to_string());
        } else {
            self.as_mut().data().last_prompt_id = 0;
            self.as_mut().set_prompt_active(false);
            self.as_mut().set_prompt_sensitive(false);
            self.as_mut().poll_state();
        }
    }

    pub fn cancel_operation(mut self: Pin<&mut Self>, force: bool) {
        if let Err(err) = self.as_ref().state.op_manager.cancel(force) {
            self.as_mut().notify(&err.to_string());
        } else {
            self.as_mut().poll_state();
        }
    }

    pub fn set_backend_path(mut self: Pin<&mut Self>, raw_path: &QString) {
        let path_str = clean_local_path(&raw_path.to_string());
        if !Path::new(&path_str).is_dir() {
            self.as_mut().notify("Choose an existing local directory");
            return;
        }
        if self.state.op_manager.is_active() {
            self.as_mut().notify("Backend is in use");
            return;
        }
        let candidate = inspect_backend(Path::new(&path_str));
        if !Path::new(&path_str).is_absolute()
            || !candidate.script_exists
            || !candidate.script_executable
        {
            self.as_mut()
                .notify("Choose a folder containing an executable surrealra1n.sh.");
            return;
        }
        self.as_mut().data().settings.surrealra1n_path = path_str.clone();
        self.as_mut().persist();
        let dev_ref = self.state.latest_device.clone();
        let dirty_ref = self.state.device_dirty.clone();
        let observer = self.state.op_manager.clone();
        self.as_mut().data().watcher = None;
        self.as_mut().data().watcher = Some(DeviceWatcher::start(
            Duration::from_millis(1200),
            Some(path_str.clone().into()),
            move |info| {
                observer.observe_usb(&info);
                if let Ok(mut g) = dev_ref.lock() {
                    *g = info;
                }
                if let Ok(mut g) = dirty_ref.lock() {
                    *g = true;
                }
            },
        ));
        self.as_mut()
            .set_setting_backend_path(QString::from(&path_str));
        self.as_mut().refresh_backend();
        self.as_mut().refresh_dependencies();
        self.as_mut().refresh_device();
        self.as_mut().notify("Backend folder applied.");
    }

    pub fn set_ipsw_dir(mut self: Pin<&mut Self>, raw_path: &QString) {
        let path_str = clean_local_path(&raw_path.to_string());
        if !Path::new(&path_str).is_dir() {
            self.as_mut().notify("Choose an existing local directory");
            return;
        }
        self.as_mut().data().settings.ipsw_directory = path_str.clone();
        self.as_mut().persist();
        self.as_mut().set_setting_ipsw_dir(QString::from(&path_str));
        self.as_mut().scan_ipsw_folder();
    }

    pub fn set_theme(mut self: Pin<&mut Self>, theme: &QString) {
        let t = theme.to_string();
        if !matches!(t.as_str(), "dark" | "light") {
            return;
        }
        self.as_mut().data().settings.theme = t.clone();
        self.as_mut().persist();
        self.as_mut().set_setting_theme(QString::from(&t));
    }

    pub fn set_legacy_apfs(mut self: Pin<&mut Self>, enabled: bool) {
        self.as_mut().data().settings.legacy_apfs_handling = enabled;
        self.as_mut().persist();
        self.as_mut().set_setting_legacy_apfs(enabled);
        self.as_mut().recheck();
    }

    pub fn export_logs(mut self: Pin<&mut Self>, raw_path: &QString) {
        let dest = clean_local_path(&raw_path.to_string());
        if !Path::new(&dest)
            .extension()
            .is_some_and(|e| e == "log" || e == "txt")
        {
            self.as_mut().notify("Select a local .log or .txt file");
            return;
        }
        match self.state.logger.export_to(Path::new(&dest)) {
            Ok(()) => self.notify("Log exported"),
            Err(e) => self.notify(&format!("Export failed. {e}")),
        }
    }

    pub fn copy_logs(self: Pin<&mut Self>) {
        let text = self.as_ref().state.logger.format_all();
        copy_text_to_clipboard(&text);
    }

    pub fn copy_to_clipboard(self: Pin<&mut Self>, text: &QString) {
        copy_text_to_clipboard(&text.to_string());
    }

    pub fn clear_logs(mut self: Pin<&mut Self>) {
        if self.state.op_manager.is_active() {
            self.as_mut()
                .notify("Wait for the session to finish before clearing the log.");
            return;
        }
        self.as_ref().state.logger.clear();
        self.as_mut().poll_state();
        self.as_mut()
            .notify("Cleared the in-memory log. Saved files are still available.");
    }
}
