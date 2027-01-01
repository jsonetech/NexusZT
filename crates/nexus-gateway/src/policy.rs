//! Route policy: the single authority for who may call each gateway route.
//!
//! Every route `build_router` registers is classified into exactly one
//! [`Plane`]:
//!
//! - [`Plane::Public`]: served without credentials (health, the dashboard and
//!   its static assets, the auth entry points).
//! - [`Plane::Operator`]: global administration of the installation. Only the
//!   configured static operator token; no tenant session reaches it, whatever
//!   its role.
//! - [`Plane::Tenant`]: session-scoped. A session needs one of the roles the
//!   entry lists ([`crate::authn::context::ANY_ROLE`],
//!   [`crate::authn::context::OWNER_ONLY`], ...).
//!
//! The table is deny-by-default: [`guard`] refuses a route it does not classify
//! instead of letting it through, and the router test enumerates `lib.rs` so a
//! route cannot be added without an entry here.
//!
//! The static bearer token stays the operator credential (legacy operator
//! mode): operator routes always admit it, and tenant routes that predate
//! sessions keep admitting it through [`RoutePolicy::operator_token`]. It
//! carries no tenant identity, so routes that read an [`AuthContext`] require
//! a session.
//!
//! A tenant API key is a third kind of caller: it authenticates as a machine
//! identity of one tenant with the operator role, so the role check alone
//! would let it reach user, key and layout administration. [`RoutePolicy::api_key`]
//! is the second dimension that prevents that: only a route explicitly marked
//! ([`machine`]) is reachable with a machine key, whatever its role list says.
//!
//! Policies are keyed by the route template (`MatchedPath`), not by method:
//! no registered path has a method-dependent policy today, and the router test
//! fails if the policy of a path ever needs to differ per method.

use axum::{
    extract::{MatchedPath, Request},
    middleware::Next,
    response::Response,
};

use crate::authn::{
    context::{forbidden, unauthorized, AuthContext, ANY_ROLE, OWNER_ONLY},
    roles::Role,
};

/// Which authentication plane a route belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Plane {
    /// No credential: health, the dashboard, its assets, the auth entry points.
    Public,
    /// Global administration: the static operator token only.
    Operator,
    /// Session-scoped: a session with one of the listed roles.
    Tenant,
}

/// The roles allowed to seal a receipt into the attestation log.
pub const SEAL_ROLES: &[Role] = &[Role::Owner, Role::Operator];

/// One route's classification.
#[derive(Debug, Clone, Copy)]
pub struct RoutePolicy {
    /// The axum route template, exactly as `build_router` registers it.
    pub route: &'static str,
    /// The plane the route belongs to.
    pub plane: Plane,
    /// Roles admitted for a tenant session; empty outside [`Plane::Tenant`].
    pub roles: &'static [Role],
    /// Whether the static operator token is admitted (legacy operator mode).
    pub operator_token: bool,
    /// Whether a tenant API key (a machine identity) may reach the route.
    /// False for every route that belongs to a person: user, key and layout
    /// administration, session management and the operator plane.
    pub api_key: bool,
}

/// A public route: no credential.
const fn public(route: &'static str) -> RoutePolicy {
    RoutePolicy {
        route,
        plane: Plane::Public,
        roles: &[],
        operator_token: false,
        api_key: false,
    }
}

/// An operator route: the static operator token, never a session.
const fn operator(route: &'static str) -> RoutePolicy {
    RoutePolicy {
        route,
        plane: Plane::Operator,
        roles: &[],
        operator_token: true,
        api_key: false,
    }
}

/// A tenant route that requires a session: the static token has no identity.
const fn tenant(route: &'static str, roles: &'static [Role]) -> RoutePolicy {
    RoutePolicy {
        route,
        plane: Plane::Tenant,
        roles,
        operator_token: false,
        api_key: false,
    }
}

/// A tenant route that also keeps the legacy operator token (it does not read
/// an [`AuthContext`], so the token without a session can still serve it).
const fn tenant_legacy(route: &'static str, roles: &'static [Role]) -> RoutePolicy {
    RoutePolicy {
        route,
        plane: Plane::Tenant,
        roles,
        operator_token: true,
        api_key: false,
    }
}

/// Marks a tenant route as reachable by a tenant API key (the record plane:
/// sealing and reading the tenant's own evidence, never administration).
const fn machine(policy: RoutePolicy) -> RoutePolicy {
    RoutePolicy {
        api_key: true,
        ..policy
    }
}

/// The classification of every route the gateway registers.
///
/// This is the only route matrix: roles and planes live here as data, and a
/// route absent from this table is unreachable through [`guard`].
pub static ROUTE_POLICIES: &[RoutePolicy] = &[
    // Public: mounted outside the bearer layer.
    public("/"),
    public("/ui"),
    public("/ui/"),
    public("/ui/{*path}"),
    public("/fonts/{*path}"),
    public("/brand/{*path}"),
    public("/assets/{*path}"),
    public("/health"),
    public("/readyz"),
    public("/v1/auth/register"),
    public("/v1/auth/login"),
    // The account-free verifier: any holder of a bundle may check it.
    public("/v1/verify"),
    // Operator: global administration, metrics and readiness.
    operator("/ready"),
    operator("/metrics"),
    operator("/admin/errors"),
    operator("/admin/arbiter"),
    operator("/admin/arbiter/preview"),
    operator("/admin/arbiter/toggle"),
    operator("/admin/overview"),
    operator("/admin/network"),
    operator("/admin/browsers"),
    operator("/admin/acp/receipts"),
    operator("/admin/acp/violations"),
    operator("/admin/acp/receipts/verify"),
    operator("/admin/acp/correlation"),
    operator("/admin/acp/posture"),
    operator("/admin/acp/review/queue"),
    operator("/admin/acp/review/ack"),
    operator("/admin/acp/review/decide"),
    operator("/admin/acp-hub/agents"),
    operator("/admin/acp-hub/agents/{id}/toggle"),
    operator("/admin/acp-hub/agents/{id}/mode"),
    operator("/admin/acp-hub/agents/{id}/install"),
    operator("/admin/acp-hub/config"),
    operator("/admin/acp-hub/presets"),
    operator("/admin/acp-hub/sync"),
    operator("/admin/backup"),
    operator("/admin/backup/verify"),
    // Tenant: session-scoped, the static token has no identity here.
    tenant("/v1/auth/me", ANY_ROLE),
    tenant("/v1/auth/logout", ANY_ROLE),
    tenant("/v1/invitations", OWNER_ONLY),
    tenant("/admin/authn/users", OWNER_ONLY),
    tenant("/admin/authn/users/{id}", OWNER_ONLY),
    tenant("/admin/authn/users/{id}/revoke-sessions", OWNER_ONLY),
    tenant("/v1/tenant/keys", OWNER_ONLY),
    // API keys are administered by a person (an Owner), never by a machine
    // key: a key that could mint keys would never expire.
    tenant("/v1/tenant/api-keys", OWNER_ONLY),
    tenant("/v1/tenant/api-keys/{id}/revoke", OWNER_ONLY),
    // The profile read is part of the machine plane: an ingest client needs
    // the active profile's schemas.
    machine(tenant("/v1/profile", ANY_ROLE)),
    machine(tenant("/v1/profile/catalog", ANY_ROLE)),
    tenant("/admin/tenants/{id}/profile", OWNER_ONLY),
    tenant("/v1/ui/layout", ANY_ROLE),
    tenant("/v1/ui/layout/reset", ANY_ROLE),
    tenant("/v1/ui/layout/export", ANY_ROLE),
    tenant("/v1/ui/layout/import", ANY_ROLE),
    // The caller's own receipt log: resolved from the session tenant, so
    // there is nothing to name another tenant's log with.
    machine(tenant("/v1/acp/receipts", ANY_ROLE)),
    // Tenant: legacy routes, the operator token is still admitted.
    tenant_legacy("/v1/models", ANY_ROLE),
    tenant_legacy("/v1/landmarks/latest", ANY_ROLE),
    tenant_legacy("/v1/landmarks/status", ANY_ROLE),
    tenant_legacy("/v1/landmarks/standalone", ANY_ROLE),
    tenant_legacy("/v1/landmarks/{tree_size}", ANY_ROLE),
    tenant_legacy("/v1/anchor", SEAL_ROLES),
    tenant_legacy("/v1/anchor/status", ANY_ROLE),
    machine(tenant_legacy("/v1/acp/receipt", SEAL_ROLES)),
    // Typed records: the tenant's active profile decides the schema, so the
    // request needs a session identity (the static token names no tenant).
    // These are the routes a machine key is for: sealing evidence in batches.
    machine(tenant("/v1/records", SEAL_ROLES)),
    machine(tenant("/v1/records/corrections", SEAL_ROLES)),
    machine(tenant("/v1/records/salted-commitment", SEAL_ROLES)),
    machine(tenant("/v1/records/verify-commitment", ANY_ROLE)),
    machine(tenant("/v1/records/salted-commitments", ANY_ROLE)),
    machine(tenant("/v1/records/batch", SEAL_ROLES)),
    // Evidence Plane (tenant-scoped; machine keys may ingest events, open
    // interrupts, resume threads, and post 2(f)/2(g) CI artifacts, never
    // administer inventory, human reviews, or retention policies).
    tenant("/v1/evidence/systems", ANY_ROLE),
    tenant("/v1/evidence/systems/{id}", ANY_ROLE),
    tenant("/v1/evidence/systems/{id}/assessment", SEAL_ROLES),
    machine(tenant("/v1/evidence/events", SEAL_ROLES)),
    machine(tenant("/v1/evidence/events/batch", SEAL_ROLES)),
    machine(tenant(
        "/v1/evidence/correlations/{correlation_id}",
        ANY_ROLE,
    )),
    machine(tenant("/v1/evidence/oversight/interrupts", SEAL_ROLES)),
    tenant("/v1/evidence/oversight/queue", ANY_ROLE),
    tenant("/v1/evidence/oversight/{id}/ack", SEAL_ROLES),
    tenant("/v1/evidence/oversight/{id}/decide", SEAL_ROLES),
    machine(tenant(
        "/v1/evidence/oversight/resume/{thread_id}",
        SEAL_ROLES,
    )),
    machine(tenant("/v1/evidence/changes", ANY_ROLE)),
    machine(tenant("/v1/evidence/tests", ANY_ROLE)),
    tenant("/v1/evidence/retention", ANY_ROLE),
    tenant("/v1/evidence/export/{system_id}", SEAL_ROLES),
    tenant("/v1/evidence/metrics", ANY_ROLE),
    // Clean-room ARTEX API (tenant-scoped SQLite + SSE).
    tenant("/api/artex/tasks", ANY_ROLE),
    tenant("/api/artex/tasks/{task_id}/goals", ANY_ROLE),
    tenant("/api/artex/tasks/{task_id}/findings", ANY_ROLE),
    tenant(
        "/api/artex/tasks/{task_id}/findings/{finding_id}/traffic",
        ANY_ROLE,
    ),
    tenant("/api/artex/tasks/{task_id}/exchanges", SEAL_ROLES),
    tenant("/api/artex/exchanges/{exchange_id}", ANY_ROLE),
    tenant("/api/artex/tasks/{task_id}/assets", ANY_ROLE),
    tenant("/api/artex/tasks/{task_id}/capabilities", ANY_ROLE),
    tenant("/api/artex/tasks/{task_id}/intercept-rules", ANY_ROLE),
    tenant("/api/artex/tasks/{task_id}/lessons", ANY_ROLE),
    tenant("/api/artex/tasks/{task_id}/anchor", ANY_ROLE),
    tenant("/api/artex/events", ANY_ROLE),
    tenant("/api/artex/approvals", ANY_ROLE),
    tenant("/api/artex/approvals/{approval_id}/decide", SEAL_ROLES),
    // Clean-room AI-Infra-Guard scanner.
    tenant("/api/ai-guard/rules", ANY_ROLE),
    tenant("/api/ai-guard/scan", ANY_ROLE),
    // Opt-in, Owner-only local terminal.
    tenant("/api/terminal/status", ANY_ROLE),
    tenant("/api/terminal/exec", OWNER_ONLY),
    // Clean-room ScopeSentry orchestration (no host execution).
    tenant("/api/scope/status", ANY_ROLE),
    tenant("/api/scope/validate", ANY_ROLE),
    tenant("/api/scope/prepare", ANY_ROLE),
    // Clean-room DeepSeek Harness core.
    tenant("/api/harness/manifest", ANY_ROLE),
    tenant("/api/harness/layout", ANY_ROLE),
    tenant("/api/harness/layout/op", ANY_ROLE),
    tenant("/api/harness/sessions", ANY_ROLE),
    tenant("/api/harness/sessions/{session_id}/conversation", ANY_ROLE),
    tenant("/api/harness/sessions/{session_id}/search", ANY_ROLE),
    tenant("/api/harness/sessions/{session_id}/plan", ANY_ROLE),
    tenant("/api/harness/sessions/{session_id}/events", ANY_ROLE),
    tenant("/api/harness/sessions/{session_id}/goal", ANY_ROLE),
    tenant("/api/harness/presets", ANY_ROLE),
    tenant("/api/harness/guards", ANY_ROLE),
    tenant("/api/harness/schedules", ANY_ROLE),
    tenant("/api/harness/subagents", ANY_ROLE),
    tenant("/api/harness/sessions/{session_id}/deliverables", ANY_ROLE),
    tenant("/api/harness/interactions", ANY_ROLE),
    tenant("/api/harness/feedback", ANY_ROLE),
    tenant("/api/harness/attachments", ANY_ROLE),
    tenant("/api/harness/identity", ANY_ROLE),
    tenant("/api/harness/settings", ANY_ROLE),
    tenant("/api/harness/sessions/{session_id}/jobs", ANY_ROLE),
    tenant("/api/harness/storage/changes", ANY_ROLE),
    tenant("/api/harness/subprocess/policy", ANY_ROLE),
    tenant("/api/harness/auth/sources", ANY_ROLE),
    tenant("/api/harness/sessions/{session_id}/approval", ANY_ROLE),
    tenant("/api/harness/sessions/{session_id}/tokens", ANY_ROLE),
    tenant("/api/harness/mcp/servers", ANY_ROLE),
    tenant("/api/harness/prompt/assembly", ANY_ROLE),
    tenant("/api/harness/tools", ANY_ROLE),
    tenant("/api/harness/sandbox/policy", ANY_ROLE),
    tenant("/api/harness/sessions/{session_id}/permissions", ANY_ROLE),
    tenant("/api/harness/sessions/{session_id}/title", ANY_ROLE),
    tenant("/api/harness/sessions/{session_id}/worktree", ANY_ROLE),
    tenant("/api/harness/sessions/{session_id}/cwd", ANY_ROLE),
    tenant("/api/harness/sessions/{session_id}/references", ANY_ROLE),
    tenant("/api/harness/webhooks/validate", ANY_ROLE),
    tenant("/api/harness/sessions/{session_id}/todos", ANY_ROLE),
    tenant("/api/harness/exec-hosts", ANY_ROLE),
    tenant("/api/harness/sessions/{session_id}/questions", ANY_ROLE),
    tenant("/api/harness/sessions/{session_id}/projections", ANY_ROLE),
    tenant("/api/harness/sessions/{session_id}/query/events", ANY_ROLE),
    tenant("/api/harness/sessions/{session_id}/telemetry/ledger", ANY_ROLE),
    tenant("/api/harness/shell/resolve", ANY_ROLE),
    tenant("/api/harness/fs/edit/preview", ANY_ROLE),
    tenant("/api/harness/scopes", ANY_ROLE),
    tenant("/api/harness/sessions/{session_id}/search/fields", ANY_ROLE),
    tenant("/api/harness/sidebar/tabs", ANY_ROLE),
    tenant("/api/harness/stream/assemble", ANY_ROLE),
    tenant("/api/harness/client/boot-graph", ANY_ROLE),
    tenant("/api/harness/client/resources", ANY_ROLE),
    tenant("/api/harness/extensions", ANY_ROLE),
    tenant("/api/harness/boot/status", ANY_ROLE),
    tenant("/api/harness/account/status", ANY_ROLE),
    tenant("/api/harness/typert/status", ANY_ROLE),
    tenant("/api/harness/otel/status", ANY_ROLE),
    tenant("/api/harness/lsp/providers", ANY_ROLE),
    tenant("/api/harness/ssh/validate", ANY_ROLE),
    tenant("/api/harness/ptc/resolve", ANY_ROLE),
    tenant("/api/harness/forge/providers", ANY_ROLE),
    tenant("/api/harness/im/status", ANY_ROLE),
    tenant("/api/harness/liveshare/policy", ANY_ROLE),
    tenant("/api/harness/terminal/sessions", ANY_ROLE),
    tenant("/api/harness/web/providers", ANY_ROLE),
    tenant("/api/harness/web-client/read-state", ANY_ROLE),
    tenant("/api/harness/web-server/validate-host", ANY_ROLE),
    tenant("/api/harness/claude-code-mods", ANY_ROLE),
    tenant("/api/harness/browser-use/status", ANY_ROLE),
    tenant("/api/harness/computer-use/status", ANY_ROLE),
    tenant("/api/harness/office-kit/status", ANY_ROLE),
    tenant("/api/harness/read-aloud/plan", ANY_ROLE),
    tenant("/api/harness/shared-texture/status", ANY_ROLE),
    tenant("/api/harness/translation/resolve", ANY_ROLE),
    tenant("/api/harness/voice-input/providers", ANY_ROLE),
    tenant("/api/harness/adapters/ssh/probe", OWNER_ONLY),
    tenant("/api/harness/adapters/lsp/probe", OWNER_ONLY),
    tenant("/api/harness/adapters/otel/export", SEAL_ROLES),
    tenant("/api/harness/adapters/speech/status", ANY_ROLE),
    tenant("/api/harness/adapters/speech/tts", SEAL_ROLES),
    tenant("/api/harness/adapters/web/fetch", SEAL_ROLES),
    tenant("/api/harness/events", ANY_ROLE),
    // Always compiled: tests/route_policy.rs statically scans lib.rs source text
    // (cfg-unaware), so gating these entries on the a2a feature made default-feature
    // test runs report the registered a2a routes as missing a policy entry. Inert
    // when the feature is off: policy_for is only consulted for served routes.
    machine(tenant("/a2a/jsonrpc", SEAL_ROLES)),
    machine(tenant("/a2a/rest/{*path}", SEAL_ROLES)),
    tenant_legacy("/v1/chat/completions", ANY_ROLE),
    tenant_legacy("/v1/mcp", ANY_ROLE),
];

/// The policy of `route` (the matched route template), if it is classified.
#[must_use]
pub fn policy_for(route: &str) -> Option<&'static RoutePolicy> {
    ROUTE_POLICIES.iter().find(|policy| policy.route == route)
}

/// What the policy decides for one request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Access {
    /// The request may reach the handler.
    Allow,
    /// The caller is authenticated but not admitted (403).
    Forbidden,
    /// The route needs a session and the request has none (401).
    Unauthorized,
}

/// Decides `policy` for a request whose session role is `session` (`None` when
/// the bearer middleware admitted the static operator token).
#[must_use]
pub fn decide(policy: &RoutePolicy, session: Option<Role>) -> Access {
    match (policy.plane, session) {
        (Plane::Public, _) => Access::Allow,
        // The operator token was validated by the bearer middleware; a
        // session is a tenant identity and never reaches this plane.
        (Plane::Operator, None) => Access::Allow,
        (Plane::Operator, Some(_)) => Access::Forbidden,
        (Plane::Tenant, Some(role)) => {
            if policy.roles.contains(&role) {
                Access::Allow
            } else {
                Access::Forbidden
            }
        }
        (Plane::Tenant, None) => {
            if policy.operator_token {
                Access::Allow
            } else {
                Access::Unauthorized
            }
        }
    }
}

/// Enforces [`ROUTE_POLICIES`] after [`crate::authn::context::session_auth`].
///
/// It reads the matched route template from the request extensions and the
/// resolved session (if any) from the [`AuthContext`]. A route with no policy
/// entry is refused for everyone: deny by default.
pub async fn guard(request: Request, next: Next) -> Response {
    let Some(policy) = request
        .extensions()
        .get::<MatchedPath>()
        .and_then(|matched| policy_for(matched.as_str()))
    else {
        // Fail closed: an unclassified route is unreachable.
        return forbidden();
    };
    let (session, is_api_key) = match request.extensions().get::<AuthContext>() {
        Some(context) => (Some(context.role), context.api_key_id.is_some()),
        None => (None, false),
    };
    // A machine key has a role, so the role matrix alone would admit it where
    // a person is meant. The route must be marked for machines as well.
    if is_api_key && !policy.api_key {
        return forbidden();
    }
    match decide(policy, session) {
        Access::Allow => next.run(request).await,
        Access::Forbidden => forbidden(),
        Access::Unauthorized => unauthorized(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_route_is_classified_once() {
        let mut routes: Vec<&str> = ROUTE_POLICIES.iter().map(|policy| policy.route).collect();
        let count = routes.len();
        routes.sort_unstable();
        routes.dedup();
        assert_eq!(routes.len(), count, "each route appears once");
    }

    #[test]
    fn the_planes_are_shaped_as_documented() {
        for policy in ROUTE_POLICIES {
            match policy.plane {
                Plane::Public => {
                    assert!(
                        policy.roles.is_empty(),
                        "{}: public routes have no roles",
                        policy.route
                    );
                    assert!(
                        !policy.operator_token,
                        "{}: public routes need no token",
                        policy.route
                    );
                    assert!(
                        !policy.api_key,
                        "{}: public routes need no key",
                        policy.route
                    );
                }
                Plane::Operator => {
                    assert!(
                        policy.roles.is_empty(),
                        "{}: no session reaches the operator plane",
                        policy.route
                    );
                    assert!(
                        policy.operator_token,
                        "{}: the operator token is the credential",
                        policy.route
                    );
                    assert!(
                        !policy.api_key,
                        "{}: a machine key never reaches the operator plane",
                        policy.route
                    );
                }
                Plane::Tenant => {
                    assert!(
                        !policy.roles.is_empty(),
                        "{}: a tenant route admits some role",
                        policy.route
                    );
                    for role in policy.roles {
                        assert!(
                            Role::ALL.contains(role),
                            "{}: unknown role {role}",
                            policy.route
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn a_session_never_reaches_the_operator_plane() {
        for policy in ROUTE_POLICIES
            .iter()
            .filter(|policy| policy.plane == Plane::Operator)
        {
            for role in Role::ALL {
                assert_eq!(
                    decide(policy, Some(role)),
                    Access::Forbidden,
                    "{} as {role}",
                    policy.route
                );
            }
        }
    }

    #[test]
    fn a_session_reaches_only_its_role_in_the_tenant_plane() {
        for policy in ROUTE_POLICIES
            .iter()
            .filter(|policy| policy.plane == Plane::Tenant)
        {
            for role in Role::ALL {
                let expected = if policy.roles.contains(&role) {
                    Access::Allow
                } else {
                    Access::Forbidden
                };
                assert_eq!(
                    decide(policy, Some(role)),
                    expected,
                    "{} as {role}",
                    policy.route
                );
            }
        }
    }

    #[test]
    fn sealing_is_owner_or_operator_only() {
        for route in ["/v1/acp/receipt", "/v1/records", "/v1/records/corrections"] {
            let seal = policy_for(route).expect("the seal route is classified");
            assert_eq!(seal.plane, Plane::Tenant, "{route}");
            for (role, expected) in [
                (Role::Owner, Access::Allow),
                (Role::Operator, Access::Allow),
                (Role::Verifier, Access::Forbidden),
                (Role::Auditor, Access::Forbidden),
            ] {
                assert_eq!(decide(seal, Some(role)), expected, "{route} as {role}");
            }
        }
        // The typed record routes resolve the tenant's profile: no session,
        // no tenant, so the static operator token is not admitted there.
        for route in ["/v1/records", "/v1/records/corrections"] {
            let policy = policy_for(route).expect("classified");
            assert_eq!(decide(policy, None), Access::Unauthorized, "{route}");
        }
    }

    #[test]
    fn the_operator_token_keeps_its_legacy_routes_and_loses_the_sessions() {
        for policy in ROUTE_POLICIES {
            if policy.plane == Plane::Operator || policy.operator_token {
                assert_eq!(decide(policy, None), Access::Allow, "{}", policy.route);
            }
        }
        for route in [
            "/v1/auth/me",
            "/v1/auth/logout",
            "/admin/authn/users",
            "/v1/tenant/keys",
        ] {
            let policy = policy_for(route).expect("classified");
            assert_eq!(decide(policy, None), Access::Unauthorized, "{route}");
        }
    }

    #[test]
    fn an_unclassified_route_has_no_policy() {
        assert!(policy_for("/admin/not-a-route").is_none());
        assert!(policy_for("").is_none());
    }

    #[test]
    fn a_machine_key_reaches_only_the_record_plane() {
        // A machine route is a tenant route where the operator role (the key's
        // role) is admitted: the flag never widens a role list.
        for policy in ROUTE_POLICIES.iter().filter(|policy| policy.api_key) {
            assert_eq!(
                policy.plane,
                Plane::Tenant,
                "{}: only tenant routes are machine routes",
                policy.route
            );
            assert!(
                policy.roles.contains(&Role::Operator),
                "{}: a machine key acts as operator",
                policy.route
            );
        }
        // The record plane is reachable by a machine key...
        for route in [
            "/v1/records",
            "/v1/records/corrections",
            "/v1/records/batch",
            "/v1/acp/receipt",
            "/v1/acp/receipts",
            "/v1/profile",
        ] {
            assert!(
                policy_for(route).expect("classified").api_key,
                "{route} is a machine route"
            );
        }
        // ...and the administration of a person is not, whatever the role.
        for route in [
            "/v1/tenant/api-keys",
            "/v1/tenant/api-keys/{id}/revoke",
            "/v1/tenant/keys",
            "/v1/auth/me",
            "/v1/auth/logout",
            "/v1/ui/layout",
            "/admin/authn/users",
            "/v1/invitations",
            "/admin/overview",
        ] {
            assert!(
                !policy_for(route).expect("classified").api_key,
                "{route} must not be reachable by a machine key"
            );
        }
    }
}
