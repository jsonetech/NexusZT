use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;

use serde::Serialize;
use tauri::{AppHandle, Emitter, State};

#[derive(Default)]
pub struct GatewayProcessState {
    inner: Mutex<Option<RunningProcess>>,
}

struct RunningProcess {
    child: Child,
    pid: u32,
    config_path: String,
}

#[derive(Serialize)]
pub struct ProcessStatus {
    pub running: bool,
    pub pid: Option<u32>,
    pub config_path: Option<String>,
}

impl GatewayProcessState {
    pub fn stop_inner(&self) {
        if let Ok(mut guard) = self.inner.lock() {
            if let Some(mut proc_info) = guard.take() {
                let _ = proc_info.child.kill();
                let _ = proc_info.child.wait();
            }
        }
    }
}

fn resolve_gateway_binary() -> PathBuf {
    let exe_name = if cfg!(windows) {
        "nexus-gateway.exe"
    } else {
        "nexus-gateway"
    };
    if let Ok(current) = std::env::current_exe() {
        if let Some(dir) = current.parent() {
            let sibling = dir.join(exe_name);
            if sibling.exists() {
                return sibling;
            }
        }
    }
    let debug_bin = PathBuf::from("target").join("debug").join(exe_name);
    if debug_bin.exists() {
        return debug_bin;
    }
    let release_bin = PathBuf::from("target").join("release").join(exe_name);
    if release_bin.exists() {
        return release_bin;
    }
    PathBuf::from(exe_name)
}

fn spawn_log_reader<R: std::io::Read + Send + 'static>(
    app: AppHandle,
    stream: R,
    prefix: &'static str,
) {
    std::thread::spawn(move || {
        let reader = BufReader::new(stream);
        for line in reader.lines().map_while(Result::ok) {
            let _ = app.emit("gateway-log", format!("[{prefix}] {line}"));
        }
    });
}

#[tauri::command]
pub fn gateway_process_status(state: State<'_, GatewayProcessState>) -> ProcessStatus {
    let Ok(mut guard) = state.inner.lock() else {
        return ProcessStatus {
            running: false,
            pid: None,
            config_path: None,
        };
    };
    if let Some(proc_info) = guard.as_mut() {
        if let Ok(None) = proc_info.child.try_wait() {
            return ProcessStatus {
                running: true,
                pid: Some(proc_info.pid),
                config_path: Some(proc_info.config_path.clone()),
            };
        }
        *guard = None;
    }
    ProcessStatus {
        running: false,
        pid: None,
        config_path: None,
    }
}

#[tauri::command]
pub fn start_gateway(
    app: AppHandle,
    state: State<'_, GatewayProcessState>,
    config_path: String,
    token: Option<String>,
) -> Result<ProcessStatus, String> {
    let mut guard = state.inner.lock().map_err(|e| e.to_string())?;
    if let Some(existing) = guard.as_mut() {
        if let Ok(None) = existing.child.try_wait() {
            return Ok(ProcessStatus {
                running: true,
                pid: Some(existing.pid),
                config_path: Some(existing.config_path.clone()),
            });
        }
        *guard = None;
    }

    let bin = resolve_gateway_binary();
    let mut cmd = Command::new(&bin);
    cmd.env("NEXUS_ZT_CONFIG", &config_path)
        .env("RUST_LOG", "info")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    if let Some(tok) = token.filter(|t| !t.trim().is_empty()) {
        cmd.env("NEXUS_ZT_TOKEN", tok);
    }

    let mut child = cmd
        .spawn()
        .map_err(|e| format!("Failed to spawn {}: {e}", bin.display()))?;
    let pid = child.id();

    if let Some(stdout) = child.stdout.take() {
        spawn_log_reader(app.clone(), stdout, "stdout");
    }
    if let Some(stderr) = child.stderr.take() {
        spawn_log_reader(app, stderr, "stderr");
    }

    *guard = Some(RunningProcess {
        child,
        pid,
        config_path: config_path.clone(),
    });

    Ok(ProcessStatus {
        running: true,
        pid: Some(pid),
        config_path: Some(config_path),
    })
}

#[tauri::command]
pub fn stop_gateway(state: State<'_, GatewayProcessState>) -> ProcessStatus {
    state.stop_inner();
    ProcessStatus {
        running: false,
        pid: None,
        config_path: None,
    }
}
