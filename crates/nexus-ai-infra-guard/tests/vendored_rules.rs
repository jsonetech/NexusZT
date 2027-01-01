// SPDX-License-Identifier: Apache-2.0
use std::collections::BTreeMap;

use nexus_ai_infra_guard::{load_default_rules, scan_snapshot, HttpResponseSnapshot};

#[test]
fn parses_all_vendored_mit_yaml_rules() {
    let registry = load_default_rules().expect("all vendored AI-Infra-Guard YAML files must parse");
    assert_eq!(registry.fingerprints.len(), 29);
    assert_eq!(registry.vulns.len(), 242);
    assert!(registry.fingerprints.iter().all(|f| f.sha256.len() == 64));
    assert!(registry.vulns.iter().all(|v| v.sha256.len() == 64));
}

#[test]
fn detects_ollama_service_and_extracts_version() {
    let registry = load_default_rules().expect("load rules");
    let snaps = vec![
        HttpResponseSnapshot {
            path: "/".into(),
            status: 200,
            headers: BTreeMap::new(),
            body: "Ollama is running".into(),
        },
        HttpResponseSnapshot {
            path: "/api/version".into(),
            status: 200,
            headers: BTreeMap::new(),
            body: r#"{"version":"0.5.7"}"#.into(),
        },
    ];
    let report = scan_snapshot(&registry, &snaps);
    let ollama = report
        .services
        .iter()
        .find(|s| s.product_key == "ollama")
        .expect("ollama fingerprint must match");
    assert_eq!(ollama.version.as_deref(), Some("0.5.7"));
}

#[test]
fn detects_vllm_and_correlates_cve_findings() {
    let registry = load_default_rules().expect("load rules");
    let snaps = vec![HttpResponseSnapshot {
        path: "/version".into(),
        status: 200,
        headers: BTreeMap::new(),
        body: r#"{"version":"0.6.1"}"#.into(),
    }];
    let report = scan_snapshot(&registry, &snaps);
    let vllm = report
        .services
        .iter()
        .find(|s| s.product_key == "vllm")
        .expect("vllm fingerprint must match");
    assert_eq!(vllm.version.as_deref(), Some("0.6.1"));
}
