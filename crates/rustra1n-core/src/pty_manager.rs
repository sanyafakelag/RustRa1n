use anyhow::{Context, Result};
use portable_pty::{native_pty_system, ChildKiller, CommandBuilder, MasterPty, PtySize};
use std::io::{Read, Write};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};

pub enum PtyEvent {
    Output(String),
    Exited(i32),
    Error(String),
}

/// Manages a single interactive child process attached to a real pseudo-terminal (PTY).
pub struct PtySession {
    writer: Arc<Mutex<Box<dyn Write + Send>>>,
    master: Arc<Mutex<Box<dyn MasterPty + Send>>>,
    killer: Arc<Mutex<Box<dyn ChildKiller + Send + Sync>>>,

    wait_thread: Option<JoinHandle<()>>,
}

impl PtySession {
    /// Spawns `program` with `args` inside a PTY with working directory `cwd`.
    /// Never invokes a shell with unvalidated user strings.
    pub fn spawn<F>(
        program: &Path,
        args: &[String],
        cwd: &Path,
        cols: u16,
        rows: u16,
        on_event: F,
    ) -> Result<Self>
    where
        F: Fn(PtyEvent) + Send + Sync + 'static,
    {
        let pty_system = native_pty_system();
        let pair = pty_system
            .openpty(PtySize {
                rows: rows.max(12),
                cols: cols.max(40),
                pixel_width: 0,
                pixel_height: 0,
            })
            .context("Failed to allocate PTY")?;

        let mut cmd = CommandBuilder::new(program);
        for arg in args {
            cmd.arg(arg);
        }
        cmd.cwd(cwd);
        cmd.env("TERM", "xterm-256color");

        let mut child = pair
            .slave
            .spawn_command(cmd)
            .with_context(|| format!("Failed to spawn {} in PTY", program.display()))?;
        drop(pair.slave);

        let killer = Arc::new(Mutex::new(child.clone_killer()));
        let mut reader = pair
            .master
            .try_clone_reader()
            .context("Failed to clone PTY reader")?;
        let writer = pair
            .master
            .take_writer()
            .context("Failed to obtain PTY writer")?;

        let cb = Arc::new(on_event);
        let cb_read = Arc::clone(&cb);
        let reader_thread = thread::Builder::new()
            .name("rustra1n-pty-reader".to_string())
            .spawn(move || {
                let mut buf = [0u8; 4096];
                let mut pending = Vec::new();
                loop {
                    match reader.read(&mut buf) {
                        Ok(0) => break,
                        Ok(n) => {
                            pending.extend_from_slice(&buf[..n]);
                            let mut end = pending.len();
                            if let Err(e) = std::str::from_utf8(&pending) {
                                if e.error_len().is_none() {
                                    end = e.valid_up_to();
                                }
                            }
                            if end > 0 {
                                cb_read(PtyEvent::Output(
                                    String::from_utf8_lossy(&pending[..end]).into_owned(),
                                ));
                                pending.drain(..end);
                            }
                        }
                        Err(err) if err.kind() == std::io::ErrorKind::Interrupted => continue,
                        Err(err) => {
                            // EIO is normal on Linux when the slave PTY closes on exit
                            if err.raw_os_error() != Some(5) {
                                cb_read(PtyEvent::Error(format!("PTY read error: {err}")));
                            }
                            break;
                        }
                    }
                }
            })
            .context("Failed to spawn PTY reader thread")?;

        let cb_wait = Arc::clone(&cb);
        let wait_thread = thread::Builder::new()
            .name("rustra1n-pty-wait".to_string())
            .spawn(move || {
                let status = child.wait();
                // Deliver all buffered PTY bytes before publishing the terminal state.
                if reader_thread.join().is_err() {
                    cb_wait(PtyEvent::Error("PTY reader failed".into()));
                }
                match status {
                    Ok(status) => {
                        let code = status.exit_code() as i32;
                        cb_wait(PtyEvent::Exited(code));
                    }
                    Err(err) => {
                        cb_wait(PtyEvent::Error(format!("Failed waiting for child: {err}")));
                        cb_wait(PtyEvent::Exited(-1));
                    }
                }
            })
            .context("Failed to spawn PTY waiter thread")?;

        Ok(Self {
            writer: Arc::new(Mutex::new(writer)),
            master: Arc::new(Mutex::new(pair.master)),
            killer,
            wait_thread: Some(wait_thread),
        })
    }

    pub fn write_bytes(&self, bytes: &[u8]) -> Result<()> {
        let mut w = self
            .writer
            .lock()
            .map_err(|_| anyhow::anyhow!("PTY writer mutex poisoned"))?;
        w.write_all(bytes)?;
        w.flush()?;
        Ok(())
    }

    pub fn echo_enabled(&self) -> Result<bool> {
        let m = self
            .master
            .lock()
            .map_err(|_| anyhow::anyhow!("PTY mutex poisoned"))?;
        let flags = m.get_termios().context("Cannot verify terminal echo")?;
        Ok(flags.local_flags.bits() & libc::ECHO != 0)
    }

    pub fn send_line(&self, line: &str) -> Result<()> {
        let mut payload = line.as_bytes().to_vec();
        payload.push(b'\n');
        self.write_bytes(&payload)
    }

    pub fn send_interrupt(&self) -> Result<()> {
        self.write_bytes(&[0x03]) // Ctrl+C
    }

    pub fn resize(&self, cols: u16, rows: u16) -> Result<()> {
        let m = self
            .master
            .lock()
            .map_err(|_| anyhow::anyhow!("PTY master mutex poisoned"))?;
        m.resize(PtySize {
            rows: rows.max(12),
            cols: cols.max(40),
            pixel_width: 0,
            pixel_height: 0,
        })?;
        Ok(())
    }

    pub fn kill(&self) -> Result<()> {
        let mut k = self
            .killer
            .lock()
            .map_err(|_| anyhow::anyhow!("PTY killer mutex poisoned"))?;
        k.kill()?;
        Ok(())
    }
}

impl Drop for PtySession {
    fn drop(&mut self) {
        let current = thread::current().id();
        if let Some(t) = self.wait_thread.take() {
            if t.thread().id() != current {
                if let Ok(mut k) = self.killer.lock() {
                    let _ = k.kill();
                }
                let _ = t.join();
            }
        }
    }
}
