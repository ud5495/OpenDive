//! Automation sidecar supervisor.
//!
//! Resolves the sidecar executable, spawns it lazily on the first call, and
//! restarts it on the next call after a crash or timeout. Heartbeat polling
//! drives `sidecar-status` events from `commands::ping_sidecar`.

pub mod rpc;

use crate::sidecar::rpc::RpcClient;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use tokio::sync::Mutex;

/// How to launch the sidecar: program plus arguments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SidecarSpec {
    pub program: String,
    pub args: Vec<String>,
}

impl SidecarSpec {
    /// Resolve the sidecar to run.
    ///
    /// Order:
    /// 1. `OPENDIVE_SIDECAR_BIN` explicit override.
    /// 2. Bundled binary next to the app executable or under the Tauri
    ///    resource directory (`binaries/opendive-sidecar-<target-triple>/`).
    /// 3. Dev checkout: run `sidecar/main.py` with Python.
    pub fn resolve(resource_dir: Option<&Path>) -> Result<Self, String> {
        if let Ok(bin) = std::env::var("OPENDIVE_SIDECAR_BIN") {
            let bin = bin.trim();
            if !bin.is_empty() {
                return Ok(Self {
                    program: bin.to_string(),
                    args: Vec::new(),
                });
            }
        }

        let triple = env!("OPENDIVE_TARGET");
        let exe_suffix = if triple.contains("windows") {
            ".exe"
        } else {
            ""
        };
        let exe_name = format!("opendive-sidecar{exe_suffix}");
        let dir_name = format!("opendive-sidecar-{triple}");

        let mut candidates: Vec<PathBuf> = Vec::new();
        if let Some(res) = resource_dir {
            candidates.push(res.join("binaries").join(&dir_name).join(&exe_name));
            candidates.push(res.join(&dir_name).join(&exe_name));
            candidates.push(res.join(&exe_name));
        }
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                candidates.push(dir.join(&exe_name));
                candidates.push(dir.join(format!("{dir_name}{exe_suffix}")));
                candidates.push(dir.join("binaries").join(&dir_name).join(&exe_name));
            }
        }
        let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
        candidates.push(
            manifest_dir
                .join("binaries")
                .join(&dir_name)
                .join(exe_name.as_str()),
        );

        for candidate in candidates {
            if candidate.is_file() {
                return Ok(Self {
                    program: candidate.to_string_lossy().into_owned(),
                    args: Vec::new(),
                });
            }
        }

        // Development fallback: run the Python sidecar straight from the repo.
        let python = std::env::var("OPENDIVE_PYTHON").unwrap_or_else(|_| {
            if cfg!(target_os = "windows") {
                "python".to_string()
            } else {
                "python3".to_string()
            }
        });
        let mut scripts: Vec<PathBuf> = Vec::new();
        if let Some(repo) = manifest_dir.parent() {
            scripts.push(repo.join("sidecar").join("main.py"));
        }
        scripts.push(PathBuf::from("sidecar").join("main.py"));
        for script in scripts {
            if script.is_file() {
                return Ok(Self {
                    program: python,
                    args: vec![script.to_string_lossy().into_owned()],
                });
            }
        }

        Err(
            "sidecar not found: set OPENDIVE_SIDECAR_BIN, build it with \
             scripts/build-sidecar.sh, or run from the repository checkout"
                .to_string(),
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PingResult {
    pub pong: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

pub struct SidecarSupervisor {
    spec: Result<SidecarSpec, String>,
    client: Mutex<Option<RpcClient>>,
}

impl SidecarSupervisor {
    pub fn new(spec: Result<SidecarSpec, String>) -> Self {
        Self {
            spec,
            client: Mutex::new(None),
        }
    }

    pub fn spec_error(&self) -> Option<&str> {
        self.spec.as_ref().err().map(String::as_str)
    }

    /// Call a sidecar method, starting or restarting the process if needed.
    /// On failure the client is discarded so the next call respawns it.
    pub async fn call(&self, method: &str, params: Value) -> Result<Value, String> {
        let mut guard = self.client.lock().await;
        if guard.as_mut().is_some_and(|client| !client.is_alive()) {
            *guard = None;
        }
        if guard.is_none() {
            let spec = self.spec.as_ref().map_err(|e| e.clone())?;
            let client = RpcClient::spawn(&spec.program, &spec.args).await?;
            *guard = Some(client);
        }
        let result = match guard.as_mut() {
            Some(client) => client.request(method, params).await,
            None => Err("sidecar client unavailable".to_string()),
        };
        if result.is_err() {
            *guard = None;
        }
        result
    }

    /// Heartbeat / health check.
    pub async fn ping(&self) -> PingResult {
        match self.call("sys.ping", json!({})).await {
            Ok(value) => PingResult {
                pong: value.get("pong").and_then(Value::as_bool).unwrap_or(false),
                version: value
                    .get("version")
                    .and_then(Value::as_str)
                    .map(str::to_string),
                error: None,
            },
            Err(error) => PingResult {
                pong: false,
                version: None,
                error: Some(error),
            },
        }
    }

    pub async fn shutdown(&self) {
        let mut guard = self.client.lock().await;
        if let Some(client) = guard.take() {
            client.shutdown().await;
        }
    }
}
