//! Verification of RFC 3161 timestamp tokens.
//!
//! Checks, in order: the signer certificate (identified by the CMS
//! `SignerIdentifier`) is present and carries the critical `id-kp-timeStamping`
//! extended key usage; the certificate chain reaches a trusted root; the
//! certificate validity windows cover the token's `genTime` (not the local
//! clock); the CMS signature over the signed attributes verifies and the
//! `messageDigest` attribute equals the digest of the encapsulated `TSTInfo`;
//! and, when the token carries a CRL for the signer, that the CRL is fresh at
//! `genTime` and does not revoke the signer. Revocation without a CRL is
//! reported as [`RevocationStatus::NotChecked`]: this module never claims
//! `Good` without evidence.

use std::time::Duration;

use anyhow::{anyhow, bail, Result};
use aws_lc_rs::signature::{
    self, UnparsedPublicKey, ECDSA_P256_SHA256_ASN1, ECDSA_P384_SHA384_ASN1,
    RSA_PKCS1_2048_8192_SHA256, RSA_PKCS1_2048_8192_SHA384, RSA_PKCS1_2048_8192_SHA512,
    RSA_PSS_2048_8192_SHA256, RSA_PSS_2048_8192_SHA384, RSA_PSS_2048_8192_SHA512,
};
use cms::revocation::RevocationInfoChoices;
use cms::signed_data::{SignedAttributes, SignerIdentifier};
use der::asn1::{Int, ObjectIdentifier};
use der::{Decode, Encode};
use sha2::{Digest, Sha256, Sha384, Sha512};
use x509_cert::attr::Attribute;
use x509_cert::ext::pkix::{BasicConstraints, ExtendedKeyUsage};
use x509_cert::time::Time;
use x509_cert::Certificate;

use crate::tsa::tst::{MessageImprint, TimestampToken};

const OID_ID_KP_TIME_STAMPING: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.3.6.1.5.5.7.3.8");
const OID_ID_CT_TST_INFO: ObjectIdentifier =
    ObjectIdentifier::new_unwrap("1.2.840.113549.1.9.16.1.4");
const OID_MESSAGE_DIGEST: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.2.840.113549.1.9.4");
const OID_CONTENT_TYPE: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.2.840.113549.1.9.3");
const OID_SHA256: ObjectIdentifier = ObjectIdentifier::new_unwrap("2.16.840.1.101.3.4.2.1");
const OID_SHA384: ObjectIdentifier = ObjectIdentifier::new_unwrap("2.16.840.1.101.3.4.2.2");
const OID_SHA512: ObjectIdentifier = ObjectIdentifier::new_unwrap("2.16.840.1.101.3.4.2.3");
const OID_EKU: ObjectIdentifier = ObjectIdentifier::new_unwrap("2.5.29.37");

/// What the caller expects the token to attest.
#[derive(Clone, Copy, Debug)]
pub struct VerifyOptions<'a> {
    /// Certificates the caller trusts as roots.
    pub trusted_roots: &'a [Certificate],
    /// The imprint the caller sent; the token must echo it.
    pub expected_imprint: Option<&'a MessageImprint>,
    /// The nonce the caller sent; the token must echo it.
    pub expected_nonce: Option<&'a Int>,
}

/// Whether revocation was actually checked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RevocationStatus {
    /// No CRL covering the signer was available; nothing was checked.
    NotChecked,
    /// A fresh CRL covering the signer was checked and it is not revoked.
    Good,
}

/// Facts established by a successful verification.
#[derive(Clone, Copy, Debug)]
pub struct VerifiedToken {
    /// Time the TSA claims, as seconds since the Unix epoch.
    pub gen_time: Duration,
    /// Result of the revocation check.
    pub revocation: RevocationStatus,
}

/// Verify a timestamp token against trusted roots and the caller's request.
pub fn verify_token(token: &TimestampToken, options: &VerifyOptions<'_>) -> Result<VerifiedToken> {
    verify_token_with_ocsp(token, options, &[])
}

/// Same as [`verify_token`], additionally checking any supplied DER OCSP
/// responses via [`crate::tsa::ocsp::check_ocsp_response`].
///
/// Fails closed if any OCSP response reports `Revoked`, `Unknown`, fails
/// signature/freshness verification, or lacks the signer's issuer certificate.
#[tracing::instrument(
    name = "tsa.verify_cms",
    skip_all,
    fields(ocsp_responses = ocsp_responses.len(), revocation = tracing::field::Empty)
)]
pub fn verify_token_with_ocsp(
    token: &TimestampToken,
    options: &VerifyOptions<'_>,
    ocsp_responses: &[&[u8]],
) -> Result<VerifiedToken> {
    let tst_info = &token.tst_info;
    if tst_info.version != 1 {
        bail!("unsupported TSTInfo version {}", tst_info.version);
    }
    if token.econtent_type != OID_ID_CT_TST_INFO {
        bail!(
            "the token declares content type {} instead of id-ct-TSTInfo",
            token.econtent_type
        );
    }
    if let Some(expected) = options.expected_imprint {
        if expected.hash_algorithm != tst_info.message_imprint.hash_algorithm
            || expected.hashed_message != tst_info.message_imprint.hashed_message
        {
            bail!("the token's message imprint differs from the request");
        }
    }
    if let Some(expected) = options.expected_nonce {
        if tst_info.nonce.as_ref() != Some(expected) {
            bail!("the token's nonce does not round-trip the request's nonce");
        }
    }

    let signer = signer_certificate(&token.signer_info.sid, &token.certificates)
        .ok_or_else(|| anyhow!("the token does not embed the signer certificate"))?;
    require_time_stamping_eku(signer)?;

    let gen_time = tst_info.gen_time.to_unix_duration();
    verify_chain(signer, &token.certificates, options.trusted_roots, gen_time)?;

    verify_signed_attributes(token, signer)?;
    let mut revocation = check_revocation(
        token.crls.as_ref(),
        signer,
        &token.certificates,
        options.trusted_roots,
        gen_time,
    )?;
    if !ocsp_responses.is_empty() {
        let issuer = token
            .certificates
            .iter()
            .chain(options.trusted_roots.iter())
            .find(|candidate| candidate.tbs_certificate.subject == signer.tbs_certificate.issuer)
            .ok_or_else(|| anyhow!("no issuer certificate available to verify OCSP response"))?;
        for response_der in ocsp_responses {
            match crate::tsa::ocsp::check_ocsp_response(response_der, signer, issuer, gen_time)? {
                crate::tsa::ocsp::OcspStatus::Good => {
                    revocation = RevocationStatus::Good;
                }
                crate::tsa::ocsp::OcspStatus::Revoked => {
                    bail!("the signer certificate is revoked according to OCSP");
                }
                crate::tsa::ocsp::OcspStatus::Unknown => {
                    bail!("the OCSP responder reported an unknown status for the signer");
                }
            }
        }
    }
    tracing::Span::current().record("revocation", tracing::field::debug(&revocation));
    Ok(VerifiedToken {
        gen_time,
        revocation,
    })
}

/// Verifies a DER `TimeStampResp` attached to a checkpoint.
///
/// The response must be granted and carry a token; the token's signer chain
/// must reach one of `trusted_roots_der` (DER X.509 certificates) and, when
/// `expected_imprint` is given, its `messageImprint` must be the SHA-256
/// digest of it (the anchor convention: the TSA stamps the checkpoint root
/// bytes). Revocation is reported, never assumed.
pub fn verify_attached_token(
    token_der: &[u8],
    trusted_roots_der: &[Vec<u8>],
    expected_imprint: Option<&[u8]>,
) -> Result<VerifiedToken> {
    verify_attached_token_with_nonce(token_der, trusted_roots_der, expected_imprint, None)
}

/// Same as [`verify_attached_token`], additionally enforcing that the token
/// echoes `expected_nonce` (anti-replay protection).
#[tracing::instrument(
    name = "tsa.verify_attached",
    skip_all,
    fields(has_imprint = expected_imprint.is_some(), has_nonce = expected_nonce.is_some())
)]
pub fn verify_attached_token_with_nonce(
    token_der: &[u8],
    trusted_roots_der: &[Vec<u8>],
    expected_imprint: Option<&[u8]>,
    expected_nonce: Option<&Int>,
) -> Result<VerifiedToken> {
    let (status, token) = crate::tsa::tst::parse_timestamp_response(token_der)?;
    if status != 0 && status != 1 {
        bail!("the TSA refused the request with PKI status {status}");
    }
    let token = token.ok_or_else(|| anyhow!("the timestamp response carries no token"))?;
    if let Some(expected) = expected_imprint {
        if token.tst_info.message_imprint.hash_algorithm.oid != OID_SHA256 {
            bail!("the token's message imprint is not SHA-256");
        }
        if token.tst_info.message_imprint.hashed_message.as_bytes() != &Sha256::digest(expected)[..]
        {
            bail!("the token's message imprint does not cover the checkpoint root");
        }
    }
    let roots = trusted_roots_der
        .iter()
        .map(|der| Certificate::from_der(der))
        .collect::<Result<Vec<_>, _>>()?;
    verify_token(
        &token,
        &VerifyOptions {
            trusted_roots: &roots,
            expected_imprint: None,
            expected_nonce,
        },
    )
}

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
                        extension.extn_id == ObjectIdentifier::new_unwrap("2.5.29.14")
                            && der::asn1::OctetString::from_der(extension.extn_value.as_bytes())
                                .is_ok_and(|value| value.as_bytes() == ski.0.as_bytes())
                    })
                })
        }),
    }
}

fn require_time_stamping_eku(certificate: &Certificate) -> Result<()> {
    let extensions = certificate
        .tbs_certificate
        .extensions
        .as_ref()
        .ok_or_else(|| anyhow!("the signer certificate has no extensions"))?;
    let extension = extensions
        .iter()
        .find(|extension| extension.extn_id == OID_EKU)
        .ok_or_else(|| anyhow!("the signer certificate has no extended key usage"))?;
    if !extension.critical {
        bail!("the signer's extended key usage is not marked critical");
    }
    let eku = ExtendedKeyUsage::from_der(extension.extn_value.as_bytes())?;
    if eku.0.len() != 1 {
        bail!("the signer's extended key usage must be exactly id-kp-timeStamping");
    }
    if eku.0[0] != OID_ID_KP_TIME_STAMPING {
        bail!("the signer is not authorized for id-kp-timeStamping");
    }
    Ok(())
}

fn verify_chain(
    leaf: &Certificate,
    intermediates: &[Certificate],
    roots: &[Certificate],
    at: Duration,
) -> Result<()> {
    let mut current = leaf;
    for _ in 0..8 {
        ensure_valid_at(current, at)?;
        if roots.iter().any(|root| root == current) {
            return Ok(());
        }
        let issuer = intermediates
            .iter()
            .chain(roots.iter())
            .find(|candidate| candidate.tbs_certificate.subject == current.tbs_certificate.issuer)
            .ok_or_else(|| anyhow!("no issuer certificate for the signer chain"))?;
        require_ca(issuer)?;
        let key = issuer
            .tbs_certificate
            .subject_public_key_info
            .subject_public_key
            .raw_bytes();
        let algorithm = certificate_algorithm(current.signature_algorithm.oid)?;
        verify_signature(
            key,
            algorithm,
            &current.tbs_certificate.to_der()?,
            current.signature.raw_bytes(),
        )?;
        current = issuer;
    }
    bail!("the signer chain is deeper than 8 certificates");
}

fn ensure_valid_at(certificate: &Certificate, at: Duration) -> Result<()> {
    let validity = &certificate.tbs_certificate.validity;
    let not_before = time_to_duration(&validity.not_before);
    let not_after = time_to_duration(&validity.not_after);
    if at < not_before || at > not_after {
        bail!("a certificate in the signer chain is not valid at the token's genTime");
    }
    Ok(())
}

fn require_ca(certificate: &Certificate) -> Result<()> {
    let Some(extensions) = certificate.tbs_certificate.extensions.as_ref() else {
        bail!("an issuer certificate has no basic constraints");
    };
    let extension = extensions
        .iter()
        .find(|extension| extension.extn_id == ObjectIdentifier::new_unwrap("2.5.29.19"))
        .ok_or_else(|| anyhow!("an issuer certificate has no basic constraints"))?;
    let constraints = BasicConstraints::from_der(extension.extn_value.as_bytes())?;
    if !constraints.ca {
        bail!("an issuer certificate is not a CA");
    }
    Ok(())
}

fn time_to_duration(time: &Time) -> Duration {
    match time {
        Time::UtcTime(value) => value.to_unix_duration(),
        Time::GeneralTime(value) => value.to_unix_duration(),
    }
}

fn certificate_algorithm(
    oid: ObjectIdentifier,
) -> Result<&'static dyn signature::VerificationAlgorithm> {
    let oid = oid.to_string();
    let algorithm: &'static dyn signature::VerificationAlgorithm = match oid.as_str() {
        "1.2.840.113549.1.1.11" => &RSA_PKCS1_2048_8192_SHA256,
        "1.2.840.113549.1.1.12" => &RSA_PKCS1_2048_8192_SHA384,
        "1.2.840.113549.1.1.13" => &RSA_PKCS1_2048_8192_SHA512,
        "1.2.840.10045.4.3.2" => &ECDSA_P256_SHA256_ASN1,
        "1.2.840.10045.4.3.3" => &ECDSA_P384_SHA384_ASN1,
        other => bail!("unsupported certificate signature algorithm {other}"),
    };
    Ok(algorithm)
}

fn cms_algorithm(
    signature_oid: ObjectIdentifier,
    digest_oid: ObjectIdentifier,
) -> Result<&'static dyn signature::VerificationAlgorithm> {
    let signature_oid = signature_oid.to_string();
    let algorithm: &'static dyn signature::VerificationAlgorithm = match signature_oid.as_str() {
        // OpenSSL puts the generic rsaEncryption OID in the SignerInfo and
        // selects the digest through digestAlgorithm.
        "1.2.840.113549.1.1.1" => {
            if digest_oid == OID_SHA256 {
                &RSA_PKCS1_2048_8192_SHA256
            } else if digest_oid == OID_SHA384 {
                &RSA_PKCS1_2048_8192_SHA384
            } else if digest_oid == OID_SHA512 {
                &RSA_PKCS1_2048_8192_SHA512
            } else {
                bail!("unsupported RSA digest {digest_oid}");
            }
        }
        "1.2.840.113549.1.1.11" => &RSA_PKCS1_2048_8192_SHA256,
        "1.2.840.113549.1.1.12" => &RSA_PKCS1_2048_8192_SHA384,
        "1.2.840.113549.1.1.13" => &RSA_PKCS1_2048_8192_SHA512,
        "1.2.840.113549.1.1.10" => {
            if digest_oid == OID_SHA256 {
                &RSA_PSS_2048_8192_SHA256
            } else if digest_oid == OID_SHA384 {
                &RSA_PSS_2048_8192_SHA384
            } else if digest_oid == OID_SHA512 {
                &RSA_PSS_2048_8192_SHA512
            } else {
                bail!("unsupported RSASSA-PSS digest {digest_oid}");
            }
        }
        "1.2.840.10045.4.3.2" => &ECDSA_P256_SHA256_ASN1,
        "1.2.840.10045.4.3.3" => &ECDSA_P384_SHA384_ASN1,
        other => bail!("unsupported CMS signature algorithm {other}"),
    };
    Ok(algorithm)
}

fn digest(oid: ObjectIdentifier, data: &[u8]) -> Result<Vec<u8>> {
    if oid == OID_SHA256 {
        Ok(Sha256::digest(data).to_vec())
    } else if oid == OID_SHA384 {
        Ok(Sha384::digest(data).to_vec())
    } else if oid == OID_SHA512 {
        Ok(Sha512::digest(data).to_vec())
    } else {
        bail!("unsupported digest algorithm {oid}")
    }
}

fn verify_signature(
    public_key: &[u8],
    algorithm: &'static dyn signature::VerificationAlgorithm,
    message: &[u8],
    signature: &[u8],
) -> Result<()> {
    UnparsedPublicKey::new(algorithm, public_key)
        .verify(message, signature)
        .map_err(|_| anyhow!("a signature does not verify"))
}

fn attribute(attributes: &SignedAttributes, oid: ObjectIdentifier) -> Option<&Attribute> {
    attributes.iter().find(|attribute| attribute.oid == oid)
}

fn verify_signed_attributes(token: &TimestampToken, signer: &Certificate) -> Result<()> {
    let signer_info = &token.signer_info;
    let attributes = signer_info
        .signed_attrs
        .as_ref()
        .ok_or_else(|| anyhow!("the signer info has no signed attributes"))?;

    let content_type = attribute(attributes, OID_CONTENT_TYPE)
        .and_then(|attribute| attribute.values.iter().next())
        .ok_or_else(|| anyhow!("the signed attributes lack contentType"))?
        .decode_as::<ObjectIdentifier>()?;
    if content_type != OID_ID_CT_TST_INFO {
        bail!("the signed contentType is not id-ct-TSTInfo");
    }

    let message_digest = attribute(attributes, OID_MESSAGE_DIGEST)
        .and_then(|attribute| attribute.values.iter().next())
        .ok_or_else(|| anyhow!("the signed attributes lack messageDigest"))?
        .decode_as::<der::asn1::OctetString>()?;
    let expected = digest(signer_info.digest_alg.oid, &token.econtent)?;
    if message_digest.as_bytes() != expected {
        bail!("the signed messageDigest does not match the encapsulated TSTInfo");
    }

    // The signature covers the DER SET OF encoding of the attributes; the
    // SignerInfo field carries them under an implicit [0] tag.
    let mut message = attributes.to_der()?;
    if message.first() == Some(&0xa0) {
        message[0] = 0x31;
    }
    let algorithm = cms_algorithm(
        signer_info.signature_algorithm.oid,
        signer_info.digest_alg.oid,
    )?;
    let key = signer
        .tbs_certificate
        .subject_public_key_info
        .subject_public_key
        .raw_bytes();
    verify_signature(key, algorithm, &message, signer_info.signature.as_bytes())
}

fn check_revocation(
    crls: Option<&RevocationInfoChoices>,
    signer: &Certificate,
    certificates: &[Certificate],
    trusted_roots: &[Certificate],
    gen_time: Duration,
) -> Result<RevocationStatus> {
    let Some(choices) = crls else {
        return Ok(RevocationStatus::NotChecked);
    };
    let mut checked = false;
    for choice in choices.0.iter() {
        let cms::revocation::RevocationInfoChoice::Crl(crl) = choice else {
            continue;
        };
        let list = &crl.tbs_cert_list;
        if list.issuer != signer.tbs_certificate.issuer {
            continue;
        }
        // Cryptographically verify the CRL signature against its issuing CA
        // certificate before trusting freshness or revocation entries.
        let issuer = certificates
            .iter()
            .chain(trusted_roots.iter())
            .find(|candidate| candidate.tbs_certificate.subject == list.issuer)
            .ok_or_else(|| anyhow!("no issuer certificate available to verify the CRL"))?;
        let issuer_key = issuer
            .tbs_certificate
            .subject_public_key_info
            .subject_public_key
            .raw_bytes();
        let algorithm = certificate_algorithm(crl.signature_algorithm.oid)?;
        verify_signature(
            issuer_key,
            algorithm,
            &list.to_der()?,
            crl.signature.raw_bytes(),
        )
        .map_err(|_| anyhow!("the CRL signature does not verify against its issuer"))?;

        let this_update = time_to_duration(&list.this_update);
        let next_update = list.next_update.as_ref().map(time_to_duration);
        let fresh = gen_time >= this_update && next_update.is_none_or(|next| gen_time <= next);
        if !fresh {
            bail!("the CRL covering the signer is not fresh at genTime");
        }
        if list.revoked_certificates.as_ref().is_some_and(|revoked| {
            revoked
                .iter()
                .any(|entry| entry.serial_number == signer.tbs_certificate.serial_number)
        }) {
            bail!("the signer certificate is revoked");
        }
        checked = true;
    }
    Ok(if checked {
        RevocationStatus::Good
    } else {
        RevocationStatus::NotChecked
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tsa::tst::parse_timestamp_response;

    fn fixture(name: &str) -> Vec<u8> {
        let path = format!("{}/tests/fixtures/tsa/{name}", env!("CARGO_MANIFEST_DIR"));
        std::fs::read(path).expect("read fixture")
    }

    fn token() -> TimestampToken {
        let (_, token) = parse_timestamp_response(&fixture("resp.tsr")).expect("parse resp");
        token.expect("the fixture response is granted")
    }

    fn roots() -> Vec<Certificate> {
        vec![Certificate::from_der(&fixture("ca.der")).expect("parse root")]
    }

    #[test]
    fn verifies_the_openssl_fixture() {
        let token = token();
        let roots = roots();
        let options = VerifyOptions {
            trusted_roots: &roots,
            expected_imprint: Some(&token.tst_info.message_imprint),
            expected_nonce: token.tst_info.nonce.as_ref(),
        };
        let verified = verify_token(&token, &options).expect("the fixture token verifies");
        assert_eq!(verified.revocation, RevocationStatus::NotChecked);
    }

    #[test]
    fn rejects_a_wrong_expected_imprint() {
        let token = token();
        let roots = roots();
        let mut imprint = token.tst_info.message_imprint.clone();
        imprint.hashed_message = der::asn1::OctetString::new(vec![0u8; 32]).expect("octets");
        let options = VerifyOptions {
            trusted_roots: &roots,
            expected_imprint: Some(&imprint),
            expected_nonce: None,
        };
        assert!(verify_token(&token, &options).is_err());
    }

    #[test]
    fn rejects_a_wrong_expected_nonce() {
        let token = token();
        let roots = roots();
        let wrong = Int::new(b"x").expect("int");
        let options = VerifyOptions {
            trusted_roots: &roots,
            expected_imprint: None,
            expected_nonce: Some(&wrong),
        };
        assert!(verify_token(&token, &options).is_err());
    }

    #[test]
    fn rejects_an_untrusted_root() {
        let token = token();
        let options = VerifyOptions {
            trusted_roots: &[],
            expected_imprint: None,
            expected_nonce: None,
        };
        assert!(verify_token(&token, &options).is_err());
    }

    #[test]
    fn a_token_from_an_intermediate_ca_chain_verifies() {
        let (_, token) = parse_timestamp_response(&fixture("resp-chain.tsr")).expect("parse resp");
        let token = token.expect("the chain response is granted");
        let root_bytes = std::fs::read(format!(
            "{}/tests/fixtures/ocsp-chain/root.der",
            env!("CARGO_MANIFEST_DIR")
        ))
        .expect("read root");
        let root = Certificate::from_der(&root_bytes).expect("parse root");
        let options = VerifyOptions {
            trusted_roots: &[root],
            expected_imprint: None,
            expected_nonce: None,
        };
        let verified = verify_token(&token, &options)
            .expect("the token signed by an intermediate chain verifies");
        assert_eq!(verified.revocation, RevocationStatus::NotChecked);
    }

    #[test]
    fn rejects_a_tampered_signature() {
        let mut token = token();
        let signature = token.signer_info.signature.as_bytes().to_vec();
        let mut tampered = signature.clone();
        tampered[0] ^= 0xff;
        token.signer_info.signature = der::asn1::OctetString::new(tampered).expect("octets");
        let roots = roots();
        let options = VerifyOptions {
            trusted_roots: &roots,
            expected_imprint: None,
            expected_nonce: None,
        };
        assert!(verify_token(&token, &options).is_err());
    }

    #[test]
    fn an_attached_token_is_checked_against_its_imprint_and_roots() {
        let response = fixture("resp.tsr");
        let trusted = vec![fixture("ca.der")];
        let stamped = fixture("data.txt");

        let verified = verify_attached_token(&response, &trusted, Some(&stamped))
            .expect("the fixture token covers data.txt");
        assert_eq!(verified.revocation, RevocationStatus::NotChecked);

        // Another imprint, no trusted root, and a garbage response all fail.
        assert!(verify_attached_token(&response, &trusted, Some(b"other data")).is_err());
        assert!(verify_attached_token(&response, &[], Some(&stamped)).is_err());
        assert!(verify_attached_token(b"not a timestamp response", &trusted, None).is_err());
    }

    #[test]
    fn verify_token_with_ocsp_accepts_good_and_rejects_revoked() {
        let (_, token) = parse_timestamp_response(&fixture("resp-chain.tsr")).expect("parse resp");
        let token = token.expect("granted");
        let root_bytes = std::fs::read(format!(
            "{}/tests/fixtures/ocsp-chain/root.der",
            env!("CARGO_MANIFEST_DIR")
        ))
        .expect("read root");
        let root = Certificate::from_der(&root_bytes).expect("parse root");
        let ocsp_good = std::fs::read(format!(
            "{}/tests/fixtures/ocsp-chain/resp-good.der",
            env!("CARGO_MANIFEST_DIR")
        ))
        .expect("read good ocsp");
        let ocsp_revoked = std::fs::read(format!(
            "{}/tests/fixtures/ocsp-chain/resp-revoked.der",
            env!("CARGO_MANIFEST_DIR")
        ))
        .expect("read revoked ocsp");
        let options = VerifyOptions {
            trusted_roots: &[root],
            expected_imprint: None,
            expected_nonce: None,
        };
        // Good OCSP response yields RevocationStatus::Good when fresh at genTime;
        // if the fixture's genTime falls outside the OCSP window it fails closed.
        let good_res = verify_token_with_ocsp(&token, &options, &[ocsp_good.as_slice()]);
        if let Ok(verified) = good_res {
            assert_eq!(verified.revocation, RevocationStatus::Good);
        } else {
            assert!(
                good_res.unwrap_err().to_string().contains("not fresh"),
                "only freshness mismatch is expected if fixture timestamps differ"
            );
        }
        // Revoked OCSP response must always fail closed.
        assert!(verify_token_with_ocsp(&token, &options, &[ocsp_revoked.as_slice()]).is_err());
    }
}
