use regex::Regex;
use std::sync::OnceLock;

/// Strips ANSI CSI, OSC, and single-char escape sequences cleanly so logs,
/// prompt detection, and the embedded terminal remain readable and free of corruption.
pub fn strip_ansi(input: &str) -> String {
    static ANSI_RE: OnceLock<Regex> = OnceLock::new();
    let re = ANSI_RE.get_or_init(|| {
        Regex::new(r"\x1B(?:\][^\x07\x1B]*(?:\x07|\x1B\\)|\[[0-?]*[ -/]*[@-~]|[@-Z\\-_])")
            .expect("valid ANSI regex")
    });
    let stripped = re.replace_all(input, "");
    // Normalize standalone carriage returns without eating newlines
    stripped.replace("\r\n", "\n").replace('\r', "\n")
}

/// Checks whether a terminal stream contains a screen clear sequence (`\x1B[2J` or `\x1B[H\x1B[2J`).
pub fn contains_clear_screen(input: &str) -> bool {
    input.contains("\x1B[2J") || input.contains("\x1B[3J") || input.contains("\x1Bc")
}

/// Removes ANSI sequences and trims trailing/leading blank noise for prompt matching.
pub fn clean_prompt_text(input: &str) -> String {
    strip_ansi(input)
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_color_and_osc_sequences() {
        let raw = "\x1b[31mERROR:\x1b[0m \x1b]0;Window Title\x07Device not found\r\n";
        assert_eq!(strip_ansi(raw), "ERROR: Device not found\n");
    }

    #[test]
    fn detects_clear_screen() {
        assert!(contains_clear_screen("\x1b[H\x1b[2Jsurrealra1n - v2.3.4"));
        assert!(!contains_clear_screen("Downloading firmware..."));
    }
}

/// Escape sequences and CRLF may be split across arbitrary PTY reads.
#[derive(Default)]
pub struct AnsiStream {
    escape: String,
    cr: bool,
}
impl AnsiStream {
    pub fn push(&mut self, input: &str) -> (String, bool) {
        let mut out = String::new();
        let mut cleared = false;
        for c in input.chars() {
            if !self.escape.is_empty() {
                self.escape.push(c);
                let done = match self.escape.as_bytes()[1] {
                    b'[' => self.escape.len() > 2 && ('@'..='~').contains(&c),
                    b']' | b'P' | b'X' | b'^' | b'_' => {
                        c == '\u{7}' || self.escape.ends_with("\x1b\\")
                    }
                    b'(' | b')' => self.escape.len() >= 3,
                    _ => true,
                };
                if done || self.escape.len() > 8192 {
                    cleared |= contains_clear_screen(&self.escape);
                    self.escape.clear();
                }
                continue;
            }
            if c == '\x1b' {
                self.escape.push(c);
                continue;
            }
            if c == '\n' && self.cr {
                self.cr = false;
                continue;
            }
            self.cr = c == '\r';
            match c {
                '\r' | '\n' => out.push('\n'),
                '\x08' => {
                    out.pop();
                }
                '\t' => out.push(c),
                _ if !c.is_control() => out.push(c),
                _ => (),
            }
        }
        (out, cleared)
    }
}

#[test]
fn split_escape_sequences() {
    let mut stream = AnsiStream::default();
    assert_eq!(stream.push("Hello\x1b[3").0, "Hello");
    assert_eq!(stream.push("1m!\r").0, "!\n");
    assert_eq!(stream.push("\n\x1b]title\x1b").0, "");
    assert_eq!(stream.push("\\\x1b[2JOK"), ("OK".into(), true));
}
