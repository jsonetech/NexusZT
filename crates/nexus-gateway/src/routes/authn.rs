//! Multi-tenant authentication endpoints: register, login, logout and me.
//!
//! `register` and `login` are public (mounted beside `/health`); `logout` and
//! `me` sit in the bearer-protected router behind the session middleware,
//! which resolves the presented token into an [`AuthContext`] extension.

use axum::{
    extract::{ConnectInfo, Extension, FromRequestParts, State},
    http::{header::RETRY_AFTER, request::Parts, HeaderMap, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use nexus_acp_wire::format_rfc3339_utc;
use rusqlite::{params, Connection, OptionalExtension};
use serde::Deserialize;
use serde_json::json;
use std::convert::Infallible;
use std::net::{IpAddr, SocketAddr};

use crate::authn::{
    context::{authn_unavailable, internal_server_error, AuthContext},
    invitations, passwords, sessions, slug,
};
use crate::state::AppState;

/// Minimum password length accepted at registration (and by the tenant
/// administration routes that create users), in characters.
pub(crate) const MIN_PASSWORD_CHARS: usize = 10;
/// Failed attempts allowed per `(ip, email)` inside one window.
const LOGIN_MAX_ATTEMPTS: i64 = 5;
/// Length of the login rate-limit window, in seconds.
const LOGIN_WINDOW_SECS: u64 = 15 * 60;
/// Role of the user registration creates.
const OWNER_ROLE: &str = "owner";

/// Request body of `POST /v1/auth/register`.
#[derive(Debug, Deserialize)]
pub struct RegisterRequest {
    /// Display name of the new tenant. Required unless an invitation names an
    /// existing tenant.
    pub tenant_name: Option<String>,
    /// Email of the first (owner) user, or of the invited user.
    pub email: String,
    /// Plaintext password; only its Argon2id hash is stored.
    pub password: String,
    /// Token of an Owner-created invitation (`nxi_...`): the user joins the
    /// inviting tenant with the invited role instead of creating a tenant.
    pub invitation_token: Option<String>,
}

/// Request body of `POST /v1/auth/login`.
#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    /// Tenant id or tenant name.
    pub tenant: String,
    /// Email of the user.
    pub email: String,
    /// Plaintext password.
    pub password: String,
}

/// Days since 1970-01-01 for a proleptic-Gregorian date (Howard Hinnant's
/// `days_from_civil`).
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    // Shift the epoch to 0000-03-01 so that the leap day is the last day of a year.
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let year_of_era = year - era * 400; // [0, 399]
    let shifted_month = (month + 9) % 12; // [0, 11], March = 0
    let day_of_year = (153 * shifted_month + 2) / 5 + day - 1; // [0, 365]
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

/// Seconds since the Unix epoch for a canonical UTC RFC 3339 timestamp
/// (`YYYY-MM-DDTHH:MM:SSZ`), or `None` for anything else.
fn unix_from_rfc3339(timestamp: &str) -> Option<u64> {
    let bytes = timestamp.as_bytes();
    if bytes.len() != 20
        || bytes[4] != b'-'
        || bytes[7] != b'-'
        || bytes[10] != b'T'
        || bytes[13] != b':'
        || bytes[16] != b':'
        || bytes[19] != b'Z'
    {
        return None;
    }
    let field = |start: usize, len: usize| timestamp.get(start..start + len)?.parse::<i64>().ok();
    let year = field(0, 4)?;
    let month = field(5, 2)?;
    let day = field(8, 2)?;
    let hour = field(11, 2)?;
    let minute = field(14, 2)?;
    let second = field(17, 2)?;
    if !(1..=12).contains(&month)
        || !(1..=31).contains(&day)
        || !(0..=23).contains(&hour)
        || !(0..=59).contains(&minute)
        || !(0..=59).contains(&second)
    {
        return None;
    }
    let days = u64::try_from(days_from_civil(year, month, day)).ok()?;
    Some(days * 86_400 + (hour * 3_600 + minute * 60 + second) as u64)
}

/// The connection's peer address, when the server provides it.
///
/// [`ConnectInfo`] itself rejects a request without connect info, which is
/// exactly what an embedded or `oneshot`-driven router is; this extractor
/// makes it optional so only the real server (which serves with connect info)
/// supplies it.
pub struct PeerAddr(Option<SocketAddr>);

impl PeerAddr {
    /// The peer address, when the server supplied one.
    #[must_use]
    pub fn socket(&self) -> Option<SocketAddr> {
        self.0
    }
}

impl<S: Send + Sync> FromRequestParts<S> for PeerAddr {
    type Rejection = Infallible;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        Ok(Self(
            parts
                .extensions
                .get::<ConnectInfo<SocketAddr>>()
                .map(|info| info.0),
        ))
    }
}

/// The caller's address for rate limiting.
///
/// The connection's peer address is the client. `X-Forwarded-For` is honored
/// only when that peer is one of the configured `gateway.trusted_proxies`
/// (a reverse proxy that appends the header): then its first entry, when it
/// parses as an IP address, names the client. Without connect info (embedding,
/// tests) the address is `"unknown"`.
pub(crate) fn client_ip(
    headers: &HeaderMap,
    peer: Option<IpAddr>,
    trusted_proxies: &[String],
) -> String {
    let Some(peer) = peer else {
        return "unknown".to_owned();
    };
    let peer = canonical_ip(peer);
    if trusted_proxies
        .iter()
        .filter_map(|proxy| proxy.trim().parse::<IpAddr>().ok())
        .any(|proxy| canonical_ip(proxy) == peer)
    {
        if let Some(forwarded) = headers
            .get("x-forwarded-for")
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.split(',').next())
            .map(str::trim)
            .and_then(|ip| ip.parse::<IpAddr>().ok())
        {
            return canonical_ip(forwarded).to_string();
        }
    }
    peer.to_string()
}

/// An IPv4-mapped IPv6 address as the IPv4 address it names, so a proxy listed
/// as `127.0.0.1` matches a peer seen as `::ffff:127.0.0.1` (dual-stack
/// listeners) and the same client never gets two rate-limit buckets.
fn canonical_ip(ip: IpAddr) -> IpAddr {
    match ip {
        IpAddr::V6(v6) => match v6.to_ipv4_mapped() {
            Some(v4) => IpAddr::V4(v4),
            None => IpAddr::V6(v6),
        },
        v4 => v4,
    }
}

/// Why a registration write was refused.
#[derive(Debug)]
enum RegisterError {
    /// The `(tenant_id, email)` pair already exists.
    Conflict,
    /// The database refused the write.
    Store(rusqlite::Error),
}

/// Inserts one user row and returns its generated id.
///
/// A constraint violation (the unique index on `(tenant_id, email)`, an
/// unknown tenant, a role outside the CHECK list) is reported as
/// [`RegisterError::Conflict`]; every other failure keeps its SQLite error.
fn insert_user(
    conn: &Connection,
    tenant_id: &str,
    email: &str,
    password_hash: &str,
    role: &str,
    created_at: &str,
) -> Result<String, RegisterError> {
    let user_id = sessions::generate_id();
    match conn.execute(
        "INSERT INTO users (id, tenant_id, email, password_hash, role, created_at) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![user_id, tenant_id, email, password_hash, role, created_at],
    ) {
        Ok(_) => Ok(user_id),
        Err(rusqlite::Error::SqliteFailure(failure, _))
            if failure.code == rusqlite::ErrorCode::ConstraintViolation =>
        {
            Err(RegisterError::Conflict)
        }
        Err(err) => Err(RegisterError::Store(err)),
    }
}

/// A user's credential material, as login needs it.
struct Credential {
    user_id: String,
    tenant_id: String,
    password_hash: String,
    role: String,
    disabled: bool,
}

/// Resolves the tenant by exact id, then exact slug, then exact name, and the
/// user by email.
///
/// The precedence is fixed: an id always wins over a slug, a slug over a name.
/// A name shared by more than one tenant is refused (no credential), never
/// resolved to the oldest one: the caller must use the id or the slug.
fn lookup_credential(
    conn: &Connection,
    tenant: &str,
    email: &str,
) -> rusqlite::Result<Option<Credential>> {
    let mut tenant_id: Option<String> = conn
        .query_row("SELECT id FROM tenants WHERE id = ?1", [tenant], |row| {
            row.get(0)
        })
        .optional()?;
    if tenant_id.is_none() {
        tenant_id = conn
            .query_row("SELECT id FROM tenants WHERE slug = ?1", [tenant], |row| {
                row.get(0)
            })
            .optional()?;
    }
    if tenant_id.is_none() {
        let by_name: Vec<String> = {
            let mut statement = conn.prepare("SELECT id FROM tenants WHERE name = ?1")?;
            let rows = statement.query_map([tenant], |row| row.get(0))?;
            rows.collect::<rusqlite::Result<_>>()?
        };
        // Exactly one tenant may answer to the name; an ambiguous name is
        // treated like an unknown one.
        if let [id] = by_name.as_slice() {
            tenant_id = Some(id.clone());
        }
    }
    let Some(tenant_id) = tenant_id else {
        return Ok(None);
    };
    conn.query_row(
        "SELECT u.id, u.tenant_id, u.password_hash, u.role, u.disabled \
         FROM users u WHERE u.tenant_id = ?1 AND u.email = ?2",
        params![tenant_id, email],
        |row| {
            Ok(Credential {
                user_id: row.get(0)?,
                tenant_id: row.get(1)?,
                password_hash: row.get(2)?,
                role: row.get(3)?,
                disabled: row.get::<_, i64>(4)? != 0,
            })
        },
    )
    .optional()
}

/// Key of the account-wide rate-limit row: failed attempts are also counted
/// per email across every address, so rotating `X-Forwarded-For` cannot reset
/// the window. It is not a valid IP, so it never collides with a real client.
const ACCOUNT_SCOPE: &str = "*";

/// Forgets every failed attempt of `email`, from every address.
fn clear_rate_limit(conn: &Connection, email: &str) -> rusqlite::Result<()> {
    conn.execute("DELETE FROM login_attempts WHERE email = ?1", [email])?;
    Ok(())
}

/// Checks one `(scope, email)` window.
///
/// Returns `Some(seconds)` when the caller must wait, `None` when the attempt
/// may proceed. An expired window (or an unreadable `window_start`) is
/// cleared first.
fn check_window(
    conn: &Connection,
    scope: &str,
    email: &str,
    now_secs: u64,
) -> rusqlite::Result<Option<u64>> {
    let row: Option<(String, i64)> = conn
        .query_row(
            "SELECT window_start, count FROM login_attempts WHERE ip = ?1 AND email = ?2",
            [scope, email],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;
    let Some((window_start, count)) = row else {
        return Ok(None);
    };
    let elapsed =
        unix_from_rfc3339(&window_start).map_or(u64::MAX, |start| now_secs.saturating_sub(start));
    if elapsed >= LOGIN_WINDOW_SECS {
        conn.execute(
            "DELETE FROM login_attempts WHERE ip = ?1 AND email = ?2",
            [scope, email],
        )?;
        return Ok(None);
    }
    if count >= LOGIN_MAX_ATTEMPTS {
        return Ok(Some((LOGIN_WINDOW_SECS - elapsed).max(1)));
    }
    Ok(None)
}

/// Checks the `(ip, email)` window and the account-wide one; the longer wait
/// wins.
fn check_rate_limit(
    conn: &Connection,
    ip: &str,
    email: &str,
    now_secs: u64,
) -> rusqlite::Result<Option<u64>> {
    let by_ip = check_window(conn, ip, email, now_secs)?;
    let by_account = check_window(conn, ACCOUNT_SCOPE, email, now_secs)?;
    Ok(match (by_ip, by_account) {
        (Some(ip_wait), Some(account_wait)) => Some(ip_wait.max(account_wait)),
        (ip_wait, account_wait) => ip_wait.or(account_wait),
    })
}

/// Counts one failed attempt in the `(ip, email)` window and in the
/// account-wide one, keeping the window of an existing row.
fn record_failure(conn: &Connection, ip: &str, email: &str, now_secs: u64) -> rusqlite::Result<()> {
    for scope in [ip, ACCOUNT_SCOPE] {
        conn.execute(
            "INSERT INTO login_attempts (ip, email, window_start, count) VALUES (?1, ?2, ?3, 1) \
             ON CONFLICT(ip, email) DO UPDATE SET count = count + 1",
            params![scope, email, format_rfc3339_utc(now_secs)],
        )?;
    }
    Ok(())
}

pub(crate) fn bad_request(detail: &str) -> Response {
    (
        StatusCode::BAD_REQUEST,
        Json(json!({ "error": "invalid_request", "detail": detail })),
    )
        .into_response()
}

pub(crate) fn conflict(detail: &str) -> Response {
    (
        StatusCode::CONFLICT,
        Json(json!({ "error": "conflict", "detail": detail })),
    )
        .into_response()
}

fn invalid_credentials() -> Response {
    // One body for every failure: it never says which part was wrong.
    (
        StatusCode::UNAUTHORIZED,
        Json(json!({ "error": "invalid credentials" })),
    )
        .into_response()
}

pub(crate) fn too_many_requests(retry_after_secs: u64) -> Response {
    let mut response = (
        StatusCode::TOO_MANY_REQUESTS,
        Json(json!({ "error": "too many attempts" })),
    )
        .into_response();
    if let Ok(value) = HeaderValue::from_str(&retry_after_secs.to_string()) {
        response.headers_mut().insert(RETRY_AFTER, value);
    }
    response
}

/// Counts the tenants of the installation (the bootstrap check).
fn count_tenants(conn: &Connection) -> rusqlite::Result<i64> {
    conn.query_row("SELECT COUNT(*) FROM tenants", [], |row| row.get(0))
}

/// 403 for a registration attempt while self-registration is disabled.
fn registration_closed() -> Response {
    (
        StatusCode::FORBIDDEN,
        Json(json!({
            "error": "registration_closed",
            "detail": "self-registration is disabled; ask an Owner for an invitation",
        })),
    )
        .into_response()
}

/// 403 for an unknown, expired, used or mismatched invitation.
fn invalid_invitation() -> Response {
    (
        StatusCode::FORBIDDEN,
        Json(json!({
            "error": "invalid_invitation",
            "detail": "the invitation is unknown, expired, already used or for another email",
        })),
    )
        .into_response()
}

/// How a register request is admitted.
enum RegistrationMode {
    /// `gateway.allow_registration` is on: create a tenant and its Owner.
    Open,
    /// No tenant exists yet: the first Owner of the installation registers.
    Bootstrap,
    /// An Owner-created invitation: join its tenant with its role.
    Invited(invitations::InvitationRow),
}

/// `POST /v1/auth/register` - create a tenant and its first (owner) user, or
/// join an existing tenant with an invitation.
///
/// Registration is closed by default (`gateway.allow_registration = false`):
/// only the first Owner of an empty installation (bootstrap) and invited
/// users are admitted, and everyone else gets a typed 403
/// (`registration_closed`). An invitation names one email and one role; it is
/// consumed in the same transaction that creates the user.
pub async fn register(
    State(state): State<AppState>,
    Json(request): Json<RegisterRequest>,
) -> Response {
    let email = request.email.trim().to_owned();
    if !email.contains('@') {
        return bad_request("email must contain '@'");
    }
    if request.password.chars().count() < MIN_PASSWORD_CHARS {
        return bad_request("password must be at least 10 characters");
    }

    let invitation_token = request
        .invitation_token
        .as_deref()
        .map(str::trim)
        .filter(|token| !token.is_empty());

    #[cfg(feature = "postgres")]
    if let Some(pool) = &state.pg_pool {
        let pg = crate::ha::pg_auth_store::PostgresAuthStore::new(pool.clone());
        let now = sessions::now_rfc3339();
        let mode = if let Some(token) = invitation_token {
            match pg.find_valid_invitation(&sessions::hash_token(token), &now) {
                Ok(Some(inv)) => RegistrationMode::Invited(inv),
                Ok(None) => return invalid_invitation(),
                Err(error) => {
                    tracing::error!(error = %error, "postgres authentication database error");
                    return internal_server_error();
                }
            }
        } else if state.config.gateway.allow_registration {
            RegistrationMode::Open
        } else {
            match pg.count_tenants() {
                Ok(0) => RegistrationMode::Bootstrap,
                Ok(_) => return registration_closed(),
                Err(error) => {
                    tracing::error!(error = %error, "postgres authentication database error");
                    return internal_server_error();
                }
            }
        };
        let tenant_name = request
            .tenant_name
            .as_deref()
            .map(str::trim)
            .filter(|name| !name.is_empty());
        if matches!(mode, RegistrationMode::Open | RegistrationMode::Bootstrap)
            && tenant_name.is_none()
        {
            return bad_request("tenant_name must not be empty");
        }
        let password_hash = match passwords::hash_password(&request.password) {
            Ok(hash) => hash,
            Err(error) => {
                tracing::error!(error = %error, "could not hash a password");
                return internal_server_error();
            }
        };
        let (tenant_id, user_id, role) = match mode {
            RegistrationMode::Invited(invitation) => {
                if !invitation.email.eq_ignore_ascii_case(&email) {
                    return invalid_invitation();
                }
                match pg.register_invited(
                    &invitation.id,
                    &invitation.tenant_id,
                    &email,
                    &password_hash,
                    &invitation.role,
                    &now,
                ) {
                    Ok(user_id) => (invitation.tenant_id, user_id, invitation.role),
                    Err(crate::ha::pg_auth_store::PgRegisterError::InvalidInvitation) => {
                        return invalid_invitation()
                    }
                    Err(crate::ha::pg_auth_store::PgRegisterError::Conflict) => {
                        return conflict("the email already exists in the tenant")
                    }
                    Err(err) => {
                        tracing::error!(error = ?err, "postgres registration error");
                        return internal_server_error();
                    }
                }
            }
            RegistrationMode::Open | RegistrationMode::Bootstrap => {
                let tname = tenant_name.expect("validated before hashing");
                let bootstrap_only = matches!(mode, RegistrationMode::Bootstrap);
                match pg.register_tenant_and_owner(
                    tname,
                    &email,
                    &password_hash,
                    &now,
                    bootstrap_only,
                ) {
                    Ok((tid, uid)) => (tid, uid, OWNER_ROLE.to_owned()),
                    Err(crate::ha::pg_auth_store::PgRegisterError::RegistrationClosed) => {
                        return registration_closed()
                    }
                    Err(crate::ha::pg_auth_store::PgRegisterError::Conflict) => {
                        return conflict("the email already exists in the tenant")
                    }
                    Err(err) => {
                        tracing::error!(error = ?err, "postgres registration error");
                        return internal_server_error();
                    }
                }
            }
        };
        return (
            StatusCode::CREATED,
            Json(json!({
                "tenantId": tenant_id,
                "userId": user_id,
                "email": email,
                "role": role,
            })),
        )
            .into_response();
    }

    let Some(store) = state.authn.as_ref() else {
        return authn_unavailable();
    };

    // Decide the mode under one short lock; Argon2 runs after it, outside.
    let mode = {
        let store = store.lock().await;
        let conn = store.connection();
        if let Some(token) = invitation_token {
            match invitations::find_valid(
                conn,
                &sessions::hash_token(token),
                &sessions::now_rfc3339(),
            ) {
                Ok(Some(invitation)) => RegistrationMode::Invited(invitation),
                Ok(None) => return invalid_invitation(),
                Err(error) => {
                    tracing::error!(error = %error, "authentication database error");
                    return internal_server_error();
                }
            }
        } else if state.config.gateway.allow_registration {
            RegistrationMode::Open
        } else {
            match count_tenants(conn) {
                Ok(0) => RegistrationMode::Bootstrap,
                Ok(_) => return registration_closed(),
                Err(error) => {
                    tracing::error!(error = %error, "authentication database error");
                    return internal_server_error();
                }
            }
        }
    };
    let tenant_name = request
        .tenant_name
        .as_deref()
        .map(str::trim)
        .filter(|name| !name.is_empty());
    if matches!(mode, RegistrationMode::Open | RegistrationMode::Bootstrap) && tenant_name.is_none()
    {
        return bad_request("tenant_name must not be empty");
    }

    // Argon2 is deliberately slow, so it runs before the store is locked again.
    let password_hash = match passwords::hash_password(&request.password) {
        Ok(hash) => hash,
        Err(error) => {
            tracing::error!(error = %error, "could not hash a password");
            return internal_server_error();
        }
    };

    let store = store.lock().await;
    let conn = store.connection();
    let now = sessions::now_rfc3339();
    let transaction = match conn.unchecked_transaction() {
        Ok(transaction) => transaction,
        Err(error) => {
            tracing::error!(error = %error, "authentication database error");
            return internal_server_error();
        }
    };
    let (tenant_id, user_id, role) = match mode {
        RegistrationMode::Invited(invitation) => {
            if !invitation.email.eq_ignore_ascii_case(&email) {
                return invalid_invitation();
            }
            // Re-checked inside the transaction: the invitation may have been
            // consumed while Argon2 was running.
            match invitations::is_live(&transaction, &invitation.id, &now) {
                Ok(true) => {}
                Ok(false) => return invalid_invitation(),
                Err(error) => {
                    tracing::error!(error = %error, "authentication database error");
                    return internal_server_error();
                }
            }
            let user_id = match insert_user(
                &transaction,
                &invitation.tenant_id,
                &email,
                &password_hash,
                &invitation.role,
                &now,
            ) {
                Ok(user_id) => user_id,
                Err(RegisterError::Conflict) => {
                    return conflict("the email already exists in the tenant")
                }
                Err(RegisterError::Store(error)) => {
                    tracing::error!(error = %error, "authentication database error");
                    return internal_server_error();
                }
            };
            match invitations::consume(&transaction, &invitation.id, &now) {
                Ok(true) => {}
                Ok(false) => return invalid_invitation(),
                Err(error) => {
                    tracing::error!(error = %error, "authentication database error");
                    return internal_server_error();
                }
            }
            (invitation.tenant_id, user_id, invitation.role)
        }
        RegistrationMode::Open | RegistrationMode::Bootstrap => {
            if matches!(mode, RegistrationMode::Bootstrap) {
                // Two first registrations can race past the unlocked check:
                // only one may bootstrap.
                match count_tenants(&transaction) {
                    Ok(0) => {}
                    Ok(_) => return registration_closed(),
                    Err(error) => {
                        tracing::error!(error = %error, "authentication database error");
                        return internal_server_error();
                    }
                }
            }
            let tenant_name = tenant_name.expect("validated before hashing");
            let slug = match slug::unique_slug(&transaction, tenant_name) {
                Ok(slug) => slug,
                Err(error) => {
                    tracing::error!(error = %error, "authentication database error");
                    return internal_server_error();
                }
            };
            let tenant_id = sessions::generate_id();
            if let Err(error) = transaction.execute(
                "INSERT INTO tenants (id, name, slug, created_at) VALUES (?1, ?2, ?3, ?4)",
                params![tenant_id, tenant_name, slug, now],
            ) {
                tracing::error!(error = %error, "authentication database error");
                return internal_server_error();
            }
            let user_id = match insert_user(
                &transaction,
                &tenant_id,
                &email,
                &password_hash,
                OWNER_ROLE,
                &now,
            ) {
                Ok(user_id) => user_id,
                Err(RegisterError::Conflict) => {
                    return conflict("the email already exists in the tenant")
                }
                Err(RegisterError::Store(error)) => {
                    tracing::error!(error = %error, "authentication database error");
                    return internal_server_error();
                }
            };
            (tenant_id, user_id, OWNER_ROLE.to_owned())
        }
    };
    if let Err(error) = transaction.commit() {
        tracing::error!(error = %error, "authentication database error");
        return internal_server_error();
    }

    (
        StatusCode::CREATED,
        Json(json!({
            "tenantId": tenant_id,
            "userId": user_id,
            "email": email,
            "role": role,
        })),
    )
        .into_response()
}

/// `POST /v1/auth/login` - check credentials and open a session.
///
/// Every failure (unknown tenant, unknown user, wrong password, disabled
/// user) answers the same 401 body, so the response never says which part was
/// wrong; each failure counts toward the rate limit, which is kept per
/// `(address, email)` and per email alone (so rotating `X-Forwarded-For`
/// cannot reset it).
pub async fn login(
    State(state): State<AppState>,
    PeerAddr(peer): PeerAddr,
    headers: HeaderMap,
    Json(request): Json<LoginRequest>,
) -> Response {
    let ip = client_ip(
        &headers,
        peer.map(|address| address.ip()),
        &state.config.gateway.trusted_proxies,
    );
    let now_secs = sessions::unix_now();
    let now = format_rfc3339_utc(now_secs);

    #[cfg(feature = "postgres")]
    if let Some(pool) = &state.pg_pool {
        let pg = crate::ha::pg_auth_store::PostgresAuthStore::new(pool.clone());
        match pg.check_rate_limit(&ip, &request.email, now_secs) {
            Ok(Some(retry_after)) => return too_many_requests(retry_after),
            Ok(None) => {}
            Err(error) => {
                tracing::error!(error = %error, "postgres authentication database error");
                return internal_server_error();
            }
        }
        let credential = match pg.lookup_credential(&request.tenant, &request.email) {
            Ok(c) => c,
            Err(error) => {
                tracing::error!(error = %error, "postgres authentication database error");
                return internal_server_error();
            }
        };
        let verified = match &credential {
            Some(c) if !c.disabled => {
                passwords::verify_password(&request.password, &c.password_hash).unwrap_or_else(
                    |err| {
                        tracing::warn!(error = %err, "could not verify a password");
                        false
                    },
                )
            }
            _ => false,
        };
        let Some(credential) = credential.filter(|_| verified) else {
            if let Err(error) = pg.record_login_failure(&ip, &request.email, now_secs) {
                tracing::error!(error = %error, "postgres authentication database error");
                return internal_server_error();
            }
            return invalid_credentials();
        };
        if let Err(error) = pg.clear_login_rate_limit(&request.email) {
            tracing::warn!(error = %error, "could not clear postgres login attempts");
        }
        let token = sessions::generate_token();
        let expires_at = sessions::expires_at(now_secs);
        if let Err(error) = pg.create_session(
            &credential.user_id,
            &sessions::hash_token(&token),
            &now,
            &expires_at,
        ) {
            tracing::error!(error = %error, "postgres authentication database error");
            return internal_server_error();
        }
        return (
            StatusCode::OK,
            Json(json!({
                "token": token,
                "userId": credential.user_id,
                "tenantId": credential.tenant_id,
                "email": request.email,
                "role": credential.role,
                "expiresAt": expires_at,
            })),
        )
            .into_response();
    }

    let Some(store) = state.authn.as_ref() else {
        return authn_unavailable();
    };

    // Rate-limit check and credential lookup, under one short lock.
    let credential = {
        let store = store.lock().await;
        let conn = store.connection();
        match check_rate_limit(conn, &ip, &request.email, now_secs) {
            Ok(Some(retry_after)) => return too_many_requests(retry_after),
            Ok(None) => {}
            Err(error) => {
                tracing::error!(error = %error, "authentication database error");
                return internal_server_error();
            }
        }
        match lookup_credential(conn, &request.tenant, &request.email) {
            Ok(credential) => credential,
            Err(error) => {
                tracing::error!(error = %error, "authentication database error");
                return internal_server_error();
            }
        }
    };

    // Argon2 is deliberately slow, so it runs without the store lock held.
    let verified = match &credential {
        Some(credential) if !credential.disabled => {
            match passwords::verify_password(&request.password, &credential.password_hash) {
                Ok(verified) => verified,
                Err(error) => {
                    tracing::warn!(error = %error, "could not verify a password");
                    false
                }
            }
        }
        _ => false,
    };

    let store = store.lock().await;
    let Some(credential) = credential.filter(|_| verified) else {
        if let Err(error) = record_failure(store.connection(), &ip, &request.email, now_secs) {
            tracing::error!(error = %error, "authentication database error");
            return internal_server_error();
        }
        return invalid_credentials();
    };

    if let Err(error) = clear_rate_limit(store.connection(), &request.email) {
        // The login itself is fine: a stale window only throttles the next attempts.
        tracing::warn!(error = %error, "could not clear the login attempts");
    }
    let token = sessions::generate_token();
    let expires_at = sessions::expires_at(now_secs);
    if let Err(error) = store.create_session(
        &credential.user_id,
        &sessions::hash_token(&token),
        &now,
        &expires_at,
    ) {
        tracing::error!(error = %error, "authentication database error");
        return internal_server_error();
    }

    (
        StatusCode::OK,
        Json(json!({
            "token": token,
            "userId": credential.user_id,
            "tenantId": credential.tenant_id,
            "email": request.email,
            "role": credential.role,
            "expiresAt": expires_at,
        })),
    )
        .into_response()
}

/// `POST /v1/auth/logout` - revoke the session the caller presents.
pub async fn logout(
    State(state): State<AppState>,
    Extension(context): Extension<AuthContext>,
) -> Response {
    #[cfg(feature = "postgres")]
    if let Some(pool) = &state.pg_pool {
        let pg = crate::ha::pg_auth_store::PostgresAuthStore::new(pool.clone());
        return match pg.revoke_session(&context.session_id, &sessions::now_rfc3339()) {
            Ok(()) => StatusCode::NO_CONTENT.into_response(),
            Err(error) => {
                tracing::error!(error = %error, "postgres authentication database error");
                internal_server_error()
            }
        };
    }
    let Some(store) = state.authn.as_ref() else {
        return authn_unavailable();
    };
    let store = store.lock().await;
    match store.revoke_session(&context.session_id, &sessions::now_rfc3339()) {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(error) => {
            tracing::error!(error = %error, "authentication database error");
            internal_server_error()
        }
    }
}

/// `GET /v1/auth/me` - the identity of the session the caller presents.
pub async fn me(Extension(context): Extension<AuthContext>) -> Response {
    (
        StatusCode::OK,
        Json(json!({
            "userId": context.user_id,
            "tenantId": context.tenant_id,
            "tenantName": context.tenant_name,
            "email": context.email,
            "role": context.role.as_str(),
        })),
    )
        .into_response()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::authn::store::AuthStore;

    const NOW: &str = "2026-06-01T12:00:00Z";

    fn temp_store() -> (tempfile::TempDir, AuthStore) {
        let dir = tempfile::tempdir().expect("temp dir");
        let store = AuthStore::open(&dir.path().join("tenants.sqlite3")).expect("open store");
        (dir, store)
    }

    fn insert_tenant(conn: &Connection, id: &str) {
        conn.execute(
            "INSERT INTO tenants (id, name, created_at) VALUES (?1, ?1, ?2)",
            params![id, NOW],
        )
        .expect("insert tenant");
    }

    #[test]
    fn rfc3339_round_trips_through_the_parser() {
        for secs in [0, 86_399, 951_782_400, 1_767_225_600, 1_781_222_400] {
            let formatted = format_rfc3339_utc(secs);
            assert_eq!(unix_from_rfc3339(&formatted), Some(secs), "{formatted}");
        }
    }

    #[test]
    fn a_non_canonical_timestamp_does_not_parse() {
        for bad in [
            "",
            "2026-06-01",
            "2026-06-01 12:00:00Z",
            "2026-06-01T12:00:00+01:00",
            "2026-13-01T12:00:00Z",
            "not a time at all....",
        ] {
            assert_eq!(unix_from_rfc3339(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn a_duplicate_email_in_the_same_tenant_is_a_conflict() {
        let (_dir, store) = temp_store();
        let conn = store.connection();
        insert_tenant(conn, "t1");
        let hash = passwords::hash_password("long enough password").expect("hash");

        insert_user(conn, "t1", "a@example.com", &hash, OWNER_ROLE, NOW).expect("first user");
        let err = insert_user(conn, "t1", "a@example.com", &hash, OWNER_ROLE, NOW)
            .expect_err("duplicate must fail");
        assert!(matches!(err, RegisterError::Conflict));

        // The same email under another tenant is a different user.
        insert_tenant(conn, "t2");
        insert_user(conn, "t2", "a@example.com", &hash, OWNER_ROLE, NOW).expect("other tenant");
    }

    #[test]
    fn the_client_address_comes_from_the_peer_unless_a_trusted_proxy_forwarded_it() {
        let peer = Some("127.0.0.1".parse().expect("ip"));
        let proxies = vec!["127.0.0.1".to_owned()];
        let mut headers = HeaderMap::new();

        // No connect info (embedding, tests): unknown, and no header is trusted.
        assert_eq!(client_ip(&headers, None, &proxies), "unknown");

        // No trusted proxy: the peer is the client and the header is ignored.
        headers.insert(
            "x-forwarded-for",
            HeaderValue::from_static("203.0.113.9, 10.0.0.1"),
        );
        assert_eq!(client_ip(&headers, peer, &[]), "127.0.0.1");
        assert_eq!(
            client_ip(
                &headers,
                Some("198.51.100.7".parse().expect("ip")),
                &proxies
            ),
            "198.51.100.7",
            "a peer outside the trusted list is the client"
        );

        // A configured proxy: its first forwarded entry is the client.
        assert_eq!(client_ip(&headers, peer, &proxies), "203.0.113.9");

        // A forwarded entry that is not an IP address is ignored.
        headers.insert("x-forwarded-for", HeaderValue::from_static("not-an-ip"));
        assert_eq!(client_ip(&headers, peer, &proxies), "127.0.0.1");
    }

    #[test]
    fn a_forwarded_ipv4_mapped_peer_matches_its_ipv4_proxy_entry() {
        let mapped: IpAddr = "::ffff:127.0.0.1".parse().expect("ip");
        let mut headers = HeaderMap::new();
        headers.insert("x-forwarded-for", HeaderValue::from_static("203.0.113.9"));
        assert_eq!(
            client_ip(&headers, Some(mapped), &["127.0.0.1".to_owned()]),
            "203.0.113.9"
        );
    }

    #[test]
    fn the_sixth_attempt_inside_the_window_waits_for_its_end() {
        let (_dir, store) = temp_store();
        let conn = store.connection();
        let start = 1_781_222_400;

        for _ in 0..LOGIN_MAX_ATTEMPTS {
            record_failure(conn, "203.0.113.9", "a@example.com", start).expect("record");
        }
        assert_eq!(
            check_rate_limit(conn, "203.0.113.9", "a@example.com", start).expect("check"),
            Some(LOGIN_WINDOW_SECS)
        );
        assert_eq!(
            check_rate_limit(conn, "203.0.113.9", "a@example.com", start + 60).expect("check"),
            Some(LOGIN_WINDOW_SECS - 60)
        );

        // Another address is a different per-address bucket, but the account
        // stays limited: rotating the address never resets the window.
        assert_eq!(
            check_rate_limit(conn, "10.0.0.1", "a@example.com", start).expect("check"),
            Some(LOGIN_WINDOW_SECS)
        );
        // Another email, or the end of the window, starts over.
        assert_eq!(
            check_rate_limit(conn, "10.0.0.1", "b@example.com", start).expect("check"),
            None
        );
        assert_eq!(
            check_rate_limit(
                conn,
                "203.0.113.9",
                "a@example.com",
                start + LOGIN_WINDOW_SECS
            )
            .expect("check"),
            None
        );
        let rows: i64 = conn
            .query_row("SELECT COUNT(*) FROM login_attempts", [], |row| row.get(0))
            .expect("count");
        assert_eq!(rows, 0, "an expired window is cleared");
    }

    #[test]
    fn a_successful_login_clears_every_address_of_the_account() {
        let (_dir, store) = temp_store();
        let conn = store.connection();
        let start = 1_781_222_400;
        record_failure(conn, "203.0.113.9", "a@example.com", start).expect("record");
        record_failure(conn, "10.0.0.1", "a@example.com", start).expect("record");
        clear_rate_limit(conn, "a@example.com").expect("clear");
        let rows: i64 = conn
            .query_row("SELECT COUNT(*) FROM login_attempts", [], |row| row.get(0))
            .expect("count");
        assert_eq!(rows, 0);
    }
}
