#[allow(dead_code)]
#[path = "../src/lib.rs"]
mod xtask;

use std::collections::BTreeMap;

fn graph(entries: &[(&str, &[&str])]) -> BTreeMap<String, Vec<String>> {
    entries
        .iter()
        .map(|(name, deps)| {
            (
                (*name).to_owned(),
                deps.iter().map(|dep| (*dep).to_owned()).collect(),
            )
        })
        .collect()
}

#[test]
fn closure_contains_a_direct_forbidden_dependency() {
    let graph = graph(&[
        ("nexus-gateway", &["nexus-browser"]),
        ("nexus-browser", &[]),
    ]);

    let closure = xtask::arch::transitive_closure(&graph, "nexus-gateway").expect("closure");
    assert!(closure.contains("nexus-browser"));
}

#[test]
fn closure_contains_a_transitive_forbidden_dependency() {
    let graph = graph(&[
        ("nexus-gateway", &["ui"]),
        ("ui", &["nexus-network"]),
        ("nexus-network", &[]),
    ]);

    let closure = xtask::arch::transitive_closure(&graph, "nexus-gateway").expect("closure");
    assert!(closure.contains("ui"));
    assert!(closure.contains("nexus-network"));
    assert!(!closure.contains("nexus-gateway"));
}

#[test]
fn closure_accepts_a_clean_gateway_graph() {
    let graph = graph(&[("nexus-gateway", &["nexus-acp"]), ("nexus-acp", &[])]);

    let closure = xtask::arch::transitive_closure(&graph, "nexus-gateway").expect("closure");
    for forbidden in ["nexus-browser", "nexus-network", "nexus-secrets"] {
        assert!(!closure.contains(forbidden));
    }
}

#[test]
fn closure_fails_closed_when_the_root_is_missing() {
    let graph = graph(&[("nexus-acp", &[])]);

    let error = xtask::arch::transitive_closure(&graph, "nexus-gateway")
        .expect_err("missing root should fail closed");
    assert!(error.to_string().contains("missing from dependency graph"));
}
