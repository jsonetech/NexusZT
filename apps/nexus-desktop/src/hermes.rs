use std::process::Command;

use serde_json::{json, Value};

#[tauri::command]
pub fn hermes_gateway_attach(start: bool, recover: bool) -> Result<Value, String> {
    let mut cmd = Command::new("hermes");
    cmd.args(["gateway", "attach", "--json"]);
    if start {
        cmd.arg("--start");
    } else if recover {
        cmd.arg("--recover");
    }

    let output = cmd
        .output()
        .map_err(|e| format!("Failed to invoke hermes CLI: {e}"))?;

    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_owned();
    let parsed = serde_json::from_str::<Value>(&stdout).ok();

    if !output.status.success() {
        return Ok(json!({
            "ok": false,
            "exit_code": output.status.code(),
            "verdict": parsed,
            "stdout": stdout,
            "stderr": stderr,
        }));
    }

    Ok(json!({
        "ok": true,
        "attach": parsed,
    }))
}
