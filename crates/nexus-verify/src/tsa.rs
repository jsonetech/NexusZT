//! RFC 3161 message-imprint extraction and full CMS/X.509 token verification.
//!
//! What the legacy [`message_imprint`] establishes: the token embedded in a
//! timestamp response is a CMS `SignedData` whose encapsulated content is a
//! `TSTInfo`, and the `TSTInfo` carries a `messageImprint` (digest algorithm
//! and digest). It establishes nothing about the token's signature or
//! certificate chain: a matching imprint is a commitment, never a trusted time.
//!
//! For verifier-chosen trust (D0), [`verify_timestamp_token`] checks the whole
//! RFC 3161 chain against roots supplied by the verifier's policy: signer
//! certificate from the CMS `SignerIdentifier`, critical `id-kp-timeStamping`
//! EKU, chain (max 8) to a policy root, validity at the token's `genTime`,
//! signed attributes (`contentType`, `messageDigest`) and the CMS signature.
//! It is pure (no clock, filesystem or network) and compiles to WASM.
//!
//! Path walked (RFC 3161 §2.4.2 over CMS, RFC 5652 §5):
//!
//! ```text
//! TimeStampResp   SEQUENCE { PKIStatusInfo, TimeStampToken }
//! TimeStampToken  ContentInfo SEQUENCE { contentType, [0] SignedData }
//! SignedData      SEQUENCE { version, digestAlgorithms, encapContentInfo, ... }
//! encapContentInfo SEQUENCE { eContentType, [0] OCTET STRING (TSTInfo DER) }
//! TSTInfo         SEQUENCE { version, policy, messageImprint, ... }
//! messageImprint  SEQUENCE { AlgorithmIdentifier, OCTET STRING }
//! ```

use std::time::Duration;

use ::cms::cert::CertificateChoices;
use ::cms::content_info::ContentInfo;
use ::cms::signed_data::{SignedAttributes, SignerIdentifier};
use ::der::asn1::{Any, GeneralizedTime, Int, ObjectIdentifier, OctetString};
use ::der::{Decode, Encode, Sequence};
use ::spki::AlgorithmIdentifierOwned;
use ::x509_cert::ext::pkix::{BasicConstraints, ExtendedKeyUsage};
use ::x509_cert::time::Time;
use ::x509_cert::Certificate;
use sha2::{Digest, Sha256, Sha384, Sha512};

use crate::der::{self, DerError, Tlv};

/// The DER content octets of the SHA-256 object identifier
/// (`2.16.840.1.101.3.4.2.1`), the only digest this verifier knows.
pub const OID_SHA256: [u8; 9] = [0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x02, 0x01];

const OID_ID_KP_TIME_STAMPING: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.3.6.1.5.5.7.3.8");
const OID_ID_CT_TST_INFO: ObjectIdentifier =
    ObjectIdentifier::new_unwrap("1.2.840.113549.1.9.16.1.4");
const OID_MESSAGE_DIGEST: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.2.840.113549.1.9.4");
const OID_CONTENT_TYPE: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.2.840.113549.1.9.3");
const OID_SHA384: ObjectIdentifier = ObjectIdentifier::new_unwrap("2.16.840.1.101.3.4.2.2");
const OID_SHA512: ObjectIdentifier = ObjectIdentifier::new_unwrap("2.16.840.1.101.3.4.2.3");
const OID_EKU: ObjectIdentifier = ObjectIdentifier::new_unwrap("2.5.29.37");
const OID_BASIC_CONSTRAINTS: ObjectIdentifier = ObjectIdentifier::new_unwrap("2.5.29.19");
const OID_SKI: ObjectIdentifier = ObjectIdentifier::new_unwrap("2.5.29.14");
const MAX_CHAIN_DEPTH: usize = 8;

/// The digest a timestamp token stamped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MessageImprint {
    /// OID content octets of the digest algorithm.
    pub hash_algorithm: Vec<u8>,
    /// The digest value.
    pub hashed_message: Vec<u8>,
}

/// Why no message imprint could be read from a timestamp response.
#[derive(Debug, thiserror::Error)]
pub enum TsaError {
    /// The response is not readable DER.
    #[error("the timestamp response is not readable DER: {0}")]
    Der(#[from] DerError),
    /// The response carries no granted token (only a status).
    #[error("the timestamp response carries no token")]
    NoToken,
    /// The token content is not a TSTInfo.
    #[error("the timestamp token content is not a TSTInfo")]
    NotTstInfo,
}

/// Why full RFC 3161 verification against a policy did not succeed.
///
/// [`TsaVerificationError::UntrustedRoot`] means the token is coherent but no
/// verifier-chosen root anchors it; it does not invalidate the bundle.
/// All other errors are broken cryptographic evidence.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum TsaVerificationError {
    /// The response or token is not readable DER.
    #[error("the timestamp response is not readable DER: {0}")]
    Der(String),
    /// The TSA refused the request or sent no token.
    #[error("the timestamp response carries no granted token")]
    NoToken,
    /// The token is structurally invalid or carries unexpected content.
    #[error("the timestamp token is malformed: {0}")]
    Malformed(String),
    /// The message imprint does not cover the expected checkpoint root.
    #[error("the token's message imprint does not cover the checkpoint root")]
    ImprintMismatch,
    /// The message imprint uses a digest algorithm this verifier does not know.
    #[error("the token's message imprint uses an unsupported digest")]
    UnsupportedDigest,
    /// The signer chain does not reach any root chosen by the verifier.
    #[error("the TSA certificate chain does not reach a root in the verifier's policy: {0}")]
    UntrustedRoot(String),
    /// The signer certificate lacks the critical `id-kp-timeStamping` EKU.
    #[error("the signer certificate is not authorized for id-kp-timeStamping: {0}")]
    EkuMissing(String),
    /// A certificate in the chain is not valid at the token's genTime.
    #[error("a certificate in the signer chain is not valid at the token's genTime: {0}")]
    Expired(String),
    /// A signature over the chain or the CMS signed attributes does not verify.
    #[error("a timestamp signature does not verify: {0}")]
    SignatureInvalid(String),
}

/// Facts established by a fully verified timestamp token.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimestampVerification {
    /// Time the trusted TSA claims, as seconds since the Unix epoch.
    pub gen_time: Duration,
}

/// RFC 3161 `TSTInfo` fields needed for policy verification.
#[derive(Clone, Debug, Sequence)]
struct TstInfo {
    version: u32,
    policy: ObjectIdentifier,
    message_imprint: TstMessageImprint,
    serial_number: Int,
    gen_time: GeneralizedTime,
    #[asn1(optional = "true")]
    accuracy: Option<Any>,
    #[asn1(default = "Default::default")]
    ordering: bool,
    #[asn1(optional = "true")]
    nonce: Option<Int>,
    #[asn1(context_specific = "0", tag_mode = "EXPLICIT", optional = "true")]
    tsa: Option<Any>,
    #[asn1(context_specific = "1", tag_mode = "IMPLICIT", optional = "true")]
    extensions: Option<Any>,
}

/// RFC 3161 `MessageImprint` in ASN.1 form.
#[derive(Clone, Debug, Sequence)]
struct TstMessageImprint {
    hash_algorithm: AlgorithmIdentifierOwned,
    hashed_message: OctetString,
}

/// RFC 3161 `PKIStatusInfo`.
#[derive(Clone, Debug, Sequence)]
struct PkiStatusInfo {
    status: u32,
    #[asn1(optional = "true")]
    status_string: Option<Any>,
    #[asn1(optional = "true")]
    fail_info: Option<Any>,
}

/// RFC 3161 `TimeStampResp`.
#[derive(Clone, Debug, Sequence)]
struct TimeStampResp {
    status: PkiStatusInfo,
    #[asn1(optional = "true")]
    time_stamp_token: Option<ContentInfo>,
}

/// Verifies a DER `TimeStampResp` against `trusted_roots_der` (DER X.509
/// certificates from the verifier's policy) and an expected SHA-256 imprint.
///
/// The chain is first matched structurally to a policy root, so a token from
/// an attacker-created authority reports [`TsaVerificationError::UntrustedRoot`]
/// rather than a broken-signature failure. Only then are EKU, validity at
/// `genTime`, chain signatures and CMS signed attributes verified.
///
/// # Errors
///
/// Returns [`TsaVerificationError`] naming the exact reason verification failed.
pub fn verify_timestamp_token(
    response: &[u8],
    trusted_roots_der: &[Vec<u8>],
    expected_imprint: &[u8; 32],
) -> Result<TimestampVerification, TsaVerificationError> {
    let parsed = TimeStampResp::from_der(response)
        .map_err(|error| TsaVerificationError::Der(error.to_string()))?;
    if parsed.status.status != 0 && parsed.status.status != 1 {
        return Err(TsaVerificationError::NoToken);
    }
    let content_info = parsed
        .time_stamp_token
        .ok_or(TsaVerificationError::NoToken)?;
    let signed_data: ::cms::signed_data::SignedData = content_info
        .content
        .decode_as()
        .map_err(|error| TsaVerificationError::Malformed(error.to_string()))?;
    if signed_data.encap_content_info.econtent_type != OID_ID_CT_TST_INFO {
        return Err(TsaVerificationError::Malformed(
            "the token's content type is not id-ct-TSTInfo".to_owned(),
        ));
    }
    let econtent = signed_data
        .encap_content_info
        .econtent
        .as_ref()
        .ok_or_else(|| TsaVerificationError::Malformed("no encapsulated content".to_owned()))?;
    let octets: OctetString = econtent
        .decode_as()
        .map_err(|error| TsaVerificationError::Malformed(error.to_string()))?;
    let tst_info = TstInfo::from_der(octets.as_bytes())
        .map_err(|error| TsaVerificationError::Malformed(error.to_string()))?;
    if tst_info.version != 1 {
        return Err(TsaVerificationError::Malformed(format!(
            "unsupported TSTInfo version {}",
            tst_info.version
        )));
    }
    let signer_info = signed_data
        .signer_infos
        .0
        .as_slice()
        .first()
        .ok_or_else(|| TsaVerificationError::Malformed("the token has no signer".to_owned()))?;

    if tst_info.message_imprint.hash_algorithm.oid
        != ObjectIdentifier::new_unwrap("2.16.840.1.101.3.4.2.1")
    {
        return Err(TsaVerificationError::UnsupportedDigest);
    }
    let expected = Sha256::digest(expected_imprint);
    if tst_info.message_imprint.hashed_message.as_bytes() != &expected[..] {
        return Err(TsaVerificationError::ImprintMismatch);
    }

    let roots = trusted_roots_der
        .iter()
        .map(|der| Certificate::from_der(der))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| {
            TsaVerificationError::Malformed(format!("invalid policy root: {error}"))
        })?;
    if roots.is_empty() {
        return Err(TsaVerificationError::UntrustedRoot(
            "the policy lists no TSA roots".to_owned(),
        ));
    }
    let mut certificates = Vec::new();
    if let Some(set) = &signed_data.certificates {
        for choice in set.0.iter() {
            if let CertificateChoices::Certificate(certificate) = choice {
                certificates.push(certificate.clone());
            }
        }
    }
    let signer = signer_certificate(&signer_info.sid, &certificates).ok_or_else(|| {
        TsaVerificationError::Malformed(
            "the token does not embed the signer certificate".to_owned(),
        )
    })?;

    let gen_time = tst_info.gen_time.to_unix_duration();
    let chain = find_chain(signer, &certificates, &roots)?;
    require_time_stamping_eku(signer)?;
    for certificate in &chain {
        ensure_valid_at(certificate, gen_time)?;
    }
    verify_chain_signatures(&chain)?;
    verify_signed_attributes(signer_info, &tst_info, signer)?;
    Ok(TimestampVerification { gen_time })
}

/// Finds the signer certificate named by the CMS `SignerIdentifier`.
fn signer_certificate<'a>(
    sid: &SignerIdentifier,
    certificates: &'a [Certificate],
) -> Option<&'a Certificate> {
    match sid {
        SignerIdentifier::IssuerAndSerialNumber(id) => certificates.iter().find(|certificate| {
            certificate.tbs_certificate.issuer == id.issuer
                && certificate.tbs_certificate.serial_number == id.serial_number
        }),
        SignerIdentifier::SubjectKeyIdentifier(ski) => certificates.iter().find(|certificate| {
            certificate
                .tbs_certificate
                .extensions
                .as_ref()
                .is_some_and(|extensions| {
                    extensions.iter().any(|extension| {
                        extension.extn_id == OID_SKI
                            && OctetString::from_der(extension.extn_value.as_bytes())
                                .is_ok_and(|value| value.as_bytes() == ski.0.as_bytes())
                    })
                })
        }),
    }
}

/// Walks from `leaf` to a policy root using only certificates embedded in the
/// token and the policy roots. Returns the chain leaf-first, root last.
fn find_chain(
    leaf: &Certificate,
    intermediates: &[Certificate],
    roots: &[Certificate],
) -> Result<Vec<Certificate>, TsaVerificationError> {
    let mut chain = vec![leaf.clone()];
    let mut current = leaf;
    for _ in 0..MAX_CHAIN_DEPTH {
        if roots.iter().any(|root| root == current) {
            return Ok(chain);
        }
        let issuer = intermediates
            .iter()
            .chain(roots.iter())
            .find(|candidate| candidate.tbs_certificate.subject == current.tbs_certificate.issuer)
            .ok_or_else(|| {
                TsaVerificationError::UntrustedRoot(
                    "no issuer certificate for the signer chain".to_owned(),
                )
            })?;
        require_ca(issuer)?;
        chain.push(issuer.clone());
        current = issuer;
    }
    Err(TsaVerificationError::UntrustedRoot(
        "no path from the signer to a policy root within 8 certificates".to_owned(),
    ))
}

fn require_time_stamping_eku(certificate: &Certificate) -> Result<(), TsaVerificationError> {
    let extensions = certificate
        .tbs_certificate
        .extensions
        .as_ref()
        .ok_or_else(|| TsaVerificationError::EkuMissing("no extensions".to_owned()))?;
    let extension = extensions
        .iter()
        .find(|extension| extension.extn_id == OID_EKU)
        .ok_or_else(|| TsaVerificationError::EkuMissing("no extended key usage".to_owned()))?;
    if !extension.critical {
        return Err(TsaVerificationError::EkuMissing(
            "extended key usage is not critical".to_owned(),
        ));
    }
    let eku = ExtendedKeyUsage::from_der(extension.extn_value.as_bytes())
        .map_err(|error| TsaVerificationError::EkuMissing(error.to_string()))?;
    if eku.0.len() != 1 || eku.0[0] != OID_ID_KP_TIME_STAMPING {
        return Err(TsaVerificationError::EkuMissing(
            "extended key usage is not exactly id-kp-timeStamping".to_owned(),
        ));
    }
    Ok(())
}

fn ensure_valid_at(certificate: &Certificate, at: Duration) -> Result<(), TsaVerificationError> {
    let validity = &certificate.tbs_certificate.validity;
    let not_before = time_to_duration(&validity.not_before);
    let not_after = time_to_duration(&validity.not_after);
    if at < not_before || at > not_after {
        return Err(TsaVerificationError::Expired(
            "certificate validity does not cover genTime".to_owned(),
        ));
    }
    Ok(())
}

fn require_ca(certificate: &Certificate) -> Result<(), TsaVerificationError> {
    let extension = certificate
        .tbs_certificate
        .extensions
        .as_ref()
        .and_then(|extensions| {
            extensions
                .iter()
                .find(|extension| extension.extn_id == OID_BASIC_CONSTRAINTS)
        })
        .ok_or_else(|| {
            TsaVerificationError::UntrustedRoot("an issuer has no basic constraints".to_owned())
        })?;
    let constraints = BasicConstraints::from_der(extension.extn_value.as_bytes())
        .map_err(|error| TsaVerificationError::UntrustedRoot(error.to_string()))?;
    if !constraints.ca {
        return Err(TsaVerificationError::UntrustedRoot(
            "an issuer certificate is not a CA".to_owned(),
        ));
    }
    Ok(())
}

fn time_to_duration(time: &Time) -> Duration {
    match time {
        Time::UtcTime(value) => value.to_unix_duration(),
        Time::GeneralTime(value) => value.to_unix_duration(),
    }
}

/// Verifies every certificate signature along the leaf-first `chain`.
fn verify_chain_signatures(chain: &[Certificate]) -> Result<(), TsaVerificationError> {
    for pair in chain.windows(2) {
        let (child, issuer) = (&pair[0], &pair[1]);
        let key = issuer
            .tbs_certificate
            .subject_public_key_info
            .to_der()
            .map_err(|error| TsaVerificationError::SignatureInvalid(error.to_string()))?;
        let algorithm = certificate_algorithm(child.signature_algorithm.oid)?;
        let data = child
            .tbs_certificate
            .to_der()
            .map_err(|error| TsaVerificationError::SignatureInvalid(error.to_string()))?;
        verify_public_key_signature(&key, algorithm, &data, child.signature.raw_bytes())?;
    }
    // A self-signed policy root is trusted by fiat but must still be coherent.
    if let Some(root) = chain.last() {
        if chain.len() == 1 || root.tbs_certificate.subject == root.tbs_certificate.issuer {
            let key = root
                .tbs_certificate
                .subject_public_key_info
                .to_der()
                .map_err(|error| TsaVerificationError::SignatureInvalid(error.to_string()))?;
            let algorithm = certificate_algorithm(root.signature_algorithm.oid)?;
            let data = root
                .tbs_certificate
                .to_der()
                .map_err(|error| TsaVerificationError::SignatureInvalid(error.to_string()))?;
            verify_public_key_signature(&key, algorithm, &data, root.signature.raw_bytes())?;
        }
    }
    Ok(())
}

/// An algorithm family resolved from an OID, with its digest.
#[derive(Clone, Copy)]
enum KeyAlgorithm {
    Rsa,
    P256,
    P384,
}

#[derive(Clone, Copy)]
struct AlgorithmSpec {
    key: KeyAlgorithm,
    digest: DigestKind,
    rsa_scheme: RsaScheme,
}

#[derive(Clone, Copy)]
enum RsaScheme {
    Pkcs1v15,
    Pss,
}

#[derive(Clone, Copy)]
enum DigestKind {
    Sha256,
    Sha384,
    Sha512,
}

fn certificate_algorithm(oid: ObjectIdentifier) -> Result<AlgorithmSpec, TsaVerificationError> {
    let (digest, key) = match oid.to_string().as_str() {
        "1.2.840.113549.1.1.11" => (DigestKind::Sha256, KeyAlgorithm::Rsa),
        "1.2.840.113549.1.1.12" => (DigestKind::Sha384, KeyAlgorithm::Rsa),
        "1.2.840.113549.1.1.13" => (DigestKind::Sha512, KeyAlgorithm::Rsa),
        "1.2.840.10045.4.3.2" => (DigestKind::Sha256, KeyAlgorithm::P256),
        "1.2.840.10045.4.3.3" => (DigestKind::Sha384, KeyAlgorithm::P384),
        other => {
            return Err(TsaVerificationError::SignatureInvalid(format!(
                "unsupported certificate signature algorithm {other}"
            )))
        }
    };
    Ok(AlgorithmSpec {
        key,
        digest,
        rsa_scheme: RsaScheme::Pkcs1v15,
    })
}

fn cms_algorithm(
    signature_oid: ObjectIdentifier,
    digest_oid: ObjectIdentifier,
) -> Result<AlgorithmSpec, TsaVerificationError> {
    let digest = digest_kind(digest_oid, true)?;
    let (key, rsa_scheme) = match signature_oid.to_string().as_str() {
        // OpenSSL puts the generic rsaEncryption OID in SignerInfo and selects
        // the digest via digestAlgorithm.
        "1.2.840.113549.1.1.1" => (KeyAlgorithm::Rsa, RsaScheme::Pkcs1v15),
        "1.2.840.113549.1.1.11" => (KeyAlgorithm::Rsa, RsaScheme::Pkcs1v15),
        "1.2.840.113549.1.1.12" => (KeyAlgorithm::Rsa, RsaScheme::Pkcs1v15),
        "1.2.840.113549.1.1.13" => (KeyAlgorithm::Rsa, RsaScheme::Pkcs1v15),
        "1.2.840.113549.1.1.10" => (KeyAlgorithm::Rsa, RsaScheme::Pss),
        "1.2.840.10045.4.3.2" => (KeyAlgorithm::P256, RsaScheme::Pkcs1v15),
        "1.2.840.10045.4.3.3" => (KeyAlgorithm::P384, RsaScheme::Pkcs1v15),
        other => {
            return Err(TsaVerificationError::SignatureInvalid(format!(
                "unsupported CMS signature algorithm {other}"
            )))
        }
    };
    Ok(AlgorithmSpec {
        key,
        digest,
        rsa_scheme,
    })
}

fn digest_kind(oid: ObjectIdentifier, allow_all: bool) -> Result<DigestKind, TsaVerificationError> {
    if oid == ObjectIdentifier::new_unwrap("2.16.840.1.101.3.4.2.1") {
        Ok(DigestKind::Sha256)
    } else if allow_all && oid == OID_SHA384 {
        Ok(DigestKind::Sha384)
    } else if allow_all && oid == OID_SHA512 {
        Ok(DigestKind::Sha512)
    } else {
        Err(TsaVerificationError::SignatureInvalid(format!(
            "unsupported digest algorithm {oid}"
        )))
    }
}

fn digest_bytes(kind: DigestKind, data: &[u8]) -> Vec<u8> {
    match kind {
        DigestKind::Sha256 => Sha256::digest(data).to_vec(),
        DigestKind::Sha384 => Sha384::digest(data).to_vec(),
        DigestKind::Sha512 => Sha512::digest(data).to_vec(),
    }
}

/// Verifies a signature using the public key in a DER `SubjectPublicKeyInfo`.
fn verify_public_key_signature(
    spki_der: &[u8],
    spec: AlgorithmSpec,
    message: &[u8],
    signature: &[u8],
) -> Result<(), TsaVerificationError> {
    use ::rsa::pkcs8::DecodePublicKey as _;
    let invalid =
        || TsaVerificationError::SignatureInvalid("a signature does not verify".to_owned());
    match (spec.key, spec.digest, spec.rsa_scheme) {
        (KeyAlgorithm::Rsa, DigestKind::Sha256, RsaScheme::Pkcs1v15) => {
            let key = ::rsa::PublicKey::from_public_key_der(spki_der).map_err(|_| invalid())?;
            key.pkcs1v15_verify::<Sha256>(message, signature)
                .map_err(|_| invalid())
        }
        (KeyAlgorithm::Rsa, DigestKind::Sha384, RsaScheme::Pkcs1v15) => {
            let key = ::rsa::PublicKey::from_public_key_der(spki_der).map_err(|_| invalid())?;
            key.pkcs1v15_verify::<Sha384>(message, signature)
                .map_err(|_| invalid())
        }
        (KeyAlgorithm::Rsa, DigestKind::Sha512, RsaScheme::Pkcs1v15) => {
            let key = ::rsa::PublicKey::from_public_key_der(spki_der).map_err(|_| invalid())?;
            key.pkcs1v15_verify::<Sha512>(message, signature)
                .map_err(|_| invalid())
        }
        (KeyAlgorithm::Rsa, DigestKind::Sha256, RsaScheme::Pss) => {
            let key = ::rsa::PublicKey::from_public_key_der(spki_der).map_err(|_| invalid())?;
            key.pss_verify::<Sha256>(message, signature)
                .map_err(|_| invalid())
        }
        (KeyAlgorithm::Rsa, DigestKind::Sha384, RsaScheme::Pss) => {
            let key = ::rsa::PublicKey::from_public_key_der(spki_der).map_err(|_| invalid())?;
            key.pss_verify::<Sha384>(message, signature)
                .map_err(|_| invalid())
        }
        (KeyAlgorithm::Rsa, DigestKind::Sha512, RsaScheme::Pss) => {
            let key = ::rsa::PublicKey::from_public_key_der(spki_der).map_err(|_| invalid())?;
            key.pss_verify::<Sha512>(message, signature)
                .map_err(|_| invalid())
        }
        (KeyAlgorithm::P256, _, _) => {
            use ::p256::ecdsa::signature::Verifier as _;
            let key = ::p256::ecdsa::VerifyingKey::from_public_key_der(spki_der)
                .map_err(|_| invalid())?;
            let sig = ::p256::ecdsa::Signature::from_der(signature).map_err(|_| invalid())?;
            key.verify(message, &sig).map_err(|_| invalid())
        }
        (KeyAlgorithm::P384, _, _) => {
            use ::p384::ecdsa::signature::Verifier as _;
            let key = ::p384::ecdsa::VerifyingKey::from_public_key_der(spki_der)
                .map_err(|_| invalid())?;
            let sig = ::p384::ecdsa::Signature::from_der(signature).map_err(|_| invalid())?;
            key.verify(message, &sig).map_err(|_| invalid())
        }
    }
}

fn attribute(
    attributes: &SignedAttributes,
    oid: ObjectIdentifier,
) -> Option<&::x509_cert::attr::Attribute> {
    attributes.iter().find(|attribute| attribute.oid == oid)
}

fn verify_signed_attributes(
    signer_info: &::cms::signed_data::SignerInfo,
    tst_info: &TstInfo,
    signer: &Certificate,
) -> Result<(), TsaVerificationError> {
    let attributes = signer_info.signed_attrs.as_ref().ok_or_else(|| {
        TsaVerificationError::SignatureInvalid(
            "the signer info has no signed attributes".to_owned(),
        )
    })?;
    let content_type = attribute(attributes, OID_CONTENT_TYPE)
        .and_then(|attribute| attribute.values.iter().next())
        .ok_or_else(|| {
            TsaVerificationError::SignatureInvalid(
                "the signed attributes lack contentType".to_owned(),
            )
        })?
        .decode_as::<ObjectIdentifier>()
        .map_err(|error| TsaVerificationError::Malformed(error.to_string()))?;
    if content_type != OID_ID_CT_TST_INFO {
        return Err(TsaVerificationError::Malformed(
            "the signed contentType is not id-ct-TSTInfo".to_owned(),
        ));
    }
    let message_digest = attribute(attributes, OID_MESSAGE_DIGEST)
        .and_then(|attribute| attribute.values.iter().next())
        .ok_or_else(|| {
            TsaVerificationError::SignatureInvalid(
                "the signed attributes lack messageDigest".to_owned(),
            )
        })?
        .decode_as::<OctetString>()
        .map_err(|error| TsaVerificationError::Malformed(error.to_string()))?;
    let digest_kind = digest_kind(signer_info.digest_alg.oid, true)?;
    let tst_der = tst_info
        .to_der()
        .map_err(|error| TsaVerificationError::Malformed(error.to_string()))?;
    if message_digest.as_bytes() != digest_bytes(digest_kind, &tst_der) {
        return Err(TsaVerificationError::SignatureInvalid(
            "the signed messageDigest does not match the encapsulated TSTInfo".to_owned(),
        ));
    }

    // The signature covers the DER SET OF encoding of the attributes; the
    // SignerInfo field carries them under an implicit [0] tag.
    let mut message = attributes
        .to_der()
        .map_err(|error| TsaVerificationError::Malformed(error.to_string()))?;
    if message.first() == Some(&0xa0) {
        message[0] = 0x31;
    }
    let spec = cms_algorithm(
        signer_info.signature_algorithm.oid,
        signer_info.digest_alg.oid,
    )?;
    let key_der = signer
        .tbs_certificate
        .subject_public_key_info
        .to_der()
        .map_err(|error| TsaVerificationError::SignatureInvalid(error.to_string()))?;
    verify_public_key_signature(&key_der, spec, &message, signer_info.signature.as_bytes())
}

/// Requires the element at `value` to be one child of `tag`.
fn tagged_child(value: &[u8], index: usize, tag: u8) -> Result<Tlv<'_>, TsaError> {
    let child = der::child(value, index)?;
    if child.tag != tag {
        return Err(DerError::UnexpectedTag {
            expected: tag,
            actual: child.tag,
        }
        .into());
    }
    Ok(child)
}

/// Extracts the message imprint of the token in a DER `TimeStampResp`.
///
/// # Errors
///
/// Returns [`TsaError`] when the response is not DER, carries no token, or the
/// token content is not a TSTInfo with a messageImprint.
pub fn message_imprint(response: &[u8]) -> Result<MessageImprint, TsaError> {
    // TimeStampResp ::= SEQUENCE { status, token OPTIONAL }
    let response = der::expect(response, der::SEQUENCE)?;
    let token = der::children(response.value)?
        .get(1)
        .copied()
        .ok_or(TsaError::NoToken)?;

    // ContentInfo ::= SEQUENCE { contentType, [0] EXPLICIT content }
    if token.tag != der::SEQUENCE {
        return Err(TsaError::NotTstInfo);
    }
    let wrapped = tagged_child(token.value, 1, der::CONTEXT_0)?;

    // SignedData ::= SEQUENCE { version, digestAlgorithms, encapContentInfo, ... }
    let signed_data = der::expect(wrapped.value, der::SEQUENCE)?;
    let encapsulated = tagged_child(signed_data.value, 2, der::SEQUENCE)?;

    // EncapsulatedContentInfo ::= SEQUENCE { eContentType, [0] EXPLICIT OCTET STRING }
    let content = tagged_child(encapsulated.value, 1, der::CONTEXT_0)?;
    let octets = der::expect(content.value, der::OCTET_STRING)?;

    // TSTInfo ::= SEQUENCE { version, policy, messageImprint, ... }
    let tst_info = der::expect(octets.value, der::SEQUENCE)?;
    let imprint = tagged_child(tst_info.value, 2, der::SEQUENCE)?;

    // MessageImprint ::= SEQUENCE { AlgorithmIdentifier, OCTET STRING }
    let algorithm = tagged_child(imprint.value, 0, der::SEQUENCE)?;
    let oid = tagged_child(algorithm.value, 0, der::OBJECT_IDENTIFIER)?;
    let hashed_message = tagged_child(imprint.value, 1, der::OCTET_STRING)?;

    Ok(MessageImprint {
        hash_algorithm: oid.value.to_vec(),
        hashed_message: hashed_message.value.to_vec(),
    })
}
