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

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;

use der::asn1::{Int, ObjectIdentifier, OctetString};
use der::{Decode, Encode};
use spki::AlgorithmIdentifierOwned;
use x509_cert::Certificate;

use nexus_acp::anchor::TsaResponse;
use nexus_gateway::anchor::aggregator::{AnchorAggregator, FileWitness, StdClock};
use nexus_gateway::anchor::TsaAnchor;
use nexus_gateway::bundle::{export_bundle_with_tsa, ReceiptSelection};
use nexus_gateway::tenant_scope::TenantScope;
use nexus_gateway::tsa::{
    transport,
    tst::{self, MessageImprint, TimeStampReq},
    verify::{self, RevocationStatus, VerifyOptions},
};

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
         \n\
         Exports an anchor evidence bundle from a real receipt log.\n\
         \n\
         options:\n\
         \x20 --out DIR            output directory (required, created)\n\
         \x20 --log PATH           receipt log (default: the ACP receipt log of the state dir)\n\
         \x20 --tenant ID          read the log of tenant ID instead of the installation log\n\
         \x20 --index N            leaf to prove (default: the newest receipt)\n\
         \x20 --receipt-id HEX     leaf to prove, by receipt id (excludes --index)\n\
         \x20 --tsa-url URL        anchor the checkpoint with this TSA\n\
         \x20 --tsa-roots PEM      trusted TSA roots (required with --tsa-url)\n\
         \x20 --witness PATH       aggregator witness file (default: <state dir>/anchor-witness.jsonl)\n\
         \x20 --state-dir PATH     ACP state directory (default: from the environment)"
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
}
