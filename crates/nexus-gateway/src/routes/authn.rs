//! Multi-tenant authentication endpoints: register, login, logout and me.
//!
//! `register` and `login` are public (mounted beside `/health`); `logout` and
//! `me` sit in the bearer-protected router and resolve the session token the
//! caller presents. The session extractor here is deliberately local: U4 turns
//! it into middleware carrying an `AuthContext`.

use std::time::{SystemTime, UNIX_EPOCH};

use axum::{
    extract::State,
    http::{
        header::{AUTHORIZATION, RETRY_AFTER},
        HeaderMap, HeaderValue, StatusCode,
    },
    response::{IntoResponse, Response},
    Json,
};
use nexus_acp_wire::format_rfc3339_utc;
use rusqlite::{params, Connection, OptionalExtension};
use serde::Deserialize;
use serde_json::json;

use crate::authn::{passwords, sessions, store::AuthStore};
use crate::state::AppState;

/// Minimum password length accepted at registration, in characters.
const MIN_PASSWORD_CHARS: usize = 10;
/// Failed attempts allowed per `(ip, email)` inside one window.
const LOGIN_MAX_ATTEMPTS: i64 = 5;
/// Length of the login rate-limit window, in seconds.
const LOGIN_WINDOW_SECS: u64 = 15 * 60;
/// Lifetime of a session created by `login`, in seconds.
const SESSION_TTL_SECS: u64 = 24 * 60 * 60;
/// Role of the user registration creates.
const OWNER_ROLE: &str = "owner";

/// Request body of `POST /v1/auth/register`.
#[derive(Debug, Deserialize)]
pub struct RegisterRequest {
    /// Display name of the new tenant.
    pub tenant_name: String,
    /// Email of the first (owner) user.
    pub email: String,
    /// Plaintext password; only its Argon2id hash is stored.
    pub password: String,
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

/// Seconds since the Unix epoch (0 for a clock set before 1970).
fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs())
}

/// Canonical UTC RFC 3339 timestamp for the current second.
fn now_rfc3339() -> String {
    format_rfc3339_utc(unix_now())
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

/// The caller's address for rate limiting: the first `X-Forwarded-For` entry
/// when a proxy sent one, else `"unknown"`.
///
/// The gateway is served without socket connect info (`into_make_service`),
/// so there is no peer address to fall back to, and adding one would change
/// how the server is served.
fn client_ip(headers: &HeaderMap) -> String {
    headers
        .get("x-forwarded-for")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split(',').next())
        .map(str::trim)
        .filter(|ip| !ip.is_empty())
        .unwrap_or("unknown")
        .to_owned()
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

/// Resolves the tenant by exact id or exact name, then the user by email.
///
/// A duplicate tenant name (possible because registration always creates a
/// new tenant) resolves to the oldest one.
fn lookup_credential(
    conn: &Connection,
    tenant: &str,
    email: &str,
) -> rusqlite::Result<Option<Credential>> {
    let tenant_id: Option<String> = conn
        .query_row(
            "SELECT id FROM tenants WHERE id = ?1 OR name = ?1 ORDER BY created_at, id LIMIT 1",
            [tenant],
            |row| row.get(0),
        )
        .optional()?;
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

/// Forgets the failed attempts of one `(ip, email)` pair.
fn clear_rate_limit(conn: &Connection, ip: &str, email: &str) -> rusqlite::Result<()> {
    conn.execute(
        "DELETE FROM login_attempts WHERE ip = ?1 AND email = ?2",
        [ip, email],
    )?;
    Ok(())
}

/// Checks the `(ip, email)` window.
///
/// Returns `Some(seconds)` when the caller must wait, `None` when the attempt
/// may proceed. An expired window (or an unreadable `window_start`) is
/// cleared first.
fn check_rate_limit(
    conn: &Connection,
    ip: &str,
    email: &str,
    now_secs: u64,
) -> rusqlite::Result<Option<u64>> {
    let row: Option<(String, i64)> = conn
        .query_row(
            "SELECT window_start, count FROM login_attempts WHERE ip = ?1 AND email = ?2",
            [ip, email],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;
    let Some((window_start, count)) = row else {
        return Ok(None);
    };
    let elapsed =
        unix_from_rfc3339(&window_start).map_or(u64::MAX, |start| now_secs.saturating_sub(start));
    if elapsed >= LOGIN_WINDOW_SECS {
        clear_rate_limit(conn, ip, email)?;
        return Ok(None);
    }
    if count >= LOGIN_MAX_ATTEMPTS {
        return Ok(Some((LOGIN_WINDOW_SECS - elapsed).max(1)));
    }
    Ok(None)
}

/// Counts one failed attempt, keeping the window of an existing row.
fn record_failure(conn: &Connection, ip: &str, email: &str, now_secs: u64) -> rusqlite::Result<()> {
    conn.execute(
        "INSERT INTO login_attempts (ip, email, window_start, count) VALUES (?1, ?2, ?3, 1) \
         ON CONFLICT(ip, email) DO UPDATE SET count = count + 1",
        params![ip, email, format_rfc3339_utc(now_secs)],
    )?;
    Ok(())
}

/// The identity behind a presented session token.
struct Identity {
    session_id: String,
    user_id: String,
    tenant_id: String,
    tenant_name: String,
    email: String,
    role: String,
}

/// Extracts `Bearer <token>` from the request headers.
fn bearer_token(headers: &HeaderMap) -> Option<&str> {
    headers
        .get(AUTHORIZATION)?
        .to_str()
        .ok()?
        .strip_prefix("Bearer ")
        .filter(|token| !token.is_empty())
}

/// Resolves the presented session token to a live session and its user.
///
/// This is the minimal extractor `logout` and `me` share; U4 generalizes it
/// into middleware with an `AuthContext`.
fn load_identity(store: &AuthStore, headers: &HeaderMap, now: &str) -> Result<Identity, Response> {
    let token = bearer_token(headers).ok_or_else(unauthorized)?;
    let session = store
        .valid_session(&sessions::hash_token(token), now)
        .map_err(|error| {
            tracing::error!(error = %error, "authentication database error");
            internal_server_error()
        })?
        .ok_or_else(unauthorized)?;
    let row = store
        .connection()
        .query_row(
            "SELECT u.tenant_id, t.name, u.email, u.role, u.disabled \
             FROM users u JOIN tenants t ON t.id = u.tenant_id WHERE u.id = ?1",
            [&session.user_id],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, i64>(4)?,
                ))
            },
        )
        .optional()
        .map_err(|error| {
            tracing::error!(error = %error, "authentication database error");
            internal_server_error()
        })?;
    let Some((tenant_id, tenant_name, email, role, disabled)) = row else {
        return Err(unauthorized());
    };
    if disabled != 0 {
        return Err(unauthorized());
    }
    Ok(Identity {
        session_id: session.id,
        user_id: session.user_id,
        tenant_id,
        tenant_name,
        email,
        role,
    })
}

fn bad_request(detail: &str) -> Response {
    (
        StatusCode::BAD_REQUEST,
        Json(json!({ "error": "invalid_request", "detail": detail })),
    )
        .into_response()
}

fn conflict() -> Response {
    (
        StatusCode::CONFLICT,
        Json(json!({ "error": "conflict", "detail": "the email already exists in the tenant" })),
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

fn unauthorized() -> Response {
    StatusCode::UNAUTHORIZED.into_response()
}

fn internal_server_error() -> Response {
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        Json(json!({ "error": "internal" })),
    )
        .into_response()
}

fn authn_unavailable() -> Response {
    (
        StatusCode::SERVICE_UNAVAILABLE,
        Json(json!({ "error": "authn_unavailable" })),
    )
        .into_response()
}

fn too_many_requests(retry_after_secs: u64) -> Response {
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

/// `POST /v1/auth/register` - create a tenant and its first (owner) user.
pub async fn register(
    State(state): State<AppState>,
    Json(request): Json<RegisterRequest>,
) -> Response {
    let tenant_name = request.tenant_name.trim();
    if tenant_name.is_empty() {
        return bad_request("tenant_name must not be empty");
    }
    if !request.email.contains('@') {
        return bad_request("email must contain '@'");
    }
    if request.password.chars().count() < MIN_PASSWORD_CHARS {
        return bad_request("password must be at least 10 characters");
    }

    // Argon2 is deliberately slow, so it runs before the store is locked.
    let password_hash = match passwords::hash_password(&request.password) {
        Ok(hash) => hash,
        Err(error) => {
            tracing::error!(error = %error, "could not hash a password");
            return internal_server_error();
        }
    };

    let Some(store) = state.authn.as_ref() else {
        return authn_unavailable();
    };
    let store = store.lock().await;
    let conn = store.connection();
    let now = now_rfc3339();
    let tenant_id = sessions::generate_id();

    let transaction = match conn.unchecked_transaction() {
        Ok(transaction) => transaction,
        Err(error) => {
            tracing::error!(error = %error, "authentication database error");
            return internal_server_error();
        }
    };
    if let Err(error) = transaction.execute(
        "INSERT INTO tenants (id, name, created_at) VALUES (?1, ?2, ?3)",
        params![tenant_id, tenant_name, now],
    ) {
        tracing::error!(error = %error, "authentication database error");
        return internal_server_error();
    }
    let user_id = match insert_user(
        &transaction,
        &tenant_id,
        &request.email,
        &password_hash,
        OWNER_ROLE,
        &now,
    ) {
        Ok(user_id) => user_id,
        Err(RegisterError::Conflict) => return conflict(),
        Err(RegisterError::Store(error)) => {
            tracing::error!(error = %error, "authentication database error");
            return internal_server_error();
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
            "email": request.email,
            "role": OWNER_ROLE,
        })),
    )
        .into_response()
}

/// `POST /v1/auth/login` - check credentials and open a session.
///
/// Every failure (unknown tenant, unknown user, wrong password, disabled
/// user) answers the same 401 body, so the response never says which part was
/// wrong; each failure counts toward the per-`(ip, email)` rate limit.
pub async fn login(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<LoginRequest>,
) -> Response {
    let Some(store) = state.authn.as_ref() else {
        return authn_unavailable();
    };
    let ip = client_ip(&headers);
    let now_secs = unix_now();
    let now = format_rfc3339_utc(now_secs);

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

    if let Err(error) = clear_rate_limit(store.connection(), &ip, &request.email) {
        // The login itself is fine: a stale window only throttles the next attempts.
        tracing::warn!(error = %error, "could not clear the login attempts");
    }
    let token = sessions::generate_token();
    let expires_at = format_rfc3339_utc(now_secs.saturating_add(SESSION_TTL_SECS));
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
pub async fn logout(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let Some(store) = state.authn.as_ref() else {
        return authn_unavailable();
    };
    let store = store.lock().await;
    let now = now_rfc3339();
    let identity = match load_identity(&store, &headers, &now) {
        Ok(identity) => identity,
        Err(response) => return response,
    };
    match store.revoke_session(&identity.session_id, &now) {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(error) => {
            tracing::error!(error = %error, "authentication database error");
            internal_server_error()
        }
    }
}

/// `GET /v1/auth/me` - the identity of the session the caller presents.
pub async fn me(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let Some(store) = state.authn.as_ref() else {
        return authn_unavailable();
    };
    let store = store.lock().await;
    let now = now_rfc3339();
    match load_identity(&store, &headers, &now) {
        Ok(identity) => (
            StatusCode::OK,
            Json(json!({
                "userId": identity.user_id,
                "tenantId": identity.tenant_id,
                "tenantName": identity.tenant_name,
                "email": identity.email,
                "role": identity.role,
            })),
        )
            .into_response(),
        Err(response) => response,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn the_first_forwarded_address_wins() {
        let mut headers = HeaderMap::new();
        assert_eq!(client_ip(&headers), "unknown");

        headers.insert(
            "x-forwarded-for",
            HeaderValue::from_static("203.0.113.9, 10.0.0.1"),
        );
        assert_eq!(client_ip(&headers), "203.0.113.9");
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

        // Another address, or the end of the window, starts over.
        assert_eq!(
            check_rate_limit(conn, "10.0.0.1", "a@example.com", start).expect("check"),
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
}
