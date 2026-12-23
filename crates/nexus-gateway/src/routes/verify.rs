//! `POST /v1/verify` - verify an anchor evidence bundle without an account.
//!
//! The route is public: it reads no tenant, no key and no receipt log. Every
//! fact it decides comes from the posted bundle, which is what lets an
//! anonymous holder of a bundle check it against this gateway. The two
//! properties a public route needs are enforced here:
//!
//! - **bounded input**: its own 1 MiB body limit (a bundle is kilobytes) and
//!   the client-address rate limit, the login policy (5 attempts per 15 min);
//! - **no tenant data in the answer**: the verdict names only checks and
//!   reasons, never a path, a tenant or a stored record.

use axum::{
    body::Bytes,
    extract::State,
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    Json,
};

use crate::authn::sessions;
use crate::bundle_verify::{verify_bundle, BundleRequest};
use crate::routes::authn::{bad_request, client_ip, too_many_requests, PeerAddr};
use crate::state::AppState;

/// Maximum accepted body of the verifier: a bundle is one receipt, a proof,
/// an optional timestamp token and its roots - kilobytes, never megabytes.
pub const VERIFY_MAX_BODY_BYTES: usize = 1024 * 1024;

/// `POST /v1/verify` - check one bundle and answer the structured verdict.
///
/// The request is the [`BundleRequest`] JSON; a `200` carries the
/// [`crate::bundle_verify::BundleVerdict`] whatever the checks decided (an
/// invalid bundle is a verdict, not an error). A `400` is a body that is not a
/// bundle at all, a `413` an oversized body and a `429` the rate limit.
pub async fn post_verify(
    State(state): State<AppState>,
    peer: PeerAddr,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let ip = client_ip(
        &headers,
        peer.socket().map(|address| address.ip()),
        &state.config.gateway.trusted_proxies,
    );
    if let Err(retry_after) = state.verify_limiter.allow(&ip, sessions::unix_now()) {
        return too_many_requests(retry_after);
    }
    let request: BundleRequest = match serde_json::from_slice(&body) {
        Ok(request) => request,
        Err(error) => {
            return bad_request(&format!("the body is not an evidence bundle: {error}"));
        }
    };
    (StatusCode::OK, Json(verify_bundle(&request))).into_response()
}
