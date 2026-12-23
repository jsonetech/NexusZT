//! `POST /v1/records` and `POST /v1/records/corrections` - typed domain
//! records sealed into the caller tenant's receipt log.
//!
//! These are the typed siblings of `POST /v1/acp/receipt` (the free-form
//! path): the body names a payload schema of the tenant's ACTIVE industry
//! profile and carries its fields, and the server validates them against that
//! schema before sealing. The receipt format is unchanged (v1.2): the schema id
//! and the fields live inside the payload, which is committed by HMAC in the
//! receipt and retained encrypted in the tenant's payload sidecar - never in
//! the JSONL log in clear.
//!
//! # Request and response shapes
//!
//! `POST /v1/records`:
//!
//! ```json
//! {
//!   "schemaId": "example.capture.v1",
//!   "fields": { "reading": 3500, "sensor_id": "probe-1", "stage": "storage" },
//!   "idempotencyKey": "optional printable ASCII"
//! }
//! ```
//!
//! `POST /v1/records/corrections` - the same, plus the corrected receipt:
//!
//! ```json
//! {
//!   "schemaId": "example.capture.v1",
//!   "fields": { "reading": 3200, "sensor_id": "probe-1", "stage": "storage" },
//!   "correctsReceiptId": "<64-hex receipt id of an earlier record>",
//!   "reason": "the probe was recalibrated",
//!   "idempotencyKey": "optional printable ASCII"
//! }
//! ```
//!
//! Both answer 200 with the seal data of `/v1/acp/receipt` (`receiptId`,
//! `leafIndex`, `treeSize`, `signature`, `prevHash`, `kid`, `kind`,
//! `commitment`, `proves`) plus:
//!
//! - `schemaId`: the schema the fields were validated against.
//! - `payload`: the normalized payload that was committed - exactly
//!   `{ "schemaId", "fields" }`, and for a correction also
//!   `{ "correction": { "correctsReceiptId", "correctsSeq", "reason" } }`.
//!
//! # A correction never rewrites the original
//!
//! The original receipt is immutable: a correction appends a NEW receipt to
//! the same `attestations` chain, of the same kind as an ordinary record, whose
//! v1.2 `decisionRef` cites the corrected receipt (`seq` and the original's
//! `requestHash`) - the same reference field an observation uses to point at
//! its authorizing decision. The corrected receipt id, its sequence and the
//! reason are also inside the correction's payload (encrypted, committed), so
//! an erasure of the sidecar erases the reason but leaves the visible citation
//! in the log.
//!
//! The corrected receipt is looked up in the CALLER's own log only: a
//! receipt id of another tenant is indistinguishable from one that does not
//! exist (404 `unknown_receipt`), so the route never confirms that another
//! tenant holds it.
//!
//! # Validation
//!
//! Field values are checked against the schema's declared types: integers
//! (floats are refused, field by field - never rounded), strings with their
//! `max_len` (counted in characters), booleans, and enum membership. Required
//! fields must be present; a key the schema does not declare is refused. Every
//! problem found is reported at once:
//!
//! ```json
//! {
//!   "error": "record_invalid",
//!   "schemaId": "example.capture.v1",
//!   "fields": [
//!     { "field": "reading", "code": "float_forbidden", "detail": "whole numbers only: send 3500, not 35.5" }
//!   ]
//! }
//! ```
//!
//! Error codes: `missing_required`, `wrong_type`, `float_forbidden`,
//! `not_in_enum`, `too_long`, `unknown_field`, `invalid_receipt_id`.
//!
//! Envelope errors: `invalid_request` (malformed body, duplicate key),
//! `unknown_schema` (the active profile declares no such schema id),
//! `no_active_profile` (the tenant has none), `idempotency_conflict` (a reused
//! key with a different request), `unknown_receipt` (a correction target that
//! is not in this tenant's log) and `audit_record_failed` (the seal could not
//! be written: fail closed, never a 200 without a seal).

use axum::body::Bytes;
use axum::extract::{Extension, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use nexus_acp::{hub, DecisionRef, ReceiptStore};
use serde::Deserialize;
use serde_json::{json, Map, Value};

use crate::authn::context::{authn_unavailable, internal_server_error, AuthContext};
use crate::profile::loader::ProfileCatalog;
use crate::profile::schema::{FieldType, PayloadSchema, SchemaField};
use crate::routes::receipts::{
    append_attestation_scoped, append_error_response, parse_strict_body, AppendError,
};
use crate::state::AppState;
use crate::tenant_scope::TenantScope;

/// Longest accepted correction reason, in characters.
pub const MAX_REASON_CHARS: usize = 500;

/// Request body of `POST /v1/records`.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RecordRequest {
    /// Id of a payload schema declared by the tenant's active profile.
    pub schema_id: String,
    /// The payload fields, validated against that schema.
    pub fields: Value,
    /// Optional idempotency key: a retry with the same key and payload returns
    /// the first response instead of sealing a second receipt.
    #[serde(default)]
    pub idempotency_key: Option<String>,
}

/// Request body of `POST /v1/records/corrections`.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CorrectionRequest {
    /// Id of a payload schema declared by the tenant's active profile.
    pub schema_id: String,
    /// The corrected values, validated against that schema.
    pub fields: Value,
    /// Receipt id (`payload_sha256`) of the record this one corrects.
    pub corrects_receipt_id: String,
    /// Why the correction is made (1..=[`MAX_REASON_CHARS`] characters).
    pub reason: String,
    /// Optional idempotency key, as for a record.
    #[serde(default)]
    pub idempotency_key: Option<String>,
}

/// One field-level validation problem, as the `fields` entry of the answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldError {
    /// Field name, or `""` when the problem is the whole `fields` object.
    pub field: String,
    /// Stable machine code (see the module docs).
    pub code: &'static str,
    /// Human-readable explanation, in English like every wire detail.
    pub detail: String,
}

impl FieldError {
    fn new(field: &str, code: &'static str, detail: impl Into<String>) -> Self {
        Self {
            field: field.to_owned(),
            code,
            detail: detail.into(),
        }
    }

    /// The JSON entry the route reports for this problem.
    fn to_json(&self) -> Value {
        json!({ "field": self.field, "code": self.code, "detail": self.detail })
    }
}

/// Validates `fields` against `schema`, returning the normalized object
/// (declared fields only, in schema order; absent optional fields stay absent)
/// or every problem found.
pub fn validate_fields(schema: &PayloadSchema, fields: &Value) -> Result<Value, Vec<FieldError>> {
    let Some(object) = fields.as_object() else {
        return Err(vec![FieldError::new(
            "",
            "wrong_type",
            "fields must be one JSON object",
        )]);
    };
    let mut errors = Vec::new();
    for key in object.keys() {
        if !schema.fields.iter().any(|field| field.name == *key) {
            errors.push(FieldError::new(
                key,
                "unknown_field",
                format!("{key:?} is not a field of schema {:?}", schema.id),
            ));
        }
    }
    let mut normalized = Map::new();
    for field in &schema.fields {
        match object.get(&field.name) {
            None => {
                if field.required {
                    errors.push(FieldError::new(
                        &field.name,
                        "missing_required",
                        "this field is required",
                    ));
                }
            }
            Some(value) => match validate_field(field, value) {
                Ok(value) => {
                    normalized.insert(field.name.clone(), value);
                }
                Err(error) => errors.push(error),
            },
        }
    }
    if errors.is_empty() {
        Ok(Value::Object(normalized))
    } else {
        Err(errors)
    }
}

/// Checks one declared field's value against its type.
fn validate_field(field: &SchemaField, value: &Value) -> Result<Value, FieldError> {
    match field.field_type {
        FieldType::Int => match value {
            Value::Number(number) if number.is_i64() || number.is_u64() => Ok(value.clone()),
            // A JSON number that is not an integer parsed as a float: refused,
            // never rounded ("sin floats en el envío", DESIGN.md §11.2).
            Value::Number(_) => Err(FieldError::new(
                &field.name,
                "float_forbidden",
                "whole numbers only: send 3500, not 35.5",
            )),
            _ => Err(FieldError::new(
                &field.name,
                "wrong_type",
                "expected an integer",
            )),
        },
        FieldType::String => {
            let Some(text) = value.as_str() else {
                return Err(FieldError::new(
                    &field.name,
                    "wrong_type",
                    "expected a string",
                ));
            };
            if let Some(max) = field.max_len {
                let length = text.chars().count();
                if u64::try_from(length).unwrap_or(u64::MAX) > max {
                    return Err(FieldError::new(
                        &field.name,
                        "too_long",
                        format!("at most {max} characters, got {length}"),
                    ));
                }
            }
            Ok(value.clone())
        }
        FieldType::Bool => {
            if value.is_boolean() {
                Ok(value.clone())
            } else {
                Err(FieldError::new(
                    &field.name,
                    "wrong_type",
                    "expected true or false",
                ))
            }
        }
        FieldType::Enum => {
            let Some(text) = value.as_str() else {
                return Err(FieldError::new(
                    &field.name,
                    "wrong_type",
                    "expected a string",
                ));
            };
            let allowed = field.values.as_deref().unwrap_or(&[]);
            if allowed.iter().any(|candidate| candidate == text) {
                Ok(value.clone())
            } else {
                Err(FieldError::new(
                    &field.name,
                    "not_in_enum",
                    format!("must be one of: {}", allowed.join(", ")),
                ))
            }
        }
    }
}

/// `{ "error": code, "detail": detail }` as an answer.
fn envelope_error(status: StatusCode, code: &str, detail: impl Into<String>) -> Response {
    (
        status,
        Json(json!({ "error": code, "detail": detail.into() })),
    )
        .into_response()
}

/// The 400 answer carrying every field-level problem.
fn invalid_fields(schema_id: &str, errors: Vec<FieldError>) -> Response {
    let fields: Vec<Value> = errors.iter().map(FieldError::to_json).collect();
    (
        StatusCode::BAD_REQUEST,
        Json(json!({ "error": "record_invalid", "schemaId": schema_id, "fields": fields })),
    )
        .into_response()
}

/// Resolves `schema_id` among the payload schemas of the caller tenant's
/// ACTIVE profile, or the typed answer saying why not.
async fn active_schema(
    state: &AppState,
    tenant_id: &str,
    schema_id: &str,
) -> Result<PayloadSchema, Response> {
    let Some(store) = state.authn.as_ref() else {
        return Err(authn_unavailable());
    };
    let profile_id = {
        let store = store.lock().await;
        match store.get_profile(tenant_id) {
            Ok(profile_id) => profile_id,
            Err(error) => {
                tracing::error!(error = %error, "authentication database error");
                return Err(internal_server_error());
            }
        }
    };
    let Some(profile_id) = profile_id else {
        return Err(envelope_error(
            StatusCode::BAD_REQUEST,
            "no_active_profile",
            "this tenant has no active industry profile; an Owner activates one first",
        ));
    };
    let catalog = ProfileCatalog::load().map_err(|error| {
        tracing::error!(error = %error, "the embedded industry profiles are invalid");
        internal_server_error()
    })?;
    let Some(profile) = catalog.get(&profile_id) else {
        tracing::error!(profile_id = %profile_id, "the tenant's profile is not in the catalog");
        return Err(envelope_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "profile_unavailable",
            "the tenant's active profile is not in this build",
        ));
    };
    match profile
        .payload_schemas
        .iter()
        .find(|schema| schema.id == schema_id)
    {
        Some(schema) => Ok(schema.clone()),
        None => {
            let declared: Vec<&str> = profile
                .payload_schemas
                .iter()
                .map(|schema| schema.id.as_str())
                .collect();
            Err((
                StatusCode::BAD_REQUEST,
                Json(json!({
                    "error": "unknown_schema",
                    "schemaId": schema_id,
                    "detail": format!("the active profile {profile_id:?} declares no schema {schema_id:?}"),
                    "available": declared,
                })),
            )
                .into_response())
        }
    }
}

/// A receipt of the caller's own log that a correction cites.
struct CitedReceipt {
    /// Sequence number of the cited receipt in the attestation chain.
    seq: u64,
    /// Canonical request hash of the cited receipt (the v1.2 `requestHash`).
    request_hash: String,
}

/// Finds the receipt `receipt_id` in `scope`'s own log, verifying it before it
/// is trusted as a citation target.
fn find_cited_receipt(
    scope: &TenantScope,
    receipt_id: &str,
) -> Result<Option<CitedReceipt>, AppendError> {
    let receipts = ReceiptStore::new(scope.log_path())
        .read_recent(usize::MAX)
        .map_err(|error| AppendError::Chain(error.to_string()))?;
    for signed in receipts {
        if signed.payload_sha256 != receipt_id {
            continue;
        }
        nexus_acp::verify_receipt_strict(&signed, None).map_err(|error| {
            AppendError::Chain(format!(
                "the cited receipt {receipt_id} does not verify: {error}"
            ))
        })?;
        let seq = signed.receipt["seq"].as_u64().ok_or_else(|| {
            AppendError::Chain(format!("the cited receipt {receipt_id} has no sequence"))
        })?;
        let request_hash = signed.receipt["requestHash"]
            .as_str()
            .unwrap_or(&signed.payload_sha256)
            .to_owned();
        return Ok(Some(CitedReceipt { seq, request_hash }));
    }
    Ok(None)
}

/// Whether `value` is a receipt id: 64 lowercase hex characters.
fn is_receipt_id(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

/// The normalized payload of a record.
fn record_payload(schema_id: &str, fields: Value) -> Value {
    json!({ "schemaId": schema_id, "fields": fields })
}

/// The normalized payload of a correction.
fn correction_payload(
    schema_id: &str,
    fields: Value,
    corrects_receipt_id: &str,
    corrects_seq: u64,
    reason: &str,
) -> Value {
    json!({
        "schemaId": schema_id,
        "fields": fields,
        "correction": {
            "correctsReceiptId": corrects_receipt_id,
            "correctsSeq": corrects_seq,
            "reason": reason,
        },
    })
}

/// Validates, seals and enriches the answer of one typed record.
///
/// `correction` is `(receipt id, reason)` for the correction route: the cited
/// receipt is resolved here, in the caller's own log, and becomes both the
/// payload's correction block and the receipt's `decisionRef`.
async fn seal_typed(
    state: &AppState,
    context: &AuthContext,
    schema_id: &str,
    fields: Value,
    correction: Option<(&str, &str)>,
    idempotency_key: Option<&str>,
) -> Response {
    if let Some((corrects_receipt_id, _)) = correction {
        if !is_receipt_id(corrects_receipt_id) {
            return invalid_fields(
                schema_id,
                vec![FieldError::new(
                    "correctsReceiptId",
                    "invalid_receipt_id",
                    "a receipt id is 64 lowercase hex characters",
                )],
            );
        }
    }
    let schema = match active_schema(state, &context.tenant_id, schema_id).await {
        Ok(schema) => schema,
        Err(response) => return response,
    };
    let normalized = match validate_fields(&schema, &fields) {
        Ok(normalized) => normalized,
        Err(errors) => return invalid_fields(schema_id, errors),
    };
    let state_dir = hub::default_state_dir();
    let scope = match TenantScope::for_tenant(&state_dir, &context.tenant_id) {
        Ok(scope) => scope,
        Err(error) => {
            return envelope_error(
                StatusCode::SERVICE_UNAVAILABLE,
                "tenant_scope_unavailable",
                error.to_string(),
            )
        }
    };
    let (payload, decision_ref) = match correction {
        None => (record_payload(schema_id, normalized), None),
        Some((corrects_receipt_id, reason)) => {
            let cited = match find_cited_receipt(&scope, corrects_receipt_id) {
                Ok(Some(cited)) => cited,
                Ok(None) => {
                    return envelope_error(
                        StatusCode::NOT_FOUND,
                        "unknown_receipt",
                        "no receipt with that id in this tenant's log",
                    )
                }
                Err(error) => return append_error_response(error).into_response(),
            };
            (
                correction_payload(
                    schema_id,
                    normalized,
                    corrects_receipt_id,
                    cited.seq,
                    reason,
                ),
                Some(DecisionRef {
                    seq: cited.seq,
                    request_hash: cited.request_hash,
                }),
            )
        }
    };
    match append_attestation_scoped(
        &scope,
        schema.kind_code,
        &payload,
        idempotency_key,
        decision_ref.as_ref(),
    ) {
        Ok(mut response) => {
            response["schemaId"] = json!(schema_id);
            response["payload"] = payload;
            (StatusCode::OK, Json(response)).into_response()
        }
        Err(error) => append_error_response(error).into_response(),
    }
}

/// `POST /v1/records` - seal one typed domain record.
///
/// The body is read as raw bytes, so a duplicate object key is refused before
/// signing (the same R0.6 rule as `/v1/acp/receipt`).
pub async fn post_record(
    State(state): State<AppState>,
    Extension(context): Extension<AuthContext>,
    body: Bytes,
) -> Response {
    let request: RecordRequest = match parse_strict_body(&body) {
        Ok(request) => request,
        Err(detail) => return envelope_error(StatusCode::BAD_REQUEST, "invalid_request", detail),
    };
    seal_typed(
        &state,
        &context,
        &request.schema_id,
        request.fields,
        None,
        request.idempotency_key.as_deref(),
    )
    .await
}

/// `POST /v1/records/corrections` - seal a correction of an earlier record.
///
/// The original receipt is never rewritten: this appends a new receipt whose
/// `decisionRef` cites it (see the module docs).
pub async fn post_correction(
    State(state): State<AppState>,
    Extension(context): Extension<AuthContext>,
    body: Bytes,
) -> Response {
    let request: CorrectionRequest = match parse_strict_body(&body) {
        Ok(request) => request,
        Err(detail) => return envelope_error(StatusCode::BAD_REQUEST, "invalid_request", detail),
    };
    let reason = request.reason.trim();
    let mut problems = Vec::new();
    if reason.is_empty() {
        problems.push(FieldError::new(
            "reason",
            "missing_required",
            "say why the record is corrected",
        ));
    } else if reason.chars().count() > MAX_REASON_CHARS {
        problems.push(FieldError::new(
            "reason",
            "too_long",
            format!("at most {MAX_REASON_CHARS} characters"),
        ));
    }
    if !problems.is_empty() {
        return invalid_fields(&request.schema_id, problems);
    }
    seal_typed(
        &state,
        &context,
        &request.schema_id,
        request.fields,
        Some((&request.corrects_receipt_id, reason)),
        request.idempotency_key.as_deref(),
    )
    .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profile::schema::SchemaField;

    fn field(name: &str, field_type: FieldType, required: bool) -> SchemaField {
        SchemaField {
            name: name.to_owned(),
            field_type,
            required,
            unit: None,
            max_len: None,
            values: None,
        }
    }

    fn schema() -> PayloadSchema {
        PayloadSchema {
            id: "test.capture.v1".to_owned(),
            kind_code: 7,
            fields: vec![
                field("milli_celsius", FieldType::Int, true),
                SchemaField {
                    max_len: Some(4),
                    ..field("sensor_id", FieldType::String, true)
                },
                field("lot", FieldType::String, false),
                SchemaField {
                    values: Some(vec!["storage".to_owned(), "cooking".to_owned()]),
                    ..field("stage", FieldType::Enum, true)
                },
                field("done", FieldType::Bool, true),
            ],
        }
    }

    fn valid() -> Value {
        json!({
            "milli_celsius": 3500,
            "sensor_id": "S-1",
            "stage": "storage",
            "done": true,
        })
    }

    fn errors_of(fields: Value) -> Vec<FieldError> {
        validate_fields(&schema(), &fields).expect_err("must be refused")
    }

    fn one_error(fields: Value) -> FieldError {
        let errors = errors_of(fields);
        assert_eq!(errors.len(), 1, "{errors:?}");
        errors.into_iter().next().expect("one error")
    }

    #[test]
    fn a_valid_payload_of_every_field_type_is_normalized() {
        let normalized = validate_fields(&schema(), &valid()).expect("valid");
        assert_eq!(
            normalized,
            json!({
                "done": true,
                "milli_celsius": 3500,
                "sensor_id": "S-1",
                "stage": "storage",
            })
        );
        // Optional fields stay absent, never defaulted.
        assert!(normalized.get("lot").is_none());
        // Integers are integers (no rounding through a float).
        assert_eq!(normalized["milli_celsius"], json!(3500));
        // An optional field, when sent, is kept.
        let mut with_lot = valid();
        with_lot["lot"] = json!("L-9");
        assert_eq!(
            validate_fields(&schema(), &with_lot).expect("valid")["lot"],
            json!("L-9")
        );
    }

    #[test]
    fn a_float_is_refused_with_its_own_code() {
        let mut fields = valid();
        fields["milli_celsius"] = json!(35.5);
        let error = one_error(fields);
        assert_eq!(error.field, "milli_celsius");
        assert_eq!(error.code, "float_forbidden");
        // Even an integral float is a float: 35.0 is not 35.
        let mut fields = valid();
        fields["milli_celsius"] = json!(35.0);
        assert_eq!(one_error(fields).code, "float_forbidden");
    }

    #[test]
    fn a_wrong_type_is_refused() {
        for (name, value) in [
            ("milli_celsius", json!("3500")),
            ("sensor_id", json!(7)),
            ("stage", json!(3)),
            ("done", json!("yes")),
        ] {
            let mut fields = valid();
            fields[name] = value;
            let error = one_error(fields);
            assert_eq!(error.field, name);
            assert_eq!(error.code, "wrong_type", "{name}");
        }
    }

    #[test]
    fn a_missing_required_field_is_refused() {
        let mut fields = valid();
        fields.as_object_mut().expect("object").remove("stage");
        let error = one_error(fields);
        assert_eq!(error.field, "stage");
        assert_eq!(error.code, "missing_required");
    }

    #[test]
    fn an_enum_value_outside_the_list_is_refused() {
        let mut fields = valid();
        fields["stage"] = json!("freezing");
        let error = one_error(fields);
        assert_eq!(error.field, "stage");
        assert_eq!(error.code, "not_in_enum");
        assert!(error.detail.contains("storage"), "{}", error.detail);
    }

    #[test]
    fn an_oversized_string_is_refused() {
        let mut fields = valid();
        fields["sensor_id"] = json!("S-12345");
        let error = one_error(fields);
        assert_eq!(error.field, "sensor_id");
        assert_eq!(error.code, "too_long");
        // max_len counts characters, not bytes: four two-byte characters fit.
        let mut fields = valid();
        fields["sensor_id"] = json!("ññññ");
        assert!(validate_fields(&schema(), &fields).is_ok());
    }

    #[test]
    fn an_undeclared_field_is_refused() {
        let mut fields = valid();
        fields["extra"] = json!(1);
        let error = one_error(fields);
        assert_eq!(error.field, "extra");
        assert_eq!(error.code, "unknown_field");
    }

    #[test]
    fn every_problem_is_reported_at_once() {
        let errors = errors_of(json!({ "milli_celsius": 1.5, "extra": 1, "stage": "x" }));
        let codes: Vec<(&str, &str)> = errors
            .iter()
            .map(|error| (error.field.as_str(), error.code))
            .collect();
        assert!(
            codes.contains(&("milli_celsius", "float_forbidden")),
            "{codes:?}"
        );
        assert!(codes.contains(&("extra", "unknown_field")), "{codes:?}");
        assert!(codes.contains(&("stage", "not_in_enum")), "{codes:?}");
        assert!(
            codes.contains(&("sensor_id", "missing_required")),
            "{codes:?}"
        );
        assert!(codes.contains(&("done", "missing_required")), "{codes:?}");
    }

    #[test]
    fn fields_must_be_one_object() {
        let errors = errors_of(json!([1, 2]));
        assert_eq!(errors.len(), 1);
        assert_eq!(errors[0].field, "");
        assert_eq!(errors[0].code, "wrong_type");
    }

    #[test]
    fn a_receipt_id_is_64_lowercase_hex() {
        assert!(is_receipt_id(&"a1".repeat(32)));
        assert!(!is_receipt_id(""));
        assert!(!is_receipt_id(&"a1".repeat(31)));
        assert!(
            !is_receipt_id(&"A1".repeat(32)),
            "uppercase is not the wire form"
        );
        assert!(!is_receipt_id(&"zz".repeat(32)));
    }
}
