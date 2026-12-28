//! `nexus-bundle`: export an anchor evidence bundle from a real receipt log.
//!
//! The Rust half of the bundle scripts: `scripts/anchor/make-bundle.sh` calls
//! it to build a bundle from the REAL receipts of a tenant log, and
//! `scripts/anchor/verify-bundle.sh` checks the result without the repository.
//!
//! ```text
//! nexus-bundle export --out DIR [--log PATH | --tenant ID]
//!                     [--index N | --receipt-id HEX]
//!                     [--tsa-url URL --tsa-roots PEM]
//!                     [--witness PATH] [--state-dir PATH]
//! ```
//!
//! With `--tsa-url` the checkpoint is published through the `AnchorAggregator`
//! over the TSA before the bundle is written; a failed publication is counted
//! in `anchor_pending_total` (once), the bundle is written unanchored, and the
//! command exits nonzero. The TSA call runs a private Tokio runtime inside the
//! synchronous anchor closure, so this command must not be called from inside
//! an async runtime.
//!
//! ```text
//! nexus-bundle modernize --log PATH --out DIR
//!                        [--witness SPEC]... [--state-dir PATH]
//! ```
//!
//! `modernize` re-publishes a pre-D2 legacy checkpoint note (origin
//! `nexus-zt.tlog/v1/...`) as a signed D2 checkpoint note through a
//! distinct-operator witness quorum and records the old-to-new origin
//! provenance in the ops store (`<state dir>/gateway-ops.sqlite3`, Fase 5,
//! task F5-3). The legacy note file is read verbatim: LF line endings are
//! required and CRLF input fails closed, because the legacy bytes are tamper
//! evidence (their SHA-256 is recorded as provenance).

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;
use std::time::Duration;

use der::asn1::{Int, ObjectIdentifier, OctetString};
use der::{Decode, Encode};
use spki::AlgorithmIdentifierOwned;
use x509_cert::Certificate;

use nexus_acp::anchor::TsaResponse;
use nexus_gateway::anchor::aggregator::{AnchorAggregator, FileWitness, StdClock};
use nexus_gateway::anchor::checkpoint_note::{
    LocalWitnessCosigner, WitnessCosigner, DEFAULT_QUORUM,
};
use nexus_gateway::anchor::modernizer::{ModernizerError, ModernizerService};
use nexus_gateway::anchor::TsaAnchor;
use nexus_gateway::bundle::{export_bundle_with_tsa, ReceiptSelection};
use nexus_gateway::ops_store;
use nexus_gateway::tenant_scope::TenantScope;
use nexus_gateway::tsa::{
    transport,
    tst::{self, MessageImprint, TimeStampReq},
    verify::{self, RevocationStatus, VerifyOptions},
};
use nexus_verify::legacy_modernize::ModernizeError;

/// Per-request timeout of the TSA call, in seconds.
const TSA_TIMEOUT: Duration = Duration::from_secs(10);

/// OID of SHA-256 (`2.16.840.1.101.3.4.2.1`), the imprint the anchor uses.
const OID_SHA256: ObjectIdentifier = ObjectIdentifier::new_unwrap("2.16.840.1.101.3.4.2.1");

/// A TSA provider: one verified token per checkpoint root.
type TsaProvider = Box<dyn Fn(&[u8; 32]) -> Result<TsaResponse, &'static str> + Send + Sync>;

fn main() -> ExitCode {
    match run(std::env::args().skip(1)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(detail) => {
            eprintln!("nexus-bundle: {detail}");
            ExitCode::FAILURE
        }
    }
}

fn run(mut args: impl Iterator<Item = String>) -> Result<(), String> {
    match args.next().as_deref() {
        Some("export") => export(parse_export_args(args)?),
        Some("modernize") => modernize(parse_modernize_args(args)?),
        Some("--help" | "-h" | "help") | None => {
            print_usage();
            Ok(())
        }
        Some(other) => Err(format!(
            "unknown command {other:?}; try `nexus-bundle --help`"
        )),
    }
}

fn print_usage() {
    println!(
        "usage: nexus-bundle export --out DIR [options]\n\
         \x20     nexus-bundle modernize --log PATH --out DIR [options]\n\
         \n\
         export    exports an anchor evidence bundle from a real receipt log.\n\
         modernize re-publishes a pre-D2 legacy checkpoint note (origin\n\
         \x20         nexus-zt.tlog/v1/...) as a signed D2 checkpoint note through a\n\
         \x20         distinct-operator witness quorum (Fase 5, task F5-3).\n\
         \n\
         export options:\n\
         \x20 --out DIR            output directory (required, created)\n\
         \x20 --log PATH           receipt log (default: the ACP receipt log of the state dir)\n\
         \x20 --tenant ID          read the log of tenant ID instead of the installation log\n\
         \x20 --index N            leaf to prove (default: the newest receipt)\n\
         \x20 --receipt-id HEX     leaf to prove, by receipt id (excludes --index)\n\
         \x20 --tsa-url URL        anchor the checkpoint with this TSA\n\
         \x20 --tsa-roots PEM      trusted TSA roots (required with --tsa-url)\n\
         \x20 --witness PATH       aggregator witness file (default: <state dir>/anchor-witness.jsonl)\n\
         \x20 --state-dir PATH     ACP state directory (default: from the environment)\n\
         \n\
         modernize options (see `nexus-bundle modernize --help` for details):\n\
         \x20 --log PATH           legacy checkpoint note text file (LF endings required)\n\
         \x20 --out DIR            output directory (required, created); writes checkpoint.note\n\
         \x20 --witness SPEC       witness cosigner, repeatable (at least two, distinct operators)\n\
         \x20 --state-dir PATH     ACP state directory (default: from the environment)"
    );
}

/// The `modernize` subcommand help (Fase 5, task F5-3).
fn print_modernize_usage() {
    println!(
        "usage: nexus-bundle modernize --log PATH --out DIR [options]\n\
         \n\
         Re-publishes a pre-D2 legacy checkpoint note (origin nexus-zt.tlog/v1/...)\n\
         as a signed D2 checkpoint note through a distinct-operator witness quorum,\n\
         then records the old-to-new origin provenance in the ops store.\n\
         \n\
         options:\n\
         \x20 --log PATH           legacy checkpoint note text file. LF line endings are\n\
         \x20                      required: the file is read verbatim (no line-ending\n\
         \x20                      normalization), so CRLF input fails closed - the legacy\n\
         \x20                      bytes are tamper evidence (their SHA-256 is recorded).\n\
         \x20 --out DIR            output directory (required, created). Writes\n\
         \x20                      checkpoint.note (the D2 note text, LF) and\n\
         \x20                      modernization-provenance.json next to it.\n\
         \x20 --witness SPEC       witness cosigner, repeatable; at least two specs with\n\
         \x20                      distinct operator ids are required (D2 quorum). SPEC is:\n\
         \x20                      witness_id@operator_id@endpoint@seed\n\
         \x20                      where seed is 64 hex characters (the 32-byte Ed25519\n\
         \x20                      seed) or file:PATH to a file holding the hex seed.\n\
         \x20                      Prefer the file: secret-mount form, mirroring the\n\
         \x20                      <NAME>_FILE convention the gateway bootstrap uses.\n\
         \x20 --state-dir PATH     ACP state directory (default: from the environment).\n\
         \x20                      The migration provenance and split-view state are\n\
         \x20                      persisted in <state dir>/gateway-ops.sqlite3.\n\
         \n\
         Re-running for an already-migrated legacy origin prints the existing\n\
         provenance mapping and writes nothing."
    );
}

/// Parsed `export` options.
#[derive(Debug, Default)]
struct ExportArgs {
    out: Option<PathBuf>,
    log: Option<PathBuf>,
    tenant: Option<String>,
    index: Option<u64>,
    receipt_id: Option<String>,
    tsa_url: Option<String>,
    tsa_roots: Option<PathBuf>,
    witness: Option<PathBuf>,
    state_dir: Option<PathBuf>,
}

fn next_value(args: &mut impl Iterator<Item = String>, flag: &str) -> Result<String, String> {
    args.next().ok_or_else(|| format!("{flag} needs a value"))
}

fn parse_export_args(mut args: impl Iterator<Item = String>) -> Result<ExportArgs, String> {
    let mut parsed = ExportArgs::default();
    while let Some(flag) = args.next() {
        let value = |args: &mut _| next_value(args, &flag);
        match flag.as_str() {
            "--out" => parsed.out = Some(PathBuf::from(value(&mut args)?)),
            "--log" => parsed.log = Some(PathBuf::from(value(&mut args)?)),
            "--tenant" => parsed.tenant = Some(value(&mut args)?),
            "--index" => {
                let raw = value(&mut args)?;
                parsed.index = Some(
                    raw.parse()
                        .map_err(|_| format!("--index must be a number, got {raw:?}"))?,
                );
            }
            "--receipt-id" => parsed.receipt_id = Some(value(&mut args)?),
            "--tsa-url" => parsed.tsa_url = Some(value(&mut args)?),
            "--tsa-roots" => parsed.tsa_roots = Some(PathBuf::from(value(&mut args)?)),
            "--witness" => parsed.witness = Some(PathBuf::from(value(&mut args)?)),
            "--state-dir" => parsed.state_dir = Some(PathBuf::from(value(&mut args)?)),
            other => {
                return Err(format!(
                    "unknown option {other:?}; try `nexus-bundle --help`"
                ))
            }
        }
    }
    Ok(parsed)
}

/// Parsed `modernize` options.
#[derive(Debug, Default)]
struct ModernizeArgs {
    log: Option<PathBuf>,
    out: Option<PathBuf>,
    state_dir: Option<PathBuf>,
    witness: Vec<String>,
    help: bool,
}

fn parse_modernize_args(mut args: impl Iterator<Item = String>) -> Result<ModernizeArgs, String> {
    let mut parsed = ModernizeArgs::default();
    while let Some(flag) = args.next() {
        let value = |args: &mut _| next_value(args, &flag);
        match flag.as_str() {
            "--help" | "-h" => parsed.help = true,
            "--log" => parsed.log = Some(PathBuf::from(value(&mut args)?)),
            "--out" => parsed.out = Some(PathBuf::from(value(&mut args)?)),
            "--witness" => parsed.witness.push(value(&mut args)?),
            "--state-dir" => parsed.state_dir = Some(PathBuf::from(value(&mut args)?)),
            other => {
                return Err(format!(
                    "unknown option {other:?}; try `nexus-bundle modernize --help`"
                ))
            }
        }
    }
    Ok(parsed)
}

/// Builds one local witness cosigner from a `--witness` spec:
/// `witness_id@operator_id@endpoint@seed`, where `seed` is either 64 hex
/// characters or `file:PATH` to a file holding the hex seed (the
/// secret-mount form the gateway bootstrap prefers for `<NAME>_FILE`).
fn build_witness_cosigner(spec: &str) -> Result<Arc<dyn WitnessCosigner>, String> {
    let parts: Vec<&str> = spec.split('@').collect();
    if parts.len() != 4 {
        return Err(format!(
            "--witness spec {spec:?} must be witness_id@operator_id@endpoint@seed"
        ));
    }
    let (witness_id, operator_id, endpoint, seed) = (parts[0], parts[1], parts[2], parts[3]);
    for (field, value) in [
        ("witness_id", witness_id),
        ("operator_id", operator_id),
        ("endpoint", endpoint),
    ] {
        if value.is_empty() {
            return Err(format!(
                "the {field} of --witness spec {spec:?} must not be empty"
            ));
        }
    }
    let seed = parse_witness_seed(seed)?;
    Ok(Arc::new(LocalWitnessCosigner::new(
        witness_id,
        operator_id,
        endpoint,
        &seed,
    )))
}

/// Parses a witness seed: `file:PATH` reads the hex seed from a file
/// (whitespace trimmed, the secret-mount convention), anything else is the
/// hex seed itself. The seed must decode to exactly 32 bytes.
fn parse_witness_seed(seed: &str) -> Result<[u8; 32], String> {
    let hex = match seed.strip_prefix("file:") {
        Some(path) => std::fs::read_to_string(path)
            .map_err(|error| format!("cannot read the witness seed file {path}: {error}"))?
            .trim()
            .to_owned(),
        None => seed.to_owned(),
    };
    let bytes = nexus_acp::decode_hex(&hex)
        .map_err(|error| format!("the witness seed must be hex: {error}"))?;
    let length = bytes.len();
    bytes
        .try_into()
        .map_err(|_| format!("the witness seed must be 32 bytes (64 hex chars), got {length}"))
}

/// A clear operator-facing description of a modernizer failure. The service
/// fails closed before any state change, so this message is the whole
/// operator-visible result of a failed run.
fn describe_modernizer_error(error: ModernizerError) -> String {
    match &error {
        ModernizerError::Modernize(ModernizeError::ParseFailure(detail)) => format!(
            "the legacy note text is malformed (LF line endings are required, CRLF fails \
             closed): {detail}"
        ),
        ModernizerError::Modernize(ModernizeError::NotLegacyNote) => {
            "the note is not a pre-D2 legacy note; expected the origin nexus-zt.tlog/v1/..."
                .to_owned()
        }
        ModernizerError::Modernize(ModernizeError::InvalidBody(detail)) => {
            format!("the legacy checkpoint fields cannot be mapped to a D2 body: {detail}")
        }
        ModernizerError::Publish(error) => {
            format!("the D2 quorum publisher failed: {error}")
        }
        ModernizerError::Provenance(detail) => {
            format!("the migration provenance store failed: {detail}")
        }
    }
}

/// Runs one modernization (Fase 5, task F5-3): maps a legacy checkpoint note
/// to a D2 body, publishes it through the witness quorum and writes the note
/// text to `--out DIR`. Fails closed: nothing is written unless the service
/// returned `Ok`, and an idempotent re-run writes nothing at all.
fn modernize(args: ModernizeArgs) -> Result<(), String> {
    if args.help {
        print_modernize_usage();
        return Ok(());
    }
    let log = args.log.ok_or("--log PATH is required")?;
    let out = args.out.ok_or("--out DIR is required")?;
    if args.witness.len() < 2 {
        return Err(format!(
            "at least two --witness specs are required for the D2 quorum; got {}",
            args.witness.len()
        ));
    }

    // The legacy note is read as verbatim bytes and is NOT line-ending
    // normalized: the strict parser rejects CRLF on purpose, and the
    // provenance records the SHA-256 of exactly these bytes.
    let bytes =
        std::fs::read(&log).map_err(|error| format!("cannot read {}: {error}", log.display()))?;
    let text =
        std::str::from_utf8(&bytes).map_err(|_| format!("{} is not valid UTF-8", log.display()))?;

    let state_dir = args
        .state_dir
        .clone()
        .or_else(|| nexus_acp::hub::try_default_state_dir().ok())
        .unwrap_or_else(|| PathBuf::from("."));
    let ops_store_path = ops_store::ops_store_path(&state_dir);

    let witnesses = args
        .witness
        .iter()
        .map(|spec| build_witness_cosigner(spec))
        .collect::<Result<Vec<_>, String>>()?;
    let mut service = ModernizerService::new(witnesses, DEFAULT_QUORUM, ops_store_path)
        .map_err(describe_modernizer_error)?;

    let result = service
        .modernize_legacy_note(text)
        .map_err(describe_modernizer_error)?;

    // Idempotent re-run: report the recorded mapping and write nothing.
    if result.already_migrated {
        let provenance = &result.provenance;
        println!(
            "already migrated: {} -> {}",
            provenance.old_origin, provenance.new_origin
        );
        println!("  legacy_note_sha256: {}", provenance.legacy_note_sha256);
        println!("  migrated_at_ms: {}", provenance.migrated_at_ms);
        return Ok(());
    }

    // Fail closed: the output exists only after the service returned Ok.
    let note = result
        .note
        .ok_or("the modernizer returned no note for a fresh migration")?;
    std::fs::create_dir_all(&out)
        .map_err(|error| format!("cannot create {}: {error}", out.display()))?;
    let note_path = out.join("checkpoint.note");
    std::fs::write(&note_path, note.to_note_text())
        .map_err(|error| format!("cannot write {}: {error}", note_path.display()))?;
    // A small provenance record next to the note, so an auditor can trace the
    // modernized note back to the legacy note without opening the ops store.
    let provenance_path = out.join("modernization-provenance.json");
    let provenance_json = serde_json::to_string_pretty(&serde_json::json!({
        "oldOrigin": result.provenance.old_origin,
        "newOrigin": result.provenance.new_origin,
        "legacyNoteSha256": result.provenance.legacy_note_sha256,
        "migratedAtMs": result.provenance.migrated_at_ms,
    }))
    .map_err(|error| format!("cannot encode the provenance: {error}"))?;
    std::fs::write(&provenance_path, format!("{provenance_json}\n"))
        .map_err(|error| format!("cannot write {}: {error}", provenance_path.display()))?;

    println!(
        "modernized: {} -> {}",
        result.provenance.old_origin, result.provenance.new_origin
    );
    println!("wrote {}", note_path.display());
    println!(
        "  legacy_note_sha256: {}",
        result.provenance.legacy_note_sha256
    );
    Ok(())
}

/// Runs one export and writes the bundle.
fn export(args: ExportArgs) -> Result<(), String> {
    let out = args.out.ok_or("--out DIR is required")?;
    if args.index.is_some() && args.receipt_id.is_some() {
        return Err("--index and --receipt-id are exclusive".to_owned());
    }
    if args.log.is_some() && args.tenant.is_some() {
        return Err("--log and --tenant are exclusive".to_owned());
    }
    if args.tsa_url.is_some() != args.tsa_roots.is_some() {
        return Err("--tsa-url and --tsa-roots go together".to_owned());
    }

    let state_dir = args
        .state_dir
        .clone()
        .or_else(|| nexus_acp::hub::try_default_state_dir().ok())
        .unwrap_or_else(|| PathBuf::from("."));
    let (log_path, log_id) = match (&args.log, &args.tenant) {
        (Some(log), _) => (log.clone(), "receipt-log".to_owned()),
        (None, Some(tenant)) => {
            let scope = TenantScope::for_tenant(&state_dir, tenant).map_err(|e| e.to_string())?;
            (scope.log_path().to_path_buf(), scope.label().to_owned())
        }
        (None, None) => (
            nexus_acp::hub::receipt_log_path(&state_dir),
            "default".to_owned(),
        ),
    };
    let selection = match (args.index, args.receipt_id) {
        (_, Some(id)) => ReceiptSelection::ReceiptId(id),
        (Some(index), None) => ReceiptSelection::Index(index),
        (None, None) => ReceiptSelection::Last,
    };

    // The TSA path: one aggregator over the TSA anchor and a durable witness.
    let mut roots_der = Vec::new();
    let mut aggregator = match (&args.tsa_url, &args.tsa_roots) {
        (Some(url), Some(roots_path)) => {
            roots_der = read_pem_certificates(roots_path)?;
            let witness = args
                .witness
                .clone()
                .unwrap_or_else(|| state_dir.join("anchor-witness.jsonl"));
            let anchor = build_tsa_anchor(url, roots_der.clone())?;
            Some(AnchorAggregator::new(
                anchor,
                FileWitness::new(witness),
                StdClock::new(),
            ))
        }
        _ => None,
    };

    let export = export_bundle_with_tsa(
        &log_path,
        &log_id,
        &selection,
        aggregator
            .as_mut()
            .map(|aggregator| aggregator as &mut dyn nexus_gateway::bundle::CheckpointPublisher),
        None,
    )
    .map_err(|error| error.to_string())?;
    export.write(&out).map_err(|error| error.to_string())?;

    // The token's trust material travels with the bundle so the shell can
    // verify it on a clean machine.
    if let Some(token) = &export.tsa_token {
        std::fs::write(out.join("roots.pem"), certificates_pem(&roots_der))
            .map_err(|error| error.to_string())?;
        let (_, parsed, _) = tst::parse_timestamp_response_with_token_der(token)
            .map_err(|error| error.to_string())?;
        let signers: Vec<Vec<u8>> = parsed
            .map(|token| {
                token
                    .certificates
                    .iter()
                    .map(|certificate| certificate.to_der().map_err(|error| error.to_string()))
                    .collect::<Result<_, _>>()
            })
            .unwrap_or_else(|| Ok(Vec::new()))?;
        std::fs::write(out.join("signer.pem"), certificates_pem(&signers))
            .map_err(|error| error.to_string())?;
    }

    println!(
        "wrote bundle {}: receipt {} at leaf {} of {} (root {})",
        out.display(),
        export.receipt.payload_sha256,
        export.leaf_index,
        export.tree_size,
        nexus_acp::encode_hex(&export.root)
    );
    match export.anchor_error {
        Some(error) => Err(format!(
            "the checkpoint was not anchored ({error}); the bundle was written unanchored \
             and anchor_pending_total was incremented"
        )),
        None => Ok(()),
    }
}

/// Builds the TSA anchor: one verified token per root, over a private runtime.
fn build_tsa_anchor(url: &str, roots_der: Vec<Vec<u8>>) -> Result<TsaAnchor<TsaProvider>, String> {
    let url = url.to_owned();
    let roots: Vec<Certificate> = roots_der
        .iter()
        .map(|der| Certificate::from_der(der).map_err(|error| error.to_string()))
        .collect::<Result<_, _>>()?;
    let provider: TsaProvider = Box::new(move |root: &[u8; 32]| {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|_| "cannot start the TSA runtime")?;
        let imprint = MessageImprint {
            hash_algorithm: AlgorithmIdentifierOwned {
                oid: OID_SHA256,
                parameters: Some(der::Any::null()),
            },
            hashed_message: OctetString::new(root.to_vec())
                .map_err(|_| "cannot encode the message imprint")?,
        };
        let mut nonce_bytes = [0u8; 16];
        getrandom::fill(&mut nonce_bytes).map_err(|_| "failed to generate TSA nonce")?;
        nonce_bytes[0] &= 0x7f;
        nonce_bytes[0] |= 0x01;
        let nonce = Int::new(&nonce_bytes).map_err(|_| "failed to encode TSA nonce")?;
        let request = TimeStampReq {
            version: 1,
            message_imprint: imprint.clone(),
            req_policy: None,
            nonce: Some(nonce.clone()),
            cert_req: true,
            extensions: None,
        };
        let (status, token, token_der) = runtime
            .block_on(transport::request_token_response(
                &url,
                &request,
                TSA_TIMEOUT,
            ))
            .map_err(|_| "the TSA request failed")?;
        let token = token.ok_or("the TSA granted no token")?;
        let token_der = token_der.ok_or("the TSA token has no DER")?;
        let verified = verify::verify_token(
            &token,
            &VerifyOptions {
                trusted_roots: &roots,
                expected_imprint: Some(&imprint),
                expected_nonce: Some(&nonce),
            },
        )
        .map_err(|_| "the TSA token does not verify")?;
        let imprint: [u8; 32] = token
            .tst_info
            .message_imprint
            .hashed_message
            .as_bytes()
            .try_into()
            .map_err(|_| "the TSA imprint is not 32 bytes")?;
        Ok(TsaResponse {
            status_granted: status == 0 || status == 1,
            message_imprint: imprint,
            cert_valid_now: true,
            cert_not_revoked: verified.revocation == RevocationStatus::Good,
            signature_valid: true,
            token_bytes: token_der,
        })
    });
    Ok(TsaAnchor::without_pending_counter(provider))
}

/// The DER certificates of a PEM file.
fn read_pem_certificates(path: &Path) -> Result<Vec<Vec<u8>>, String> {
    let text = std::fs::read_to_string(path)
        .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    const BEGIN: &str = "-----BEGIN CERTIFICATE-----";
    const END: &str = "-----END CERTIFICATE-----";
    let mut certificates = Vec::new();
    let mut rest = text.as_str();
    while let Some(start) = rest.find(BEGIN) {
        let body = &rest[start + BEGIN.len()..];
        let end = body
            .find(END)
            .ok_or("unterminated certificate in the roots file")?;
        let encoded: String = body[..end].chars().filter(|c| !c.is_whitespace()).collect();
        certificates.push(
            base64_decode(&encoded)
                .map_err(|error| format!("invalid base64 in the roots file: {error}"))?,
        );
        rest = &body[end + END.len()..];
    }
    if certificates.is_empty() {
        return Err("no certificate in the roots file".to_owned());
    }
    Ok(certificates)
}

/// `certificates` as a concatenated PEM certificate bundle.
fn certificates_pem(certificates: &[Vec<u8>]) -> String {
    certificates
        .iter()
        .map(|der| {
            let encoded = base64_encode(der);
            let mut pem = String::from("-----BEGIN CERTIFICATE-----\n");
            for chunk in encoded.as_bytes().chunks(64) {
                pem.push_str(std::str::from_utf8(chunk).expect("base64 is ASCII"));
                pem.push('\n');
            }
            pem.push_str("-----END CERTIFICATE-----\n");
            pem
        })
        .collect()
}

/// The standard base64 alphabet (`A-Za-z0-9+/`), padded with `=`.
const BASE64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// Standard base64 with padding (the PEM body encoding; no dependency needed).
fn base64_encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let second = chunk.get(1).copied().unwrap_or(0);
        let third = chunk.get(2).copied().unwrap_or(0);
        let block = (u32::from(chunk[0]) << 16) | (u32::from(second) << 8) | u32::from(third);
        out.push(BASE64[(block >> 18) as usize & 63] as char);
        out.push(BASE64[(block >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 {
            BASE64[(block >> 6) as usize & 63] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            BASE64[block as usize & 63] as char
        } else {
            '='
        });
    }
    out
}

/// Decodes standard padded base64, ignoring whitespace.
fn base64_decode(text: &str) -> Result<Vec<u8>, String> {
    let cleaned: Vec<u8> = text
        .bytes()
        .filter(|byte| !byte.is_ascii_whitespace())
        .collect();
    if !cleaned.len().is_multiple_of(4) {
        return Err("length is not a multiple of 4".to_owned());
    }
    let groups = cleaned.len() / 4;
    let mut out = Vec::with_capacity(groups * 3);
    for (index, group) in cleaned.chunks(4).enumerate() {
        let last = index + 1 == groups;
        let mut values = [0u8; 4];
        let mut padding = 0;
        for (slot, &byte) in group.iter().enumerate() {
            if byte == b'=' {
                if !last || slot < 2 {
                    return Err("misplaced padding".to_owned());
                }
                padding += 1;
            } else {
                values[slot] = BASE64
                    .iter()
                    .position(|&candidate| candidate == byte)
                    .ok_or_else(|| format!("invalid character {:?}", byte as char))?
                    as u8;
            }
        }
        if padding == 1 && group[3] != b'=' {
            return Err("padding is not trailing".to_owned());
        }
        let block = (u32::from(values[0]) << 18)
            | (u32::from(values[1]) << 12)
            | (u32::from(values[2]) << 6)
            | u32::from(values[3]);
        out.push((block >> 16) as u8);
        if padding < 2 {
            out.push((block >> 8) as u8);
        }
        if padding < 1 {
            out.push(block as u8);
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_matches_the_standard_vectors() {
        // RFC 4648 §10.
        for (plain, encoded) in [
            ("", ""),
            ("f", "Zg=="),
            ("fo", "Zm8="),
            ("foo", "Zm9v"),
            ("foob", "Zm9vYg=="),
            ("fooba", "Zm9vYmE="),
            ("foobar", "Zm9vYmFy"),
        ] {
            assert_eq!(base64_encode(plain.as_bytes()), encoded, "{plain:?}");
            assert_eq!(base64_decode(encoded).expect("decode"), plain.as_bytes());
        }
        // Whitespace is ignored on decode (PEM wraps at 64 columns).
        assert_eq!(base64_decode("Zm9v\nYmFy\r\n").expect("decode"), b"foobar");
        for bad in ["Zg=", "Z===", "Zg==Zg==", "!!!!", "Zg=a"] {
            assert!(base64_decode(bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn a_pem_round_trips_through_the_reader() {
        let certificates = vec![vec![0x30, 0x03, 0x02, 0x01, 0x05], vec![0x30, 0x00]];
        let pem = certificates_pem(&certificates);
        let dir = std::env::temp_dir().join(format!("nexus-bundle-pem-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("dir");
        let path = dir.join("roots.pem");
        std::fs::write(&path, &pem).expect("write");
        assert_eq!(read_pem_certificates(&path).expect("read"), certificates);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_file_without_a_certificate_is_refused() {
        let dir =
            std::env::temp_dir().join(format!("nexus-bundle-pem-empty-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("dir");
        let path = dir.join("roots.pem");
        std::fs::write(&path, "not a certificate").expect("write");
        assert!(read_pem_certificates(&path).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn export_options_parse_and_conflicts_are_refused() {
        let args = parse_export_args(
            ["--out", "bundle", "--index", "3", "--tenant", "acme"]
                .into_iter()
                .map(str::to_owned),
        )
        .expect("parse");
        assert_eq!(args.out, Some(PathBuf::from("bundle")));
        assert_eq!(args.index, Some(3));
        assert_eq!(args.tenant.as_deref(), Some("acme"));

        assert!(parse_export_args(
            ["--out", "b", "--index", "1", "--receipt-id", "aa"]
                .into_iter()
                .map(str::to_owned)
        )
        .is_ok());
        assert!(export(ExportArgs {
            out: Some(PathBuf::from("b")),
            index: Some(1),
            receipt_id: Some("aa".to_owned()),
            ..ExportArgs::default()
        })
        .is_err());
        assert!(parse_export_args(["--out"].into_iter().map(str::to_owned)).is_err());
    }

    use std::sync::atomic::{AtomicU64, Ordering};

    use nexus_acp::encode_hex;
    use nexus_verify::checkpoint_note::{CheckpointNote, CosignatureEvidence, NoteBody};
    use sha2::{Digest, Sha256};

    static NEXT_MODERNIZE: AtomicU64 = AtomicU64::new(0);

    fn modernize_scratch(label: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "nexus-bundle-modernize-{label}-{}-{}",
            std::process::id(),
            NEXT_MODERNIZE.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("create the scratch dir");
        dir
    }

    /// Builds a legacy note text (LF line endings) with `witnesses` dummy
    /// `-- ` signature lines. The mapping never verifies the legacy
    /// signatures, so structural dummy payloads suffice.
    fn legacy_note_text(
        log_id: &str,
        tree_size: u64,
        root: [u8; 32],
        witnesses: &[&str],
    ) -> String {
        let body = NoteBody::new_legacy(log_id, tree_size, root).expect("legacy body");
        let mut note = CheckpointNote::unsigned(body);
        for (index, witness) in witnesses.iter().enumerate() {
            let mut signature = [0u8; 64];
            signature[0] = index as u8 + 1;
            note.cosignatures.push(CosignatureEvidence::legacy_ed25519(
                *witness,
                note.body.clone(),
                signature,
            ));
        }
        note.to_legacy_note_text()
    }

    /// Two witness specs from distinct operators with distinct keys.
    fn witness_specs() -> Vec<String> {
        vec![
            format!("w-a@org-a@https://w-a.example@{}", encode_hex(&[1u8; 32])),
            format!("w-b@org-b@https://w-b.example@{}", encode_hex(&[2u8; 32])),
        ]
    }

    #[test]
    fn a_valid_legacy_note_modernizes_end_to_end_and_writes_the_d2_note() {
        let dir = modernize_scratch("e2e");
        let log = dir.join("legacy.note");
        let text = legacy_note_text("cli-log", 4, [0x55; 32], &["legacy-w1"]);
        std::fs::write(&log, text.as_bytes()).expect("write legacy note");
        let out = dir.join("out");
        let state = dir.join("state");

        modernize(ModernizeArgs {
            log: Some(log.clone()),
            out: Some(out.clone()),
            state_dir: Some(state.clone()),
            witness: witness_specs(),
            help: false,
        })
        .expect("modernize succeeds");

        // The D2 note was written and round-trips from its text form.
        let note_path = out.join("checkpoint.note");
        let written = std::fs::read_to_string(&note_path).expect("checkpoint.note");
        let note = CheckpointNote::from_note_text(&written).expect("reparse");
        assert!(!note.is_legacy());
        assert!(note.log_signature.is_some());
        assert_eq!(note.cosignatures.len(), 2);
        assert_eq!(note.body.tree_size, 4);
        assert_eq!(note.body.root, [0x55; 32]);
        assert!(note.body.origin.starts_with("nexus-zt.log/"));

        // The provenance record sits next to the note and matches the store.
        let record: serde_json::Value = serde_json::from_slice(
            &std::fs::read(out.join("modernization-provenance.json")).expect("provenance record"),
        )
        .expect("parse the provenance record");
        assert_eq!(record["oldOrigin"], "nexus-zt.tlog/v1/cli-log");
        assert_eq!(record["newOrigin"], note.body.origin.as_str());

        let store = nexus_gateway::ops_store::OpsStore::open(&ops_store::ops_store_path(&state))
            .expect("open the ops store");
        let provenance = store
            .load_legacy_migration_provenance("nexus-zt.tlog/v1/cli-log")
            .expect("load the provenance")
            .expect("the provenance row is present");
        assert_eq!(provenance.new_origin, note.body.origin);
        assert_eq!(
            provenance.legacy_note_sha256,
            encode_hex(&Sha256::digest(text.as_bytes()))
        );
        assert!(provenance.migrated_at_ms > 0);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_idempotent_second_run_reports_the_mapping_and_writes_nothing() {
        let dir = modernize_scratch("idempotent");
        let log = dir.join("legacy.note");
        let text = legacy_note_text("cli-log", 3, [0x11; 32], &[]);
        std::fs::write(&log, text.as_bytes()).expect("write legacy note");
        let out = dir.join("out");
        let state = dir.join("state");
        let args = || ModernizeArgs {
            log: Some(log.clone()),
            out: Some(out.clone()),
            state_dir: Some(state.clone()),
            witness: witness_specs(),
            help: false,
        };

        modernize(args()).expect("the first run modernizes");
        let store = nexus_gateway::ops_store::OpsStore::open(&ops_store::ops_store_path(&state))
            .expect("open the ops store");
        let before = store
            .load_legacy_migration_provenance("nexus-zt.tlog/v1/cli-log")
            .expect("load")
            .expect("provenance");

        // Remove both written files: an idempotent re-run must not recreate
        // either of them.
        std::fs::remove_file(out.join("checkpoint.note")).expect("remove the note");
        std::fs::remove_file(out.join("modernization-provenance.json"))
            .expect("remove the provenance record");

        modernize(args()).expect("the second run succeeds");
        assert!(
            !out.join("checkpoint.note").exists(),
            "an idempotent re-run must not write a note"
        );
        assert!(
            !out.join("modernization-provenance.json").exists(),
            "an idempotent re-run must not write a provenance record"
        );

        let after = store
            .load_legacy_migration_provenance("nexus-zt.tlog/v1/cli-log")
            .expect("load")
            .expect("provenance");
        assert_eq!(before, after, "the provenance row is untouched");

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn crlf_input_fails_closed_and_writes_nothing() {
        let dir = modernize_scratch("crlf");
        let log = dir.join("legacy.note");
        let lf = legacy_note_text("crlf-log", 2, [0x66; 32], &["legacy-w1"]);
        let crlf = lf.replace('\n', "\r\n");
        std::fs::write(&log, crlf.as_bytes()).expect("write the CRLF note");
        let out = dir.join("out");
        let state = dir.join("state");

        let error = modernize(ModernizeArgs {
            log: Some(log),
            out: Some(out.clone()),
            state_dir: Some(state),
            witness: witness_specs(),
            help: false,
        })
        .expect_err("CRLF input must fail closed");
        assert!(
            error.contains("malformed"),
            "the parse failure must be surfaced to the operator, got {error:?}"
        );
        assert!(
            !out.exists(),
            "a failed run must not create the output directory"
        );

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_single_witness_or_duplicate_operators_fail_closed() {
        let dir = modernize_scratch("single-witness");
        let log = dir.join("legacy.note");
        let text = legacy_note_text("cli-log", 1, [0x77; 32], &[]);
        std::fs::write(&log, text.as_bytes()).expect("write legacy note");
        let out = dir.join("out");
        let state = dir.join("state");

        // A single witness cannot meet the D2 quorum.
        let error = modernize(ModernizeArgs {
            log: Some(log.clone()),
            out: Some(out.clone()),
            state_dir: Some(state.clone()),
            witness: vec![format!(
                "w-a@org-a@https://w-a.example@{}",
                encode_hex(&[1u8; 32])
            )],
            help: false,
        })
        .expect_err("one witness cannot meet the quorum");
        assert!(error.contains("at least two --witness"), "{error:?}");

        // Two witnesses from the same operator also fail closed.
        let error = modernize(ModernizeArgs {
            log: Some(log.clone()),
            out: Some(out.clone()),
            state_dir: Some(state.clone()),
            witness: vec![
                format!("w-a@org-a@https://w-a.example@{}", encode_hex(&[1u8; 32])),
                format!("w-b@org-a@https://w-b.example@{}", encode_hex(&[2u8; 32])),
            ],
            help: false,
        })
        .expect_err("one operator cannot meet a distinct-operator quorum");
        assert!(error.contains("duplicate operator_id"), "{error:?}");

        assert!(
            !out.exists(),
            "a failed run must not create the output directory"
        );

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn modernize_options_parse_and_help_is_recognized() {
        let args = parse_modernize_args(
            [
                "--log",
                "legacy.note",
                "--out",
                "out",
                "--state-dir",
                "state",
                "--witness",
                "w-a@org-a@https://w-a.example@aabb",
                "--witness",
                "w-b@org-b@https://w-b.example@ccdd",
            ]
            .into_iter()
            .map(str::to_owned),
        )
        .expect("parse");
        assert_eq!(args.log, Some(PathBuf::from("legacy.note")));
        assert_eq!(args.out, Some(PathBuf::from("out")));
        assert_eq!(args.state_dir, Some(PathBuf::from("state")));
        assert_eq!(args.witness.len(), 2);
        assert!(!args.help);

        assert!(
            parse_modernize_args(["--help"].into_iter().map(str::to_owned))
                .expect("parse")
                .help
        );
        assert!(
            parse_modernize_args(["-h"].into_iter().map(str::to_owned))
                .expect("parse")
                .help
        );
        assert!(parse_modernize_args(["--log"].into_iter().map(str::to_owned)).is_err());
        assert!(parse_modernize_args(["--nope"].into_iter().map(str::to_owned)).is_err());
    }

    #[test]
    fn witness_specs_build_cosigners_and_bad_specs_are_refused() {
        let seed = encode_hex(&[7u8; 32]);
        let cosigner = build_witness_cosigner(&format!("w-a@org-a@https://w-a.example@{seed}"))
            .expect("a hex-seed spec builds a cosigner");
        assert_eq!(cosigner.witness_id(), "w-a");
        assert_eq!(cosigner.operator_id(), "org-a");
        assert_eq!(cosigner.endpoint(), "https://w-a.example");

        // A different key gives a different public key; the same key the same.
        let other = build_witness_cosigner(&format!(
            "w-b@org-b@https://w-b.example@{}",
            encode_hex(&[8u8; 32])
        ))
        .expect("a second cosigner");
        assert_ne!(cosigner.public_key(), other.public_key());
        let same = build_witness_cosigner(&format!("w-c@org-c@https://w-c.example@{seed}"))
            .expect("a repeat of the same seed");
        assert_eq!(cosigner.public_key(), same.public_key());

        // The file: form reads the hex seed from a file, whitespace trimmed.
        let dir = modernize_scratch("witness-file");
        let key_file = dir.join("witness.key");
        std::fs::write(&key_file, format!("{seed}\n")).expect("write the seed file");
        let from_file = build_witness_cosigner(&format!(
            "w-a@org-a@https://w-a.example@file:{}",
            key_file.display()
        ))
        .expect("a file: spec builds a cosigner");
        assert_eq!(from_file.public_key(), cosigner.public_key());

        // Refusals: wrong shape, empty fields, bad hex, wrong length, missing file.
        assert!(build_witness_cosigner("only-two@parts").is_err());
        assert!(build_witness_cosigner("@org@https://w-a.example@deadbeef").is_err());
        assert!(build_witness_cosigner(&format!("w-a@@https://w-a.example@{seed}")).is_err());
        assert!(build_witness_cosigner("w-a@org-a@https://w-a.example@zz").is_err());
        // 32 hex characters decode to 16 bytes, not the required 32.
        assert!(build_witness_cosigner(&format!(
            "w-a@org-a@https://w-a.example@{}",
            "ab".repeat(16)
        ))
        .is_err());
        assert!(build_witness_cosigner(&format!(
            "w-a@org-a@https://w-a.example@file:{}",
            dir.join("missing.key").display()
        ))
        .is_err());

        let _ = std::fs::remove_dir_all(&dir);
    }
}
