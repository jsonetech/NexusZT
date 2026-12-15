//! Preflight test for V0-canal ACP Registry verification (`nexus-gateway acp-agent`).

use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};

use serde_json::{json, Value};

#[test]
fn acp_agent_initialize_advertises_terminal_or_agent_auth_method() {
    let bin = env!("CARGO_BIN_EXE_nexus-gateway");
    let mut child = Command::new(bin)
        .arg("acp-agent")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn nexus-gateway acp-agent");

    {
        let stdin = child.stdin.as_mut().expect("child stdin");
        let init_req = json!({
            "jsonrpc": "2.0",
            "id": 0,
            "method": "initialize",
            "params": {
                "protocolVersion": 1,
                "clientCapabilities": { "auth": { "terminal": {} } },
                "clientInfo": { "name": "registry-preflight", "version": "0.1.0" }
            }
        });
        writeln!(stdin, "{init_req}").expect("write initialize request");
        stdin.flush().expect("flush stdin");
    }

    let stdout = child.stdout.take().expect("child stdout");
    let mut reader = BufReader::new(stdout);
    let mut line = String::new();
    let n = reader
        .read_line(&mut line)
        .expect("read initialize response");
    assert!(n > 0, "expected JSON-RPC initialize response on stdout");

    let msg: Value = serde_json::from_str(line.trim()).expect("valid JSON-RPC response");
    assert_eq!(msg["id"], 0);
    let auth_methods = msg["result"]["authMethods"]
        .as_array()
        .expect("result.authMethods must be an array");
    assert!(
        !auth_methods.is_empty(),
        "result.authMethods must not be empty"
    );
    let has_supported_type = auth_methods
        .iter()
        .any(|m| matches!(m["type"].as_str(), Some("terminal") | Some("agent")));
    assert!(
        has_supported_type,
        "authMethods must include type 'terminal' or 'agent', got: {auth_methods:?}"
    );

    drop(reader);
    let status = child.wait().expect("wait for acp-agent exit on stdin EOF");
    assert!(
        status.success(),
        "acp-agent must exit cleanly on EOF: {status}"
    );
}
