use rustra1n_core::backend_adapter::inspect_backend;
use rustra1n_core::logging::AppLogger;
use rustra1n_core::mock_backend::write_mock_backend_script;
use rustra1n_core::models::{BackendBranch, OperationKind, OperationState, PromptKind};
use rustra1n_core::operation_manager::OperationManager;
use std::path::Path;
use std::time::{Duration, Instant};

fn wait_until<F>(timeout: Duration, mut pred: F) -> bool
where
    F: FnMut() -> bool,
{
    let start = Instant::now();
    while start.elapsed() < timeout {
        if pred() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(40));
    }
    false
}

#[test]
fn mock_backend_pty_interactive_flow() {
    let dir = std::env::temp_dir().join(format!("rustra1n-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let script = dir.join("mock_surrealra1n.sh");
    write_mock_backend_script(&script).unwrap();

    let logger = AppLogger::new(dir.join("logs"), false, 5);
    let mgr = OperationManager::new(logger.clone());

    mgr.start_process(&script, &[], &dir, OperationKind::TetheredDowngrade)
        .expect("spawn mock backend in PTY");

    let got_menu = wait_until(Duration::from_secs(5), || {
        let snap = mgr.snapshot();
        matches!(
            snap.active_prompt.as_ref().map(|p| &p.kind),
            Some(PromptKind::MenuChoice { min: 1, max: 5, .. })
        )
    });
    assert!(got_menu, "Expected menu prompt, got: {:?}", mgr.snapshot());

    // Answer menu with option 1
    mgr.send_input("1", false).unwrap();

    let got_confirm = wait_until(Duration::from_secs(5), || {
        let snap = mgr.snapshot();
        matches!(
            snap.active_prompt.as_ref().map(|p| &p.kind),
            Some(PromptKind::YesNo { .. })
        )
    });
    assert!(
        got_confirm,
        "Expected Yes/No prompt, got: {:?}",
        mgr.snapshot()
    );

    let mid = mgr.snapshot();
    assert_eq!(
        mid.progress, 100.0,
        "Expected real 100% progress from mock output"
    );
    assert!(
        !mid.output_buffer.contains("\x1b["),
        "ANSI sequences should be stripped"
    );

    // Answer confirmation prompt
    mgr.send_input("n", false).unwrap();

    let finished = wait_until(Duration::from_secs(5), || {
        mgr.snapshot().state == OperationState::BackendExited
    });
    assert!(
        finished,
        "Expected normal backend exit, got: {:?}",
        mgr.snapshot()
    );
    assert_eq!(mgr.snapshot().exit_code, Some(0));

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn inspect_real_surrealra1n_if_present() {
    let path = Path::new("/tmp/surrealra1n-inspect");
    if !path.join("surrealra1n.sh").is_file() {
        return;
    }
    let status = inspect_backend(path);
    assert!(status.script_exists);
    assert!(status.script_executable);
    assert_eq!(status.branch, BackendBranch::Stable);
    assert!(status.version.is_some());
    assert!(status.commit_hash.is_some());
    assert!(status
        .supported_cli_flags
        .contains(&"--legacy-apfs-handling".to_string()));
}

fn mock_command(script: &str) -> OperationManager {
    let dir = std::env::temp_dir();
    let mgr = OperationManager::new(AppLogger::new(&dir, false, 1));
    mgr.start_process(
        Path::new("/bin/sh"),
        &["-c".into(), script.into()],
        &dir,
        OperationKind::InteractiveSession,
    )
    .unwrap();
    mgr
}

#[test]
fn real_errors_include_unrequested_sigint_and_preserve_tail() {
    for code in [1, 130] {
        let mgr = mock_command(&format!("printf 'last line'; exit {code}"));
        assert!(wait_until(Duration::from_secs(3), || !mgr.is_active()));
        let s = mgr.snapshot();
        assert_eq!(s.state, OperationState::Failed);
        assert!(s.error_message.is_some() && s.output_buffer.ends_with("last line"));
    }
}
#[test]
fn requested_cancel_clears_prompt_and_error() {
    let mgr = mock_command("printf 'Continue (y/N): '; read answer");
    assert!(wait_until(Duration::from_secs(3), || mgr
        .snapshot()
        .active_prompt
        .is_some()));
    assert!(mgr.send_input("a\nb", false).is_err());
    mgr.cancel(false).unwrap();
    assert!(wait_until(Duration::from_secs(3), || !mgr.is_active()));
    let s = mgr.snapshot();
    assert_eq!(s.state, OperationState::Cancelled);
    assert!(s.active_prompt.is_none() && s.error_message.is_none());
}
#[test]
fn critical_stage_blocks_accidental_interrupt() {
    let mgr = mock_command("echo 'Sending filesystem'; read answer");
    assert!(wait_until(Duration::from_secs(3), || mgr
        .snapshot()
        .is_critical_stage));
    assert!(mgr.cancel(false).is_err() && mgr.send_interrupt().is_err());
    assert!(mgr.send_input("\x03", false).is_err());
    mgr.send_input("done", false).unwrap();
    assert!(wait_until(Duration::from_secs(3), || !mgr.is_active()));
    assert_eq!(mgr.snapshot().state, OperationState::BackendExited);
}

#[test]
fn never_send_a_stale_response_or_an_echoed_password() {
    let mgr = mock_command("printf 'Password: '; read answer");
    assert!(wait_until(Duration::from_secs(3), || mgr
        .snapshot()
        .active_prompt
        .is_some()));
    let id = mgr.snapshot().active_prompt.unwrap().id;
    assert!(mgr.send_response(Some(id + 1), "answer", false).is_err());
    assert!(mgr.send_response(Some(id), "test-secret", true).is_err());
    assert!(!mgr.snapshot().output_buffer.contains("test-secret"));
    mgr.cancel(true).unwrap();
    assert!(wait_until(Duration::from_secs(3), || !mgr.is_active()));
}

#[test]
fn immediate_launch_error_does_not_leave_running_state() {
    let dir = std::env::temp_dir();
    let mgr = OperationManager::new(AppLogger::new(&dir, false, 1));
    let attempt = mgr.start_process(
        &dir.join("rr-missing-executable"),
        &[],
        &dir,
        OperationKind::InteractiveSession,
    );
    if attempt.is_ok() {
        assert!(wait_until(Duration::from_secs(3), || !mgr.is_active()));
    }
    assert_eq!(mgr.snapshot().state, OperationState::Failed);
}

#[test]
#[ignore = "Read-only local USB check, requires host access"]
fn usb_visibility_probe() {
    use rustra1n_core::device_manager::{detect_device, diagnostics_for};
    let d = detect_device();
    println!(
        "USB mode = {}, source = {}, image key = {:?}",
        d.mode.as_str(),
        d.detection_source,
        d.device_image_key
    );
    let diagnostics = diagnostics_for(None, &d);
    for item in &diagnostics {
        println!("{} = {}", item.label, item.status);
    }
    if d.mode.is_connected() {
        assert!(diagnostics
            .iter()
            .any(|i| i.label == "Apple USB devices" && i.ok));
    }
}

#[test]
fn password_input_is_not_logged() {
    let dir = std::env::temp_dir();
    let logger = AppLogger::new(&dir, false, 1);
    let mgr = OperationManager::new(logger.clone());
    mgr.start_process(
        Path::new("/bin/sh"),
        &[
            "-c".into(),
            "stty -echo; printf 'Password: '; read answer; stty echo; echo done".into(),
        ],
        &dir,
        OperationKind::InteractiveSession,
    )
    .unwrap();
    assert!(wait_until(Duration::from_secs(3), || mgr
        .snapshot()
        .active_prompt
        .is_some()));
    mgr.send_input("mock-secret", false).unwrap();
    assert!(wait_until(Duration::from_secs(3), || !mgr.is_active()));
    assert_eq!(mgr.snapshot().state, OperationState::BackendExited);
    assert!(!mgr.snapshot().output_buffer.contains("mock-secret"));
    assert!(!logger.format_all().contains("mock-secret"));
}

#[test]
fn boot_set_requires_matching_product_and_nonempty_files() {
    use rustra1n_core::backend_adapter::inspect_boot_artifacts;
    use std::fs;
    let dir = std::env::temp_dir().join(format!("rr-boot-{}", std::process::id()));
    let folder = dir.join("boot/iPhone12,5/15.1");
    fs::create_dir_all(&folder).unwrap();
    let inspect = || inspect_boot_artifacts(&dir, Some("iPhone12,5"), Some("0x12D687"));
    fs::write(dir.join("boot/1234567.txt"), "15.1\n").unwrap();
    assert_eq!(inspect().ecid_hint_version.as_deref(), Some("15.1"));
    fs::write(folder.join("iBSS.boot"), "").unwrap();
    assert!(inspect().available_versions.is_empty());
    fs::write(folder.join("iBSS.boot"), "fixture").unwrap();
    assert_eq!(inspect().available_versions, ["15.1"]);
    assert!(inspect_boot_artifacts(&dir, Some("iPhone12,1"), None)
        .available_versions
        .is_empty());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn stage_history_survives_batched_output_and_exit() {
    let mgr=mock_command("printf '\\033[32mDetecting device\\033[0m\\nDetecting device\\nChecking firmware compatibility\\nUnknown activity\\n'; exit 2");
    assert!(wait_until(Duration::from_secs(3), || !mgr.is_active()));
    assert_eq!(
        mgr.snapshot().stages,
        ["Detecting device", "Checking firmware compatibility"]
    );
    assert_eq!(mgr.snapshot().state, OperationState::Failed);
    assert!(mgr.transcript().contains("\x1b[32m"));
}
