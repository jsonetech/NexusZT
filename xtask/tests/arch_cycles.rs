#[allow(dead_code)]
#[path = "../src/lib.rs"]
mod xtask;

use std::collections::BTreeMap;

#[test]
fn rejects_a_workspace_dependency_cycle() {
    let graph = BTreeMap::from([
        ("alpha".to_owned(), vec!["beta".to_owned()]),
        ("beta".to_owned(), vec!["gamma".to_owned()]),
        ("gamma".to_owned(), vec!["alpha".to_owned()]),
    ]);

    let error = xtask::arch::assert_acyclic(&graph).expect_err("cycle should be rejected");
    assert!(
        error.to_string().contains("workspace dependency cycle"),
        "unexpected error: {error}"
    );
}

#[test]
fn accepts_an_acyclic_workspace_dependency_graph() {
    let graph = BTreeMap::from([
        ("alpha".to_owned(), vec!["beta".to_owned()]),
        ("beta".to_owned(), vec!["gamma".to_owned()]),
        ("gamma".to_owned(), Vec::new()),
    ]);

    xtask::arch::assert_acyclic(&graph).expect("acyclic graph should be accepted");
}
