//! Shell execution scaffolding.
//!
//! Phase 1 runs commands in their own process group, captures output with a
//! timeout, and kills the whole group on timeout or cancellation. Commands
//! must pass [`crate::safety::gate`] before reaching the executor.

use crate::agent::CancelToken;
use serde::{Deserialize, Serialize};

pub const DEFAULT_TIMEOUT_MS: u64 = 30_000;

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

/// Placeholder executor until the process-group runner lands in Phase 1.
pub async fn run(
    _kind: ShellKind,
    _command: &str,
    _timeout_ms: u64,
    _cancel: &CancelToken,
) -> Result<ShellOutput, String> {
    Err("shell executor lands in Phase 1 (process-group kill)".to_string())
}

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

    #[tokio::test]
    async fn stub_runner_is_not_implemented_yet() {
        let cancel = CancelToken::new();
        let result = run(ShellKind::Bash, "echo hi", DEFAULT_TIMEOUT_MS, &cancel).await;
        assert!(result.is_err());
    }
}
