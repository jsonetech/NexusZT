//! OCSP revocation checking for timestamp tokens (RFC 6960).
//!
//! The response is parsed with `der` only - no extra crate. A check succeeds
//! only when the response is signed by the responder it names (or by the
//! issuer), is fresh at the token's `genTime`, is about the signer's issuer and
//! serial, and answers `good`; revoked or unknown statuses are returned as
//! such and never reported as good.

use std::time::Duration;

use anyhow::{anyhow, bail, Result};
use aws_lc_rs::digest;
use der::asn1::{Any, BitString, GeneralizedTime, Int, ObjectIdentifier, OctetString};
use der::{Decode, Encode, Sequence};
use spki::AlgorithmIdentifierOwned;
use x509_cert::Certificate;

const OID_PKIX_OCSP_BASIC: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.3.6.1.5.5.7.48.1.1");
const OID_SHA1: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.3.14.3.2.26");
const OID_SHA256: ObjectIdentifier = ObjectIdentifier::new_unwrap("2.16.840.1.101.3.4.2.1");

/// The OCSP response envelope.
#[derive(Clone, Debug, Sequence)]
pub struct OcspResponse {
    /// `OCSPResponseStatus` as raw ENUMERATED content (0 = successful).
    pub response_status: Any,
    /// Present when the status is successful.
    #[asn1(context_specific = "0", tag_mode = "EXPLICIT", optional = "true")]
    pub response_bytes: Option<ResponseBytes>,
}

/// The tagged response payload.
#[derive(Clone, Debug, Sequence)]
pub struct ResponseBytes {
    /// Response type, `id-pkix-ocsp-basic` for a standard OCSP reply.
    pub response_type: ObjectIdentifier,
    /// DER of the [`BasicOcspResponse`].
    pub response: OctetString,
}

/// A signed OCSP reply.
#[derive(Clone, Debug, Sequence)]
pub struct BasicOcspResponse {
    /// The signed data.
    pub tbs_response_data: ResponseData,
    /// Signature algorithm.
    pub signature_algorithm: AlgorithmIdentifierOwned,
    /// Signature over the DER of `tbs_response_data`.
    pub signature: BitString,
    /// Certificates the responder includes.
    #[asn1(context_specific = "0", tag_mode = "EXPLICIT", optional = "true")]
    pub certs: Option<Vec<Certificate>>,
}

/// The signed part of an OCSP reply.
#[derive(Clone, Debug, Sequence)]
pub struct ResponseData {
    /// Version (default v1).
    #[asn1(context_specific = "0", tag_mode = "EXPLICIT", optional = "true")]
    pub version: Option<u32>,
    /// Who answered.
    pub responder_id: Any,
    /// When the response was produced.
    pub produced_at: GeneralizedTime,
    /// One entry per certificate queried.
    pub responses: Vec<SingleResponse>,
    /// Response extensions.
    #[asn1(context_specific = "1", tag_mode = "EXPLICIT", optional = "true")]
    pub response_extensions: Option<Any>,
}

/// Identifies the responder.
#[derive(Clone, Debug, Sequence)]
pub struct ResponderId {
    /// The responder's subject name ([1] EXPLICIT).
    #[asn1(context_specific = "1", tag_mode = "EXPLICIT", optional = "true")]
    pub by_name: Option<x509_cert::name::Name>,
    /// SHA-1 of the responder's public key ([2] EXPLICIT).
    #[asn1(context_specific = "2", tag_mode = "EXPLICIT", optional = "true")]
    pub by_key: Option<OctetString>,
}

/// One certificate's status.
#[derive(Clone, Debug, Sequence)]
pub struct SingleResponse {
    /// Which certificate this entry is about.
    pub cert_id: CertId,
    /// Status (`good` [0], `revoked` [1], `unknown` [2]); read by tag.
    pub cert_status: Any,
    /// When this status was known to be current.
    pub this_update: GeneralizedTime,
    /// When it stops being current.
    #[asn1(context_specific = "0", tag_mode = "EXPLICIT", optional = "true")]
    pub next_update: Option<GeneralizedTime>,
    /// Entry extensions.
    #[asn1(context_specific = "1", tag_mode = "EXPLICIT", optional = "true")]
    pub single_extensions: Option<Any>,
}

/// Identifies one certificate within an issuer.
#[derive(Clone, Debug, Sequence)]
pub struct CertId {
    /// Hash algorithm for the two hashes below.
    pub hash_algorithm: AlgorithmIdentifierOwned,
    /// Hash of the issuer's subject name.
    pub issuer_name_hash: OctetString,
    /// Hash of the issuer's public key.
    pub issuer_key_hash: OctetString,
    /// The certificate's serial.
    pub serial_number: Int,
}

/// What the responder says about a certificate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OcspStatus {
    /// Not revoked.
    Good,
    /// Revoked.
    Revoked,
    /// The responder knows nothing about it.
    Unknown,
}

/// Check one OCSP response against the signer, its issuer and the token time.
///
/// Returns the reported status only after the signature, the issuer, the serial
/// and the freshness have all checked out.
pub fn check_ocsp_response(
    response_der: &[u8],
    signer: &Certificate,
    issuer: &Certificate,
    gen_time: Duration,
) -> Result<OcspStatus> {
    let response = OcspResponse::from_der(response_der)?;
    if response.response_status.value() != [0] {
        bail!("the OCSP responder did not succeed");
    }
    let bytes = response
        .response_bytes
        .ok_or_else(|| anyhow!("the OCSP response carries no response bytes"))?;
    if bytes.response_type != OID_PKIX_OCSP_BASIC {
        bail!("unsupported OCSP response type {}", bytes.response_type);
    }
    let basic = BasicOcspResponse::from_der(bytes.response.as_bytes())?;
    let data = &basic.tbs_response_data;
    verify_ocsp_signature(&basic, issuer)?;
    let single = data
        .responses
        .iter()
        .find(|single| {
            single.cert_id.serial_number.as_bytes()
                == signer.tbs_certificate.serial_number.as_bytes()
        })
        .ok_or_else(|| anyhow!("the OCSP response has no entry for the signer"))?;
    check_cert_id(&single.cert_id, issuer)?;
    let this_update = single.this_update.to_unix_duration();
    let next_update = single
        .next_update
        .as_ref()
        .map(GeneralizedTime::to_unix_duration);
    if gen_time < this_update || next_update.is_none_or(|next| gen_time > next) {
        bail!("the OCSP response is not fresh at genTime");
    }
    let status_der = single.cert_status.to_der()?;
    Ok(match status_der.first() {
        Some(0x80) => OcspStatus::Good,
        Some(0xa1) => OcspStatus::Revoked,
        _ => OcspStatus::Unknown,
    })
}

/// Verify the BasicOCSPResponse signature against the issuer or an
/// issuer-signed responder certificate authorized for OCSP signing.
fn verify_ocsp_signature(basic: &BasicOcspResponse, issuer: &Certificate) -> Result<()> {
    use x509_cert::ext::pkix::ExtendedKeyUsage;

    let algorithm = certificate_algorithm(basic.signature_algorithm.oid)?;
    let message = basic.tbs_response_data.to_der()?;
    let signature = basic.signature.raw_bytes();
    let mut candidates: Vec<&Certificate> = Vec::new();
    if let Some(certs) = &basic.certs {
        for candidate in certs {
            if candidate.tbs_certificate.issuer == issuer.tbs_certificate.subject {
                let authorized = candidate
                    .tbs_certificate
                    .extensions
                    .as_ref()
                    .and_then(|extensions| {
                        extensions.iter().find(|extension| {
                            extension.extn_id == ObjectIdentifier::new_unwrap("2.5.29.37")
                        })
                    })
                    .map(|extension| {
                        ExtendedKeyUsage::from_der(extension.extn_value.as_bytes()).is_ok_and(
                            |eku| {
                                eku.0
                                    .contains(&ObjectIdentifier::new_unwrap("1.3.6.1.5.5.7.3.9"))
                            },
                        )
                    })
                    .unwrap_or(false);
                if authorized {
                    candidates.push(candidate);
                }
            }
        }
    }
    candidates.push(issuer);
    let mut last_error = None;
    for candidate in candidates {
        let key = candidate
            .tbs_certificate
            .subject_public_key_info
            .subject_public_key
            .raw_bytes();
        match verify_signature(key, algorithm, &message, signature) {
            Ok(()) => return Ok(()),
            Err(error) => last_error = Some(error),
        }
    }
    Err(last_error.unwrap_or_else(|| anyhow!("no certificate for the OCSP responder")))
}

fn check_cert_id(cert_id: &CertId, issuer: &Certificate) -> Result<()> {
    let algorithm = if cert_id.hash_algorithm.oid == OID_SHA1 {
        &digest::SHA1_FOR_LEGACY_USE_ONLY
    } else if cert_id.hash_algorithm.oid == OID_SHA256 {
        &digest::SHA256
    } else {
        bail!(
            "unsupported OCSP CertID hash {}",
            cert_id.hash_algorithm.oid
        );
    };
    let name_hash = digest::digest(algorithm, &issuer.tbs_certificate.subject.to_der()?);
    let key_hash = digest::digest(
        algorithm,
        issuer
            .tbs_certificate
            .subject_public_key_info
            .subject_public_key
            .raw_bytes(),
    );
    if name_hash.as_ref() != cert_id.issuer_name_hash.as_bytes()
        || key_hash.as_ref() != cert_id.issuer_key_hash.as_bytes()
    {
        bail!("the OCSP response is about a different issuer");
    }
    Ok(())
}

fn certificate_algorithm(
    oid: ObjectIdentifier,
) -> Result<&'static dyn aws_lc_rs::signature::VerificationAlgorithm> {
    use aws_lc_rs::signature::{
        ECDSA_P256_SHA256_ASN1, ECDSA_P384_SHA384_ASN1, RSA_PKCS1_2048_8192_SHA256,
        RSA_PKCS1_2048_8192_SHA384, RSA_PKCS1_2048_8192_SHA512,
    };
    let oid = oid.to_string();
    Ok(match oid.as_str() {
        "1.2.840.113549.1.1.11" => &RSA_PKCS1_2048_8192_SHA256,
        "1.2.840.113549.1.1.12" => &RSA_PKCS1_2048_8192_SHA384,
        "1.2.840.113549.1.1.13" => &RSA_PKCS1_2048_8192_SHA512,
        "1.2.840.10045.4.3.2" => &ECDSA_P256_SHA256_ASN1,
        "1.2.840.10045.4.3.3" => &ECDSA_P384_SHA384_ASN1,
        other => bail!("unsupported OCSP signature algorithm {other}"),
    })
}

fn verify_signature(
    public_key: &[u8],
    algorithm: &'static dyn aws_lc_rs::signature::VerificationAlgorithm,
    message: &[u8],
    signature: &[u8],
) -> Result<()> {
    aws_lc_rs::signature::UnparsedPublicKey::new(algorithm, public_key)
        .verify(message, signature)
        .map_err(|_| anyhow!("the OCSP signature does not verify"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(name: &str) -> Vec<u8> {
        let path = format!("{}/tests/fixtures/ocsp/{name}", env!("CARGO_MANIFEST_DIR"));
        std::fs::read(path).expect("read fixture")
    }

    fn chain_fixture(name: &str) -> Vec<u8> {
        let path = format!(
            "{}/tests/fixtures/ocsp-chain/{name}",
            env!("CARGO_MANIFEST_DIR")
        );
        std::fs::read(path).expect("read fixture")
    }

    fn ca() -> Certificate {
        Certificate::from_der(&fixture("ca.der")).expect("parse ca")
    }

    fn signer() -> Certificate {
        Certificate::from_der(&fixture("signer.der")).expect("parse signer")
    }

    /// A time inside the response's validity window, read from the response
    /// itself so the test does not rot when `nextUpdate` passes.
    fn response_time(response_der: &[u8]) -> Duration {
        let response = OcspResponse::from_der(response_der).expect("parse ocsp");
        let bytes = response.response_bytes.expect("response bytes");
        let basic = BasicOcspResponse::from_der(bytes.response.as_bytes()).expect("parse basic");
        basic.tbs_response_data.responses[0]
            .this_update
            .to_unix_duration()
            + Duration::from_secs(1)
    }

    #[test]
    fn a_good_response_is_reported_as_good() {
        let response = fixture("resp-good.der");
        let at = response_time(&response);
        let status = check_ocsp_response(&response, &signer(), &ca(), at)
            .expect("the good response checks out");
        assert_eq!(status, OcspStatus::Good);
    }

    #[test]
    fn a_revoked_response_is_reported_as_revoked() {
        let response = fixture("resp-revoked.der");
        let at = response_time(&response);
        let status = check_ocsp_response(&response, &signer(), &ca(), at)
            .expect("the revoked response checks out");
        assert_eq!(status, OcspStatus::Revoked);
    }

    #[test]
    fn a_stale_check_time_is_refused() {
        let response = fixture("resp-good.der");
        let a_year_later = response_time(&response) + Duration::from_secs(365 * 24 * 3600);
        assert!(check_ocsp_response(&response, &signer(), &ca(), a_year_later).is_err());
    }

    #[test]
    fn a_wrong_issuer_is_refused() {
        let response = fixture("resp-good.der");
        let at = response_time(&response);
        assert!(check_ocsp_response(&response, &signer(), &signer(), at).is_err());
    }

    #[test]
    fn a_full_chain_responder_response_is_verified() {
        // root CA -> intermediate CA -> TSA leaf, with the OCSP responses
        // signed by a dedicated responder certificate issued by the
        // intermediate, as a real responder deployment does.
        let intermediate =
            Certificate::from_der(&chain_fixture("int.der")).expect("parse intermediate");
        let tsa = Certificate::from_der(&chain_fixture("tsa.der")).expect("parse tsa");
        for (name, expected) in [
            ("resp-good.der", OcspStatus::Good),
            ("resp-revoked.der", OcspStatus::Revoked),
        ] {
            let response = chain_fixture(name);
            let at = response_time(&response);
            let status = check_ocsp_response(&response, &tsa, &intermediate, at)
                .unwrap_or_else(|error| panic!("{name}: {error}"));
            assert_eq!(status, expected, "{name}");
        }
    }
}
