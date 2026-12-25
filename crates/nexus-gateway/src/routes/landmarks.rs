//! `GET /v1/landmarks/*` - distribution of the newest MTC landmark.
//!
//! Relying parties ask for a landmark (a signed tree head they already
//! trust), announce the one they hold, and get either "up to date", an
//! extension, or the newest one. Clients that cannot use landmarks fetch a
//! standalone tree head, which is served only with two signatures.

use axum::extract::{Path, Query};
use axum::http::StatusCode;
use axum::Json;
use nexus_acp::mtc_leaf::Landmark;
use serde::Deserialize;
use serde_json::{json, Value};

use crate::landmark::{accepts_standalone, service, ClientClass, Distribution};

/// What a client announces when asking for the latest landmark.
#[derive(Debug, Deserialize)]
pub struct Announcement {
    /// The tree size the client already holds.
    pub announced: Option<u64>,
    /// The client class: `interactive`, `batch` (default) or `iot`.
    pub class: Option<String>,
}

/// `GET /v1/landmarks/status` - reports the last landmark publication and
/// per-target transparency repository outcomes.
pub async fn status() -> Json<Value> {
    Json(json!(service().status()))
}

fn hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

fn landmark_json(landmark: &Landmark) -> Value {
    let signatures: Vec<Value> = landmark
        .signatures
        .iter()
        .map(|slot| {
            json!({
                "alg": slot.alg,
                "key_id": hex(&slot.key_id),
                "signed_at": slot.signed_at,
                "bytes": hex(&slot.bytes),
            })
        })
        .collect();
    json!({
        "tree_size": landmark.tree_size,
        "root": hex(&landmark.root),
        "fetched_at": landmark.fetched_at,
        "signatures": signatures,
    })
}

fn now_seconds() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or_default()
}

/// `GET /v1/landmarks/latest` - the newest landmark, honoring an announcement.
pub async fn latest(Query(query): Query<Announcement>) -> (StatusCode, Json<Value>) {
    let class = ClientClass::parse(query.class.as_deref());
    match service().for_client(query.announced, now_seconds(), class) {
        Some(Distribution::UpToDate) => (
            StatusCode::OK,
            Json(json!({
                "status": "up_to_date",
                "freshness_max_age": class.freshness_max_age(),
            })),
        ),
        Some(Distribution::Update {
            landmark,
            consistency_proof,
        }) => (
            StatusCode::OK,
            Json(json!({
                "status": "update",
                "landmark": landmark_json(&landmark),
                "consistency_proof": consistency_proof,
            })),
        ),
        Some(Distribution::Latest(landmark)) => (
            StatusCode::OK,
            Json(json!({ "status": "latest", "landmark": landmark_json(&landmark) })),
        ),
        None => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "error": "no landmark has been published yet" })),
        ),
    }
}

/// `GET /v1/landmarks/{tree_size}` - one landmark by the size it commits to.
pub async fn by_tree_size(Path(tree_size): Path<u64>) -> (StatusCode, Json<Value>) {
    match service().by_tree_size(tree_size) {
        Some(landmark) => (StatusCode::OK, Json(landmark_json(&landmark))),
        None => (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": format!("no landmark at tree size {tree_size}") })),
        ),
    }
}

/// `GET /v1/landmarks/standalone` - a tree head for clients that cannot use landmarks.
pub async fn standalone() -> (StatusCode, Json<Value>) {
    match service().latest() {
        Some(landmark) if accepts_standalone(&landmark.signatures) => {
            (StatusCode::OK, Json(landmark_json(&landmark)))
        }
        Some(_) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "error": "the published landmark carries fewer than two signatures" })),
        ),
        None => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "error": "no landmark has been published yet" })),
        ),
    }
}
