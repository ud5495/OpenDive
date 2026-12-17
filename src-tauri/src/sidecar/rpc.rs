//! Newline-delimited JSON-RPC 2.0 client over a child process's stdio.
//!
//! The supervisor serializes calls; requests not matching the awaited id
//! (notifications, stale responses) are skipped.

use serde_json::{json, Value};
use std::process::Stdio;
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::{Child, ChildStdin, ChildStdout, Command};

pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(20);

pub struct RpcClient {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
    next_id: u64,
}

impl RpcClient {
    /// Spawn `program` with `args` and attach to its stdin/stdout.
    /// Sidecar logs are left on stderr so they surface in dev terminals.
    pub async fn spawn(program: &str, args: &[String]) -> Result<Self, String> {
        let mut command = Command::new(program);
        command
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .kill_on_drop(true);
        let mut child = command
            .spawn()
            .map_err(|e| format!("failed to spawn sidecar '{program}': {e}"))?;
        let stdin = child
            .stdin
            .take()
            .ok_or_else(|| "sidecar stdin unavailable".to_string())?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| "sidecar stdout unavailable".to_string())?;
        Ok(Self {
            child,
            stdin,
            stdout: BufReader::new(stdout),
            next_id: 1,
        })
    }

    pub fn is_alive(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None))
    }

    /// Send a request and wait for the matching response.
    pub async fn request(&mut self, method: &str, params: Value) -> Result<Value, String> {
        self.request_with_timeout(method, params, DEFAULT_TIMEOUT)
            .await
    }

    pub async fn request_with_timeout(
        &mut self,
        method: &str,
        params: Value,
        timeout: Duration,
    ) -> Result<Value, String> {
        let id = self.next_id;
        self.next_id = self.next_id.saturating_add(1);
        let request = json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": method,
            "params": params,
        });
        let mut line =
            serde_json::to_string(&request).map_err(|e| format!("encode request: {e}"))?;
        line.push('\n');

        let stdin = &mut self.stdin;
        let stdout = &mut self.stdout;
        let result = tokio::time::timeout(timeout, async {
            stdin
                .write_all(line.as_bytes())
                .await
                .map_err(|e| format!("write to sidecar: {e}"))?;
            stdin
                .flush()
                .await
                .map_err(|e| format!("flush sidecar stdin: {e}"))?;

            loop {
                let mut buf = String::new();
                let read = stdout
                    .read_line(&mut buf)
                    .await
                    .map_err(|e| format!("read from sidecar: {e}"))?;
                if read == 0 {
                    return Err("sidecar closed stdout".to_string());
                }
                let trimmed = buf.trim();
                if trimmed.is_empty() {
                    continue;
                }
                let response: Value = serde_json::from_str(trimmed)
                    .map_err(|e| format!("invalid JSON from sidecar: {e}"))?;
                if response.get("id").and_then(Value::as_u64) != Some(id) {
                    continue;
                }
                if let Some(error) = response.get("error") {
                    let code = error.get("code").and_then(Value::as_i64).unwrap_or(0);
                    let message = error
                        .get("message")
                        .and_then(Value::as_str)
                        .unwrap_or("unknown error");
                    return Err(format!("sidecar error {code}: {message}"));
                }
                return Ok(response.get("result").cloned().unwrap_or(Value::Null));
            }
        })
        .await;

        match result {
            Ok(inner) => inner,
            Err(_) => Err(format!("sidecar request '{method}' timed out")),
        }
    }

    pub async fn ping(&mut self) -> Result<Value, String> {
        self.request("sys.ping", json!({})).await
    }

    pub async fn shutdown(mut self) {
        let _ = self.stdin.shutdown().await;
        let _ = self.child.kill().await;
    }
}
