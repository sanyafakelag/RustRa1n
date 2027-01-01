use crate::ansi::strip_ansi;
use crate::models::{LogEntry, LogLevel};
use anyhow::{Context, Result};
use chrono::Local;
use std::collections::VecDeque;
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

const MAX_MEMORY_ENTRIES: usize = 5000;

/// Thread-safe structured logger with in-memory ring buffer and optional rotating file output.
#[derive(Clone)]
pub struct AppLogger {
    inner: Arc<Mutex<LoggerInner>>,
}

struct LoggerInner {
    revision: u64,
    entries: VecDeque<LogEntry>,
    log_dir: PathBuf,
    auto_save: bool,
    current_file_path: Option<PathBuf>,
    current_file: Option<File>,
    max_files: usize,
}

impl AppLogger {
    pub fn new(log_dir: impl Into<PathBuf>, auto_save: bool, max_files: usize) -> Self {
        let log_dir = log_dir.into();
        let mut inner = LoggerInner {
            revision: 0,
            entries: VecDeque::with_capacity(512),
            log_dir,
            auto_save,
            current_file_path: None,
            current_file: None,
            max_files: max_files.max(1),
        };
        if auto_save {
            let _ = inner.open_session_file();
        }
        Self {
            inner: Arc::new(Mutex::new(inner)),
        }
    }

    pub fn reconfigure(&self, log_dir: impl Into<PathBuf>, auto_save: bool, max_files: usize) {
        if let Ok(mut inner) = self.inner.lock() {
            inner.log_dir = log_dir.into();
            inner.auto_save = auto_save;
            inner.max_files = max_files.max(1);
            if !auto_save {
                inner.current_file = None;
                inner.current_file_path = None;
            } else if inner.current_file.is_none() {
                let _ = inner.open_session_file();
            }
        }
    }

    pub fn log(&self, level: LogLevel, source: impl Into<String>, message: impl Into<String>) {
        let sanitized = redact_secrets(&strip_ansi(&message.into()));
        let entry = LogEntry {
            timestamp: Local::now().format("%Y-%m-%d %H:%M:%S%.3f").to_string(),
            level,
            source: source.into(),
            message: sanitized,
        };
        if let Ok(mut inner) = self.inner.lock() {
            if inner.entries.len() >= MAX_MEMORY_ENTRIES {
                inner.entries.pop_front();
            }
            if inner.auto_save {
                if inner.current_file.is_none() {
                    let _ = inner.open_session_file();
                }
                if let Some(ref mut file) = inner.current_file {
                    let _ = writeln!(
                        file,
                        "[{}] [{}] [{}] {}",
                        entry.timestamp,
                        entry.level.as_str(),
                        entry.source,
                        entry.message
                    );
                }
            }
            inner.entries.push_back(entry);
            inner.revision = inner.revision.wrapping_add(1);
        }
    }

    pub fn info(&self, source: impl Into<String>, message: impl Into<String>) {
        self.log(LogLevel::Info, source, message);
    }

    pub fn warn(&self, source: impl Into<String>, message: impl Into<String>) {
        self.log(LogLevel::Warn, source, message);
    }

    pub fn error(&self, source: impl Into<String>, message: impl Into<String>) {
        self.log(LogLevel::Error, source, message);
    }

    pub fn entries(&self) -> Vec<LogEntry> {
        self.inner
            .lock()
            .map(|i| i.entries.iter().cloned().collect())
            .unwrap_or_default()
    }

    pub fn revision(&self) -> u64 {
        self.inner.lock().map(|i| i.revision).unwrap_or_default()
    }
    pub fn format_all(&self) -> String {
        self.entries()
            .into_iter()
            .map(|e| {
                format!(
                    "[{}] [{}] [{}] {}",
                    e.timestamp,
                    e.level.as_str(),
                    e.source,
                    e.message
                )
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    pub fn clear(&self) {
        if let Ok(mut inner) = self.inner.lock() {
            inner.entries.clear();
            inner.revision = inner.revision.wrapping_add(1);
        }
    }

    // Separate from the redacted structured log. Only PTY output, never submitted input.
    pub fn record_pty(&self, chunk: &str) {
        let Some(path) = self.current_log_file() else {
            return;
        };
        let mut opts = OpenOptions::new();
        opts.append(true).create(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(0o600);
        }
        if let Err(e) = opts
            .open(path.with_extension("pty"))
            .and_then(|mut f| f.write_all(chunk.as_bytes()))
        {
            self.warn("console", format!("Cannot save PTY output: {e}"));
        }
    }

    pub fn current_log_file(&self) -> Option<PathBuf> {
        self.inner
            .lock()
            .ok()
            .and_then(|i| i.current_file_path.clone())
    }

    pub fn export_to(&self, dest: &Path) -> Result<()> {
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent)
                .with_context(|| format!("Cannot create directory {}", parent.display()))?;
        }
        fs::write(dest, self.format_all())
            .with_context(|| format!("Cannot write log file {}", dest.display()))?;
        Ok(())
    }

    pub fn list_saved_logs(&self) -> Vec<PathBuf> {
        let dir = match self.inner.lock() {
            Ok(i) => i.log_dir.clone(),
            Err(_) => return Vec::new(),
        };
        let Ok(rd) = fs::read_dir(&dir) else {
            return Vec::new();
        };
        let mut files: Vec<PathBuf> = rd
            .filter_map(|e| e.ok().map(|x| x.path()))
            .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("log"))
            .collect();
        files.sort();
        files.reverse();
        files
    }
}

impl LoggerInner {
    fn open_session_file(&mut self) -> Result<()> {
        fs::create_dir_all(&self.log_dir)?;
        let fname = format!("rustra1n-{}.log", Local::now().format("%Y%m%d-%H%M%S"));
        let path = self.log_dir.join(fname);
        let file = OpenOptions::new().create(true).append(true).open(&path)?;
        self.current_file_path = Some(path);
        self.current_file = Some(file);
        self.prune_old_logs();
        Ok(())
    }

    fn prune_old_logs(&self) {
        let Ok(rd) = fs::read_dir(&self.log_dir) else {
            return;
        };
        let mut logs: Vec<PathBuf> = rd
            .filter_map(|e| e.ok().map(|x| x.path()))
            .filter(|p| {
                p.file_name()
                    .and_then(|n| n.to_str())
                    .map(|n| n.starts_with("rustra1n-") && n.ends_with(".log"))
                    .unwrap_or(false)
            })
            .collect();
        logs.sort();
        if logs.len() > self.max_files {
            let remove_count = logs.len() - self.max_files;
            for old in logs.into_iter().take(remove_count) {
                let _ = fs::remove_file(old.with_extension("pty"));
                let _ = fs::remove_file(old);
            }
        }
    }
}

/// Basic redaction to prevent accidental password leakage in saved logs.
pub fn redact_secrets(text: &str) -> String {
    let lower = text.to_ascii_lowercase();
    if lower.contains("sshpass -p ") {
        if let Some(idx) = lower.find("sshpass -p ") {
            let prefix = &text[..idx + 11];
            let rest = &text[idx + 11..];
            let after_secret = rest.find(' ').map(|pos| &rest[pos..]).unwrap_or("");
            return format!("{prefix}<REDACTED>{after_secret}");
        }
    }
    text.to_string()
}
