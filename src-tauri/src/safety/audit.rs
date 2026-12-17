//! Local audit log with redaction (mode 0600 on Unix, append-only).

use regex::Regex;
use std::fs::OpenOptions;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};

pub struct AuditLog {
    path: PathBuf,
}

impl AuditLog {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    pub fn default_path() -> PathBuf {
        crate::config::opendive_home().join("audit.log")
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn record(&self, line: &str) -> Result<(), String> {
        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("failed to create audit dir {}: {e}", parent.display()))?;
        }
        let mut options = OpenOptions::new();
        options.create(true).append(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut file = options
            .open(&self.path)
            .map_err(|e| format!("failed to open audit log {}: {e}", self.path.display()))?;
        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        writeln!(file, "ts={ts} {}", redact(line))
            .map_err(|e| format!("failed to write audit log: {e}"))?;
        Ok(())
    }

    pub fn tail(&self, max_lines: usize) -> Vec<String> {
        let file = match std::fs::File::open(&self.path) {
            Ok(f) => f,
            Err(_) => return Vec::new(),
        };
        let lines: Vec<String> = BufReader::new(file).lines().map_while(Result::ok).collect();
        let start = lines.len().saturating_sub(max_lines);
        lines[start..].to_vec()
    }
}

pub fn redact(text: &str) -> String {
    static KEY_RE: OnceLock<Regex> = OnceLock::new();
    static ASSIGN_RE: OnceLock<Regex> = OnceLock::new();
    let key_re = KEY_RE.get_or_init(|| {
        Regex::new(r"\b(sk-[A-Za-z0-9_-]{8,}|ghp_[A-Za-z0-9]{20,}|AIza[0-9A-Za-z_-]{20,})\b")
            .expect("valid key regex")
    });
    let assign_re = ASSIGN_RE.get_or_init(|| {
        Regex::new(r"(?i)\b(password|passwd|api[_-]?key|secret|token)\b(\s*[=:]\s*)(\S+)")
            .expect("valid assignment regex")
    });
    let with_keys = key_re.replace_all(text, "[REDACTED_KEY]");
    assign_re
        .replace_all(&with_keys, |caps: &regex::Captures| {
            format!("{}{}[REDACTED]", &caps[1], &caps[2])
        })
        .into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redacts_keys_and_assignments() {
        let out =
            redact("action=shell command=\"curl -H 'Authorization: Bearer sk-abcdef1234567890'\"");
        assert!(!out.contains("sk-abcdef1234567890"));
        assert!(out.contains("[REDACTED_KEY]"));

        let out = redact("API_KEY=supersecret password: hunter2");
        assert!(!out.contains("supersecret"));
        assert!(!out.contains("hunter2"));
        assert!(out.contains("API_KEY=[REDACTED]"));
        assert!(out.contains("password: [REDACTED]"));
    }

    #[test]
    fn leaves_normal_text() {
        assert_eq!(
            redact("action=click x=400 y=300"),
            "action=click x=400 y=300"
        );
    }

    #[test]
    fn records_and_tails_log() {
        let dir = std::env::temp_dir().join(format!("opendive-audit-{}", std::process::id()));
        let path = dir.join("audit.log");
        let log = AuditLog::new(path.clone());
        log.record("action=click result=ok token=abc123").unwrap();
        log.record("action=shell verdict=block reason=\"rm -rf\"")
            .unwrap();
        let lines = log.tail(10);
        assert_eq!(lines.len(), 2);
        assert!(lines[0].contains("action=click"));
        assert!(lines[0].contains("token=[REDACTED]"));
        assert!(log.tail(1).len() == 1);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
