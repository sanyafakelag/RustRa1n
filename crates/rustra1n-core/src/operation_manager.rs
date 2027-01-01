use crate::ansi::AnsiStream;
use crate::backend_adapter::{
    build_launch_command, describe_operation_flow, detect_prompt, detect_stage,
    is_critical_stage_line, parse_real_progress,
};
use crate::logging::AppLogger;
use crate::models::{
    DeviceInfo, DeviceMode, InteractivePrompt, LogLevel, OperationKind, OperationParams,
    OperationState,
};
use crate::pty_manager::{PtyEvent, PtySession};
use anyhow::{bail, Result};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Instant;

/// Live snapshot consumed by the UI layer.
#[derive(Debug, Clone)]
pub struct OperationSnapshot {
    pub operation: Option<OperationKind>,
    pub state: OperationState,
    pub stage: String,
    pub stages: Vec<String>,
    pub boot_check: &'static str,
    pub pwned_confirmed: bool,
    pub expected_flow: String,
    /// Real progress 0..=100, or `-1.0` when indeterminate (never fabricated by a timer).
    pub progress: f32,
    pub elapsed_secs: u64,
    pub is_critical_stage: bool,
    pub interactive_fallback: bool,
    pub active_prompt: Option<InteractivePrompt>,
    pub output_buffer: String,
    pub exit_code: Option<i32>,
    pub error_message: Option<String>,
}

impl OperationSnapshot {
    fn observe(&mut self, stage: &str) {
        if matches!(
            stage,
            "Entering DFU mode"
                | "Waiting for Pwned DFU"
                | "Pwned DFU not detected"
                | "DFU not detected"
        ) {
            self.pwned_confirmed = false;
        }
        if stage == "Pwned DFU detected" {
            self.pwned_confirmed = true;
        }
        if stage != self.stage {
            self.progress = -1.0;
            self.stage = stage.into();
            self.stages.push(self.stage.clone());
        }
    }
}

impl Default for OperationSnapshot {
    fn default() -> Self {
        Self {
            operation: None,
            state: OperationState::Idle,
            stages: Vec::new(),
            boot_check: "",
            pwned_confirmed: false,
            stage: "Ready".to_string(),
            expected_flow: String::new(),
            progress: -1.0,
            elapsed_secs: 0,
            is_critical_stage: false,
            interactive_fallback: false,
            active_prompt: None,
            output_buffer: String::new(),
            exit_code: None,
            error_message: None,
        }
    }
}

// Exit status describes the process. A boot needs a separate USB observation.
#[derive(Default)]
struct BootVerification {
    original: DeviceInfo,
    version: Option<String>,
    saw_dfu: bool,
    sending: bool,
    finalizing: bool,
    normal_return: bool,
    exited: Option<Instant>,
}

impl BootVerification {
    fn check(&mut self, snapshot: &mut OperationSnapshot, device: &DeviceInfo) {
        if self.exited.is_some_and(|t| t.elapsed().as_secs() >= 120) {
            return;
        }
        if !self.original.same_device(device) {
            return;
        }
        match device.mode {
            DeviceMode::Dfu | DeviceMode::PwnedDfu => {
                if !self.sending {
                    self.saw_dfu = true;
                }
                if matches!(
                    snapshot.stage.as_str(),
                    "Entering DFU mode"
                        | "Get ready for DFU"
                        | "Hold both buttons"
                        | "Release power"
                ) {
                    snapshot.observe("DFU detected");
                }
            }
            DeviceMode::Normal if self.sending && self.saw_dfu => {
                if self.version.is_some()
                    && self.version == device.ios_version
                    && self.original.product_type == device.product_type
                {
                    self.normal_return = true;
                    self.finish(snapshot);
                } else if device.ios_version.is_some() && self.version.is_some() {
                    snapshot.boot_check = "version-mismatch";
                }
            }
            _ => {}
        }
    }

    fn finish(&self, snapshot: &mut OperationSnapshot) {
        if self.normal_return && self.finalizing && snapshot.state == OperationState::BackendExited
        {
            snapshot.boot_check = "confirmed";
            snapshot.observe("Device boot confirmed");
            snapshot.state = OperationState::Succeeded;
            snapshot.observe("Operation completed");
        }
    }
}

struct ManagerInner {
    boot: BootVerification,
    last_input: Option<String>,
    snapshot: OperationSnapshot,
    started_at: Option<Instant>,
    session: Option<PtySession>,
    next_prompt_id: u64,
    transcript: String,
    raw_tail: String,
    line_partial: String,
    user_cancelled: bool,
    ansi: AnsiStream,
}

const MAX_OUTPUT_CHARS: usize = 200_000;
const MAX_TAIL_CHARS: usize = 4_000;

/// Coordinates asynchronous backend execution through PTY with stage parsing,
/// prompt recognition, critical-stage protection, and interactive fallback.
#[derive(Clone)]
pub struct OperationManager {
    inner: Arc<Mutex<ManagerInner>>,
    logger: AppLogger,
}

impl OperationManager {
    pub fn new(logger: AppLogger) -> Self {
        Self {
            inner: Arc::new(Mutex::new(ManagerInner {
                boot: BootVerification::default(),
                last_input: None,
                snapshot: OperationSnapshot::default(),
                started_at: None,
                session: None,
                next_prompt_id: 1,
                transcript: String::new(),
                raw_tail: String::new(),
                line_partial: String::new(),
                user_cancelled: false,
                ansi: AnsiStream::default(),
            })),
            logger,
        }
    }

    pub fn is_active(&self) -> bool {
        self.inner
            .lock()
            .map(|i| i.snapshot.state.is_active())
            .unwrap_or(false)
    }

    pub fn transcript(&self) -> String {
        self.inner
            .lock()
            .map(|i| i.transcript.clone())
            .unwrap_or_default()
    }

    /// Only call with a new observation, never with cached UI properties.
    pub fn observe_usb(&self, device: &DeviceInfo) {
        if let Ok(mut inner) = self.inner.lock() {
            let ManagerInner {
                snapshot,
                boot,
                user_cancelled,
                ..
            } = &mut *inner;
            if snapshot.operation == Some(OperationKind::TetheredBoot)
                && !*user_cancelled
                && (snapshot.state.is_active() || snapshot.state == OperationState::BackendExited)
            {
                boot.check(snapshot, device);
            }
        }
    }

    pub fn snapshot(&self) -> OperationSnapshot {
        self.inner
            .lock()
            .map(|mut i| {
                if i.snapshot.state.is_active() {
                    if let Some(start) = i.started_at {
                        i.snapshot.elapsed_secs = start.elapsed().as_secs();
                    }
                }
                if i.snapshot.boot_check == "waiting"
                    && i.boot.exited.is_some_and(|t| t.elapsed().as_secs() >= 120)
                {
                    i.snapshot.boot_check = "timeout";
                }
                i.snapshot.clone()
            })
            .unwrap_or_default()
    }

    /// Launches the original surrealra1n script in a PTY.
    pub fn start_surrealra1n(
        &self,
        surrealra1n_path: &Path,
        op: OperationKind,
        params: &OperationParams,
        expected_device: &crate::DeviceInfo,
        signing: Option<&crate::SigningStatusReport>,
    ) -> Result<()> {
        use crate::ipsw_manager::inspect_ipsw;
        let backend = crate::backend_adapter::inspect_backend(surrealra1n_path);
        let mut current = crate::DeviceInfo::default();
        if op.requires_device() {
            current = crate::device_manager::detect_device_with_backend(Some(surrealra1n_path));
            if current.product_type != expected_device.product_type
                || current.ecid != expected_device.ecid
                || current.udid != expected_device.udid
                || current.mode != expected_device.mode
            {
                bail!("Device changed. Check the connection and confirm again.");
            }
        }
        let target = params
            .target_ipsw
            .as_deref()
            .map(|p| inspect_ipsw(p, false));
        let base = params.base_ipsw.as_deref().map(|p| inspect_ipsw(p, false));
        let check = crate::preflight::Preflight {
            device: &current,
            backend: &backend,
            params,
            target: target.as_ref(),
            base: base.as_ref(),
            signing,
            platform: crate::dependency_checker::HostPlatform::detect(),
        }
        .check(op);
        if matches!(
            check.level,
            crate::CompatibilityLevel::Unknown | crate::CompatibilityLevel::Incompatible
        ) {
            bail!("{}", check.summary);
        }

        let (program, args) = build_launch_command(surrealra1n_path, params);
        if !program.is_file() {
            bail!("Backend script not found: {}", program.display());
        }
        let boot = BootVerification {
            original: current.clone(),
            version: params.target_version.clone(),
            saw_dfu: matches!(current.mode, DeviceMode::Dfu | DeviceMode::PwnedDfu),
            ..Default::default()
        };
        self.start_session(&program, &args, surrealra1n_path, op, boot)
    }

    /// Launches an arbitrary verified executable/script (used by tests with isolated mock backend).
    pub fn start_process(
        &self,
        program: &Path,
        args: &[String],
        cwd: &Path,
        op: OperationKind,
    ) -> Result<()> {
        self.start_session(program, args, cwd, op, BootVerification::default())
    }

    fn start_session(
        &self,
        program: &Path,
        args: &[String],
        cwd: &Path,
        op: OperationKind,
        boot: BootVerification,
    ) -> Result<()> {
        let mut inner = self
            .inner
            .lock()
            .map_err(|_| anyhow::anyhow!("Operation manager lock poisoned"))?;
        if inner.snapshot.state.is_active() {
            bail!("Another operation is already running.");
        }
        self.logger.info(
            "operation",
            format!(
                "Starting '{}' ({} {:?})",
                op.display_name(),
                program.display(),
                args
            ),
        );

        let inner_arc = Arc::clone(&self.inner);
        let logger = self.logger.clone();

        // Keep the lock until the session is installed, even for an instant exit.
        inner.boot = boot;
        inner.last_input = None;
        inner.ansi = AnsiStream::default();
        inner.started_at = Some(Instant::now());
        inner.transcript.clear();
        inner.raw_tail.clear();
        inner.line_partial.clear();
        inner.user_cancelled = false;
        inner.snapshot = OperationSnapshot {
            operation: Some(op),
            state: OperationState::Running,
            stages: Vec::new(),
            boot_check: "",
            pwned_confirmed: false,
            stage: "Starting backend".to_string(),
            expected_flow: describe_operation_flow(op).to_string(),
            progress: -1.0,
            elapsed_secs: 0,
            is_critical_stage: false,
            interactive_fallback: false,
            active_prompt: None,
            output_buffer: format!(
                "[RustRa1n] Launching backend: {}\n[RustRa1n] Guided flow: {}\n\n",
                program.display(),
                describe_operation_flow(op)
            ),
            exit_code: None,
            error_message: None,
        };
        match PtySession::spawn(program, args, cwd, 100, 32, move |event| {
            handle_pty_event(&inner_arc, &logger, event);
        }) {
            Ok(session) => inner.session = Some(session),
            Err(err) => {
                inner.snapshot.state = OperationState::Failed;
                inner.snapshot.stage = "Launch failed".into();
                inner.snapshot.error_message = Some(format!("{err:#}"));
                return Err(err);
            }
        }
        Ok(())
    }

    /// Sends a user response (or raw command line) to the running PTY.
    pub fn send_input(&self, text: &str, sensitive: bool) -> Result<()> {
        self.send_response(None, text, sensitive)
    }

    /// Reject a stale dialog reply if another prompt arrived before the UI polled.
    pub fn send_response(&self, expected: Option<u64>, text: &str, sensitive: bool) -> Result<()> {
        let mut inner = self
            .inner
            .lock()
            .map_err(|_| anyhow::anyhow!("Operation manager lock poisoned"))?;
        let Some(ref session) = inner.session else {
            bail!("No active backend session.");
        };
        if text.len() > 4095 || text.chars().any(char::is_control) || inner.user_cancelled {
            bail!("Enter one line without control characters in a running session.");
        }
        let prompt = inner.snapshot.active_prompt.as_ref();
        if expected.is_some_and(|id| prompt.map_or(0, |p| p.id) != id) {
            bail!("The backend prompt changed. Review the current prompt.");
        }
        if let Some(p) = prompt {
            use crate::PromptKind::*;
            match p.kind {
                MenuChoice { min, max, .. }
                    if !text.parse::<u32>().is_ok_and(|n| (min..=max).contains(&n)) =>
                {
                    bail!("Choose an option shown by the backend.")
                }
                YesNo { .. }
                    if !matches!(
                        text.to_ascii_lowercase().as_str(),
                        "y" | "n" | "" | "yes" | "no"
                    ) =>
                {
                    bail!("Respond with yes or no.")
                }
                FilePath { .. }
                    if !text.is_empty()
                        && (!Path::new(text).is_absolute() || !Path::new(text).is_file()) =>
                {
                    bail!("Select a local file with an absolute path.")
                }
                PressAnyKey | PressEnter if !text.is_empty() => {
                    bail!("Use Continue for this prompt.")
                }
                _ => (),
            }
        }
        let sensitive = sensitive
            || inner
                .snapshot
                .active_prompt
                .as_ref()
                .is_some_and(|p| p.is_sensitive);
        if sensitive && session.echo_enabled()? {
            bail!("Terminal echo is enabled. Refusing to send a password.");
        }
        session.send_line(text)?;
        inner.last_input = (!sensitive && !text.is_empty()).then(|| text.to_owned());
        if let Some(prompt) = &inner.snapshot.active_prompt {
            self.logger
                .log(LogLevel::Backend, "surrealra1n", &prompt.raw_line);
        }
        inner.line_partial.clear();
        inner.snapshot.active_prompt = None;
        inner.snapshot.interactive_fallback = false;
        inner.raw_tail.clear();
        if inner.snapshot.state == OperationState::WaitingForUser {
            inner.snapshot.state = OperationState::Running;
        }
        if sensitive {
            self.logger
                .info("operation", "Sent sensitive input to backend (redacted)");
            inner
                .snapshot
                .output_buffer
                .push_str("\n[RustRa1n] •••••••• (sent)\n");
        } else {
            self.logger.info("operation", "Sent one line to backend");
        }
        Ok(())
    }

    /// Sends Ctrl+C (SIGINT) to the running PTY session and marks it user-cancelled.
    pub fn send_interrupt(&self) -> Result<()> {
        self.cancel(false)
    }

    /// Keep ownership until the waiter reports the real exit status.
    pub fn cancel(&self, force: bool) -> Result<()> {
        let mut inner = self
            .inner
            .lock()
            .map_err(|_| anyhow::anyhow!("Operation manager lock poisoned"))?;
        let Some(session) = inner.session.as_ref() else {
            return Ok(());
        };
        if inner.user_cancelled && !force {
            bail!("The backend is already stopping.");
        }
        if inner.snapshot.is_critical_stage && !force {
            bail!("Critical restore in progress. Do not disconnect or interrupt the device.");
        }
        if force {
            session.kill()?;
        } else {
            session.send_interrupt()?;
        }
        inner.user_cancelled = true;
        inner.snapshot.state = OperationState::Running;
        inner.snapshot.active_prompt = None;
        inner.snapshot.stage = "Waiting for backend to stop".into();
        inner
            .snapshot
            .output_buffer
            .push_str("\n[RustRa1n] Cancellation requested\n");
        self.logger
            .warn("operation", "Cancellation requested by user");
        Ok(())
    }

    pub fn resize_pty(&self, cols: u16, rows: u16) {
        if let Ok(inner) = self.inner.lock() {
            if let Some(ref session) = inner.session {
                let _ = session.resize(cols, rows);
            }
        }
    }
}

fn observe_line(inner: &mut ManagerInner, line: &str) {
    // A terminal can echo the text entered in Advanced Logs.
    if inner.user_cancelled {
        return;
    }
    if inner
        .last_input
        .as_deref()
        .is_some_and(|input| input.trim() == line.trim())
    {
        inner.last_input = None;
        return;
    }
    if let Some(stage) = detect_stage(line) {
        match stage {
            "Pwned DFU not detected" | "DFU not detected" => {
                inner.snapshot.error_message = Some(stage.to_string());
            }
            "Booting patched chain"
                if matches!(
                    line.trim().to_ascii_lowercase().as_str(),
                    "sending ibss" | "sending ibec" | "sending devicetree" | "sending kernelcache"
                ) =>
            {
                inner.boot.sending = true;
            }
            "Finalizing"
                if inner.boot.sending
                    && line.trim().eq_ignore_ascii_case("Device should now boot") =>
            {
                inner.boot.finalizing = true;
            }
            "Operation completed"
                if inner.snapshot.operation == Some(OperationKind::TetheredBoot) =>
            {
                return
            }
            _ => {}
        }
        inner.snapshot.observe(stage);
    }
}

fn handle_pty_event(inner_arc: &Arc<Mutex<ManagerInner>>, logger: &AppLogger, event: PtyEvent) {
    match event {
        PtyEvent::Output(chunk) => {
            let mut inner = match inner_arc.lock() {
                Ok(g) => g,
                Err(_) => return,
            };

            inner.transcript.push_str(&chunk);
            logger.record_pty(&chunk);
            let (clean, cleared) = inner.ansi.push(&chunk);
            if cleared
                && !inner
                    .snapshot
                    .output_buffer
                    .ends_with("--- screen cleared ---\n")
            {
                inner
                    .snapshot
                    .output_buffer
                    .push_str("\n--- screen cleared ---\n");
            }
            inner.snapshot.output_buffer.push_str(&clean);
            if inner.snapshot.output_buffer.len() > MAX_OUTPUT_CHARS {
                let drop_len = inner.snapshot.output_buffer.len() - MAX_OUTPUT_CHARS;
                // Ensure UTF-8 boundary
                let mut idx = drop_len;
                while !inner.snapshot.output_buffer.is_char_boundary(idx)
                    && idx < inner.snapshot.output_buffer.len()
                {
                    idx += 1;
                }
                inner.snapshot.output_buffer.drain(..idx);
            }

            inner.raw_tail.push_str(&clean);
            if inner.raw_tail.len() > MAX_TAIL_CHARS {
                let drop_len = inner.raw_tail.len() - MAX_TAIL_CHARS;
                let mut idx = drop_len;
                while !inner.raw_tail.is_char_boundary(idx) && idx < inner.raw_tail.len() {
                    idx += 1;
                }
                inner.raw_tail.drain(..idx);
            }

            // Process completed lines for logging, stages, critical flags, and real progress
            inner.line_partial.push_str(&clean);
            let mut completed_lines = Vec::new();
            while let Some(pos) = inner.line_partial.find('\n') {
                let line = inner.line_partial[..pos].trim_end().to_string();
                inner.line_partial.drain(..=pos);
                if !line.is_empty() {
                    completed_lines.push(line);
                }
            }

            for line in completed_lines {
                logger.log(LogLevel::Backend, "surrealra1n", &line);
                observe_line(&mut inner, &line);
                if is_critical_stage_line(&line) {
                    inner.snapshot.is_critical_stage = true;
                }
                if let Some(pct) = parse_real_progress(&line) {
                    inner.snapshot.progress = pct;
                }
            }

            // Check partial line + tail for interactive prompts
            if inner.line_partial.len() > MAX_TAIL_CHARS {
                let idx = inner
                    .line_partial
                    .char_indices()
                    .find(|(i, _)| *i >= inner.line_partial.len() - MAX_TAIL_CHARS)
                    .unwrap()
                    .0;
                inner.line_partial.drain(..idx);
            }
            if inner.user_cancelled {
                inner.snapshot.stage = "Waiting for backend to stop".into();
                return;
            }
            if inner.snapshot.stage == "Starting backend" && !clean.trim().is_empty() {
                inner.snapshot.stage = "Backend running".into();
            }
            let partial = inner.line_partial.clone();
            if !partial.trim().is_empty() {
                // Bash prompts have no newline. Only use complete lines for confirmations.
                if let Some(stage @ ("Waiting for Recovery mode" | "Waiting for Pwned DFU")) =
                    detect_stage(&partial)
                {
                    inner.snapshot.observe(stage);
                }
                if is_critical_stage_line(&partial) {
                    inner.snapshot.is_critical_stage = true;
                }
            }

            if let Some(pct) = parse_real_progress(&partial) {
                inner.snapshot.progress = pct;
            }
            let tail_snapshot = inner.raw_tail.clone();
            let prompt_id = inner.next_prompt_id;
            if let Some(prompt) = detect_prompt(prompt_id, &tail_snapshot) {
                let is_new = inner
                    .snapshot
                    .active_prompt
                    .as_ref()
                    .map(|p| p.raw_line != prompt.raw_line)
                    .unwrap_or(true);
                if is_new {
                    inner.next_prompt_id += 1;
                    inner.snapshot.state = OperationState::WaitingForUser;
                    inner.snapshot.interactive_fallback = false;
                    inner.snapshot.active_prompt = Some(prompt);
                }
            } else if !clean.trim().is_empty() {
                inner.snapshot.active_prompt = None;
                inner.snapshot.state = OperationState::Running;
                inner.snapshot.interactive_fallback = partial.trim_end().ends_with([':', '?', '>']);
            }
        }
        PtyEvent::Exited(code) => {
            let Ok(mut inner) = inner_arc.lock() else {
                return;
            };
            if let Some(start) = inner.started_at.take() {
                inner.snapshot.elapsed_secs = start.elapsed().as_secs();
            }
            if !inner.line_partial.trim().is_empty() {
                let line = std::mem::take(&mut inner.line_partial);
                logger.log(LogLevel::Backend, "surrealra1n", &line);
                observe_line(&mut inner, &line);
            }
            inner.snapshot.exit_code = Some(code);
            inner.snapshot.active_prompt = None;
            inner.snapshot.interactive_fallback = false;
            inner.snapshot.is_critical_stage = false;
            inner.snapshot.progress = -1.0;
            if inner.user_cancelled {
                inner.snapshot.state = OperationState::Cancelled;
                inner.snapshot.stage = "Cancelled by user".into();
                inner.snapshot.error_message = None;
                logger.warn("operation", format!("Cancelled by user (exit code {code})"));
            } else if code == 0 && inner.snapshot.error_message.is_none() {
                let completed = inner.snapshot.stage == "Operation completed";
                inner.snapshot.state = OperationState::BackendExited;
                inner.snapshot.observe("Backend exited normally");
                if inner.snapshot.operation == Some(OperationKind::TetheredBoot) {
                    let ManagerInner { snapshot, boot, .. } = &mut *inner;
                    boot.exited = Some(Instant::now());
                    if snapshot.boot_check.is_empty() {
                        snapshot.boot_check =
                            if boot.finalizing && boot.saw_dfu && boot.version.is_some() {
                                "waiting"
                            } else {
                                "unverified"
                            };
                    }
                    boot.finish(snapshot);
                } else if completed {
                    inner.snapshot.state = OperationState::Succeeded;
                    inner.snapshot.stage = "Operation completed".into();
                }
                logger.info("operation", "Backend exited with status 0");
            } else {
                inner.snapshot.state = OperationState::Failed;
                inner.snapshot.stage = if code == 0 {
                    "Operation failed".into()
                } else {
                    format!("Backend stopped (exit code {code})")
                };
                let msg = inner.snapshot.error_message.get_or_insert_with(|| {
                    format!("Backend exited with code {code}. Check the log for details.")
                });
                logger.error("operation", msg.clone());
            }
            let session = inner.session.take();
            drop(inner);
            drop(session);
        }
        PtyEvent::Error(err) => {
            let mut inner = match inner_arc.lock() {
                Ok(g) => g,
                Err(_) => return,
            };
            inner.snapshot.error_message = Some(err.clone());
            logger.error("pty", err);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn device(mode: DeviceMode) -> DeviceInfo {
        DeviceInfo {
            mode,
            product_type: Some("iPhone12,5".into()),
            ecid: Some("0x012def".into()),
            ios_version: Some("15.1".into()),
            ..Default::default()
        }
    }

    fn session() -> OperationManager {
        let mgr = OperationManager::new(AppLogger::new(std::env::temp_dir(), false, 1));
        {
            let mut inner = mgr.inner.lock().unwrap();
            inner.boot.original = device(DeviceMode::Normal);
            inner.boot.version = Some("15.1".into());
            inner.snapshot.operation = Some(OperationKind::TetheredBoot);
            inner.snapshot.state = OperationState::Running;
        }
        mgr
    }

    fn output(m: &OperationManager, s: &str) {
        handle_pty_event(&m.inner, &m.logger, PtyEvent::Output(s.into()));
    }
    fn exit(m: &OperationManager, code: i32) {
        handle_pty_event(&m.inner, &m.logger, PtyEvent::Exited(code));
    }

    #[test]
    fn boot_order_needs_backend_confirmation_and_matching_return() {
        let m = session();
        output(
            &m,
            "Preparing firmware\nPut your device into DFU mode now\nInstructions will begin in:\n",
        );
        m.observe_usb(&device(DeviceMode::Dfu));
        output(&m, "Checking if this device is in pwned DFU already\n");
        m.observe_usb(&device(DeviceMode::PwnedDfu));
        output(&m, "Device is pwned! (example)\n\x1b[32mDevice is pwned!");
        assert!(!m.snapshot().pwned_confirmed);
        output(
            &m,
            "\x1b[0m\nPreparing device\nSending iBSS\nDevice should now boot\n",
        );
        assert!(m.snapshot().pwned_confirmed);
        exit(&m, 0);
        assert_eq!(m.snapshot().state, OperationState::BackendExited);
        assert_eq!(m.snapshot().boot_check, "waiting");
        m.observe_usb(&DeviceInfo::default());
        let mut other = device(DeviceMode::Normal);
        other.ecid = Some("0xff".into());
        m.observe_usb(&other);
        assert_eq!(m.snapshot().state, OperationState::BackendExited);
        other.ecid = Some("0x12DEF".into());
        other.ios_version = Some("17.0".into());
        m.observe_usb(&other);
        assert_eq!(m.snapshot().boot_check, "version-mismatch");
        m.observe_usb(&device(DeviceMode::Normal));
        let s = m.snapshot();
        assert_eq!(s.state, OperationState::Succeeded);
        assert_eq!(
            s.stages,
            [
                "Preparing firmware",
                "Entering DFU mode",
                "Get ready for DFU",
                "DFU detected",
                "Waiting for Pwned DFU",
                "Pwned DFU detected",
                "Preparing device",
                "Booting patched chain",
                "Finalizing",
                "Backend exited normally",
                "Device boot confirmed",
                "Operation completed"
            ]
        );
    }

    #[test]
    fn no_confirmation_from_zero_exit_or_stale_normal_device() {
        for out in [
            "",
            "Device should now boot\n",
            "Operation completed!\n",
            "Sending iBSS\nDevice should now boot\n",
        ] {
            let m = session();
            output(&m, out);
            exit(&m, 0);
            m.observe_usb(&device(DeviceMode::Normal));
            assert_eq!(m.snapshot().state, OperationState::BackendExited);
            assert_eq!(m.snapshot().boot_check, "unverified");
        }
    }

    #[test]
    fn late_dfu_or_echo_cannot_validate_a_boot() {
        let m = session();
        m.inner.lock().unwrap().last_input = Some("Device is pwned!".into());
        output(
            &m,
            "Checking if this device has pwned successfully\nDevice is pwned!\n",
        );
        assert!(!m.snapshot().pwned_confirmed);
        output(&m, "Sending iBSS\nDevice should now boot\n");
        exit(&m, 0);
        m.observe_usb(&device(DeviceMode::Dfu));
        m.observe_usb(&device(DeviceMode::Normal));
        assert_eq!(m.snapshot().state, OperationState::BackendExited);
    }

    #[test]
    fn expired_observation_cannot_confirm_late_reconnect() {
        let m = session();
        m.observe_usb(&device(DeviceMode::Dfu));
        output(&m, "Sending iBSS\nDevice should now boot\n");
        exit(&m, 0);
        m.inner.lock().unwrap().boot.exited = Some(Instant::now() - Duration::from_secs(121));
        m.observe_usb(&device(DeviceMode::Normal));
        assert_eq!(m.snapshot().boot_check, "timeout");
        assert_eq!(m.snapshot().state, OperationState::BackendExited);
    }

    #[test]
    fn failed_or_pending_dfu_never_becomes_confirmed() {
        for code in [0, 1] {
            let m = session();
            output(&m, "Checking if this device has pwned successfully\n");
            assert_eq!(m.snapshot().stage, "Waiting for Pwned DFU");
            m.observe_usb(&DeviceInfo::default());
            assert!(!m.snapshot().pwned_confirmed);
            output(&m, "Device has not pwned successfully\n");
            exit(&m, code);
            assert_eq!(m.snapshot().state, OperationState::Failed);
            assert!(!m.snapshot().pwned_confirmed);
        }
    }
}
