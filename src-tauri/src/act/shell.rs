//! Shell execution with process-group isolation, timeout and cancellation.
//!
//! Commands run in their own process group (Unix) or a new process group
//! (Windows) so a timeout or panic stop kills the whole tree, not just the
//! shell. Output is captured and decoded (UTF-8 with BOM handling, plus
//! UTF-16LE for PowerShell). Commands must pass [`crate::safety::gate`]
//! before reaching this executor.

use crate::agent::CancelToken;
use serde::{Deserialize, Serialize};
use std::time::Duration;
use tokio::process::Command;

pub const DEFAULT_TIMEOUT_MS: u64 = 30_000;
const CANCEL_POLL_MS: u64 = 20;
const REAP_GRACE_MS: u64 = 2_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ShellKind {
    PowerShell,
    Bash,
    Zsh,
}

impl ShellKind {
    pub fn program(self) -> &'static str {
        match self {
            ShellKind::PowerShell => "powershell",
            ShellKind::Bash => "bash",
            ShellKind::Zsh => "zsh",
        }
    }

    pub fn args(self, command: &str) -> Vec<String> {
        match self {
            ShellKind::PowerShell => vec![
                "-NoLogo".to_string(),
                "-NonInteractive".to_string(),
                "-Command".to_string(),
                command.to_string(),
            ],
            ShellKind::Bash | ShellKind::Zsh => vec!["-lc".to_string(), command.to_string()],
        }
    }

    pub fn default_for_platform() -> Self {
        if cfg!(target_os = "windows") {
            ShellKind::PowerShell
        } else if cfg!(target_os = "macos") {
            ShellKind::Zsh
        } else {
            ShellKind::Bash
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShellOutput {
    pub exit_code: i32,
    pub stdout: String,
    pub stderr: String,
    pub timed_out: bool,
}

enum Event {
    Done(std::io::Result<std::process::Output>),
    Timeout,
    Tick,
}

/// Run a command to completion, a timeout, or cancellation.
///
/// `timeout_ms == 0` uses [`DEFAULT_TIMEOUT_MS`]. On timeout the whole process
/// group is killed and a [`ShellOutput`] with `timed_out: true` is returned
/// (exit code is `-1` when the process was signalled). Cancellation returns
/// `Err("shell command cancelled")` after killing the group.
pub async fn run(
    kind: ShellKind,
    command: &str,
    timeout_ms: u64,
    cancel: &CancelToken,
) -> Result<ShellOutput, String> {
    if command.trim().is_empty() {
        return Err("shell command must not be empty".to_string());
    }
    let timeout_ms = if timeout_ms == 0 {
        DEFAULT_TIMEOUT_MS
    } else {
        timeout_ms
    };

    let mut cmd = Command::new(kind.program());
    cmd.args(kind.args(command))
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    #[cfg(unix)]
    cmd.process_group(0);
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NEW_PROCESS_GROUP);

    let child = cmd
        .spawn()
        .map_err(|e| format!("failed to start {}: {e}", kind.program()))?;
    let pid = child.id();
    let wait = child.wait_with_output();
    tokio::pin!(wait);
    let deadline = tokio::time::Instant::now() + Duration::from_millis(timeout_ms);

    loop {
        let event = tokio::select! {
            output = &mut wait => Event::Done(output),
            _ = tokio::time::sleep_until(deadline) => Event::Timeout,
            _ = tokio::time::sleep(Duration::from_millis(CANCEL_POLL_MS)) => Event::Tick,
        };

        match event {
            Event::Done(Ok(output)) => {
                return Ok(ShellOutput {
                    exit_code: output.status.code().unwrap_or(-1),
                    stdout: decode_output(&output.stdout),
                    stderr: decode_output(&output.stderr),
                    timed_out: false,
                });
            }
            Event::Done(Err(e)) => {
                return Err(format!("failed to wait for shell command: {e}"));
            }
            Event::Timeout => {
                if let Some(pid) = pid {
                    kill_process_tree(pid);
                }
                return match tokio::time::timeout(Duration::from_millis(REAP_GRACE_MS), &mut wait)
                    .await
                {
                    Ok(Ok(output)) => Ok(ShellOutput {
                        exit_code: output.status.code().unwrap_or(-1),
                        stdout: decode_output(&output.stdout),
                        stderr: decode_output(&output.stderr),
                        timed_out: true,
                    }),
                    Ok(Err(e)) => Err(format!("failed to reap timed-out command: {e}")),
                    Err(_) => Err(format!(
                        "command timed out after {timeout_ms} ms and did not exit"
                    )),
                };
            }
            Event::Tick => {
                if cancel.is_cancelled() {
                    if let Some(pid) = pid {
                        kill_process_tree(pid);
                    }
                    // Best-effort reap so pipes and process handles are released.
                    let _ =
                        tokio::time::timeout(Duration::from_millis(REAP_GRACE_MS), &mut wait).await;
                    return Err("shell command cancelled".to_string());
                }
            }
        }
    }
}

/// Decode captured output. Handles a UTF-8 BOM and UTF-16LE (PowerShell).
fn decode_output(bytes: &[u8]) -> String {
    if bytes.starts_with(&[0xFF, 0xFE]) {
        let units: Vec<u16> = bytes[2..]
            .chunks_exact(2)
            .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
            .collect();
        return String::from_utf16_lossy(&units);
    }
    let bytes = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF][..]).unwrap_or(bytes);
    String::from_utf8_lossy(bytes).into_owned()
}

#[cfg(unix)]
fn kill_process_tree(pid: u32) {
    let pid = pid as libc::pid_t;
    // SAFETY: plain kill(2) syscalls on a pid we spawned; no memory is accessed.
    unsafe {
        // Negative pid targets the process group created with process_group(0).
        libc::kill(-pid, libc::SIGKILL);
        libc::kill(pid, libc::SIGKILL);
    }
}

#[cfg(windows)]
const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;

#[cfg(windows)]
fn kill_process_tree(pid: u32) {
    use std::process::{Command as StdCommand, Stdio};
    let _ = StdCommand::new("taskkill")
        .arg("/PID")
        .arg(pid.to_string())
        .arg("/T")
        .arg("/F")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

#[cfg(not(any(unix, windows)))]
fn kill_process_tree(_pid: u32) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_platform_command_lines() {
        let (program, args) = (ShellKind::Bash.program(), ShellKind::Bash.args("echo hi"));
        assert_eq!(program, "bash");
        assert_eq!(args, vec!["-lc".to_string(), "echo hi".to_string()]);

        let ps = ShellKind::PowerShell.args("Get-ChildItem");
        assert_eq!(ps[0], "-NoLogo");
        assert_eq!(ps.last().unwrap(), "Get-ChildItem");

        let zsh = ShellKind::Zsh.args("ls");
        assert_eq!(zsh, vec!["-lc".to_string(), "ls".to_string()]);
    }

    #[test]
    fn decodes_utf8_and_boms() {
        assert_eq!(decode_output(b"plain"), "plain");
        assert_eq!(decode_output(b"\xEF\xBB\xBFbom"), "bom");
        assert_eq!(decode_output(b"\xFF\xFEh\x00i\x00"), "hi");
    }

    #[tokio::test]
    async fn rejects_empty_command() {
        let cancel = CancelToken::new();
        let result = run(ShellKind::default_for_platform(), "   ", 1_000, &cancel).await;
        assert!(result.is_err());
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn captures_stdout_stderr_and_exit_code() {
        let cancel = CancelToken::new();
        let output = run(
            ShellKind::Bash,
            "printf hello; printf oops >&2; exit 3",
            5_000,
            &cancel,
        )
        .await
        .unwrap();
        assert_eq!(output.exit_code, 3);
        assert_eq!(output.stdout, "hello");
        assert_eq!(output.stderr, "oops");
        assert!(!output.timed_out);
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn timeout_kills_the_whole_process_group() {
        let cancel = CancelToken::new();
        let started = std::time::Instant::now();
        // A background child holds the stdout pipe open; only a process-group
        // kill makes wait_with_output return promptly.
        let output = run(ShellKind::Bash, "sleep 30 & wait", 200, &cancel)
            .await
            .unwrap();
        assert!(output.timed_out);
        assert!(started.elapsed() < Duration::from_secs(3));
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn cancellation_kills_the_whole_process_group() {
        let cancel = CancelToken::new();
        let trigger = cancel.clone();
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(100)).await;
            trigger.cancel();
        });
        let started = std::time::Instant::now();
        let result = run(ShellKind::Bash, "sleep 30 & wait", 30_000, &cancel).await;
        assert_eq!(result.unwrap_err(), "shell command cancelled");
        assert!(started.elapsed() < Duration::from_secs(3));
    }

    #[cfg(windows)]
    #[tokio::test]
    async fn runs_powershell_command() {
        let cancel = CancelToken::new();
        let output = run(
            ShellKind::PowerShell,
            "Write-Output 'hello'",
            10_000,
            &cancel,
        )
        .await
        .unwrap();
        assert!(output.stdout.contains("hello"));
        assert!(!output.timed_out);
    }
}
