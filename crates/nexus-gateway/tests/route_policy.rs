//! The router and the route policy must not drift.
//!
//! `build_router` registers routes one call at a time and axum keeps no
//! inspectable route table, so this test enumerates `lib.rs` the same way the
//! UI contract test does: it reads the source and extracts every `.route(...)`
//! argument, then checks each route against `policy::ROUTE_POLICIES` - the
//! single authority for the plane and role of each route. A route without an
//! entry is refused at runtime (deny by default); this test makes that
//! unreachable by failing the build instead.

use std::collections::BTreeSet;

use nexus_gateway::policy::{self, Access, Plane};

/// The value of `pub const <name>: &str = "..."` in `source`.
fn const_str(source: &str, name: &str) -> String {
    let needle = format!("pub const {name}: &str = \"");
    let start = source
        .find(&needle)
        .unwrap_or_else(|| panic!("{name} is not defined"))
        + needle.len();
    let rest = &source[start..];
    rest[..rest.find('"').expect("a closed literal")].to_owned()
}

/// Every route template `build_router` registers, in source order.
///
/// Handles both forms the router uses: a string literal and the
/// `resilience::MODEL_ROUTE` constant (resolved from `resilience.rs`).
fn registered_routes() -> Vec<String> {
    let lib = include_str!("../src/lib.rs");
    let model_route = const_str(include_str!("../src/resilience.rs"), "MODEL_ROUTE");
    let mut routes = Vec::new();
    let mut rest = lib;
    while let Some(position) = rest.find(".route(") {
        rest = rest[position + ".route(".len()..].trim_start();
        if let Some(literal) = rest.strip_prefix('"') {
            let end = literal.find('"').expect("a closed route literal");
            routes.push(literal[..end].to_owned());
        } else if rest.starts_with("resilience::MODEL_ROUTE") {
            routes.push(model_route.clone());
        } else {
            let argument: String = rest.chars().take(80).collect();
            panic!("this test cannot read the route argument: {argument}");
        }
    }
    routes
}

#[test]
fn the_router_enumeration_is_not_vacuous() {
    let routes = registered_routes();
    assert!(
        routes.len() >= 50,
        "found only {} routes: the extraction broke",
        routes.len()
    );
    for expected in [
        "/health",
        "/metrics",
        "/v1/chat/completions",
        "/v1/acp/receipt",
        "/admin/acp/review/queue",
        "/admin/authn/users/{id}",
        "/ui/{*path}",
    ] {
        assert!(
            routes.iter().any(|route| route == expected),
            "{expected} was not extracted from lib.rs"
        );
    }
}

#[test]
fn every_registered_route_has_a_policy_entry() {
    let routes = registered_routes();
    let missing: Vec<&str> = routes
        .iter()
        .map(String::as_str)
        .filter(|route| policy::policy_for(route).is_none())
        .collect();
    assert!(
        missing.is_empty(),
        "routes without a policy entry: {missing:?}"
    );
}

#[test]
fn every_policy_entry_names_a_registered_route() {
    let routes = registered_routes();
    let registered: BTreeSet<&str> = routes.iter().map(String::as_str).collect();
    let stale: Vec<&str> = policy::ROUTE_POLICIES
        .iter()
        .map(|entry| entry.route)
        .filter(|route| !registered.contains(route))
        .collect();
    assert!(
        stale.is_empty(),
        "policy entries for routes the router does not register: {stale:?}"
    );
}

#[test]
fn the_table_decides_every_route_for_every_role() {
    // The full matrix without HTTP: no route is left undecided for any role,
    // and the plane rule holds on every entry (see policy.rs for the details).
    for entry in policy::ROUTE_POLICIES {
        for role in nexus_gateway::authn::roles::Role::ALL {
            let access = policy::decide(entry, Some(role));
            match entry.plane {
                Plane::Public => assert_eq!(access, Access::Allow, "{}", entry.route),
                Plane::Operator => {
                    assert_eq!(access, Access::Forbidden, "{} as {role}", entry.route)
                }
                Plane::Tenant => assert_eq!(
                    access == Access::Allow,
                    entry.roles.contains(&role),
                    "{} as {role}",
                    entry.route
                ),
            }
        }
    }
}
