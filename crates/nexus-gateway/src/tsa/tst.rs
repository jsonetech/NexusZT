//! Parsing of RFC 3161 `TimeStampResp` tokens.
//!
//! The token is CMS `SignedData` whose encapsulated content is a DER
//! `TSTInfo`. This module extracts that content and the certificates the
//! token carries; it does not verify signatures (that needs RSA/ECDSA
//! verification, added separately) and it never trusts the TSA's own claims
//! about time or status without the caller checking them.

use anyhow::{anyhow, Result};
use cms::cert::CertificateChoices;
use cms::content_info::ContentInfo;
use cms::signed_data::{SignedData, SignerInfo};
use der::asn1::{Any, GeneralizedTime, Int, ObjectIdentifier, OctetString};
use der::{Decode, Encode, Sequence};
use spki::AlgorithmIdentifierOwned;
use x509_cert::Certificate;

/// RFC 3161 `MessageImprint`: the digest a TSA stamped.
#[derive(Clone, Debug, Sequence)]
pub struct MessageImprint {
    /// Digest algorithm the TSA applied.
    pub hash_algorithm: AlgorithmIdentifierOwned,
    /// The digest value itself.
    pub hashed_message: OctetString,
}

/// RFC 3161 `Accuracy`.
#[derive(Clone, Debug, Sequence)]
pub struct Accuracy {
    /// Seconds of accuracy.
    #[asn1(optional = "true")]
    pub seconds: Option<u32>,
    /// Milliseconds of accuracy.
    #[asn1(context_specific = "0", tag_mode = "IMPLICIT", optional = "true")]
    pub millis: Option<u16>,
    /// Microseconds of accuracy.
    #[asn1(context_specific = "1", tag_mode = "IMPLICIT", optional = "true")]
    pub micros: Option<u16>,
}

/// The RFC 3161 `TSTInfo` the TSA signed.
#[derive(Clone, Debug, Sequence)]
pub struct TstInfo {
    /// Structure version; RFC 3161 defines only 1.
    pub version: u32,
    /// TSA policy under which the token was issued.
    pub policy: ObjectIdentifier,
    /// The digest that was timestamped.
    pub message_imprint: MessageImprint,
    /// Unique serial number per TSA.
    pub serial_number: Int,
    /// Time at which the TSA claims to have stamped.
    pub gen_time: GeneralizedTime,
    /// Accuracy the TSA claims.
    #[asn1(optional = "true")]
    pub accuracy: Option<Accuracy>,
    /// Whether the TSA returns tokens in order.
    #[asn1(default = "Default::default")]
    pub ordering: bool,
    /// Nonce echoed from the request.
    #[asn1(optional = "true")]
    pub nonce: Option<Int>,
    /// TSA name.
    #[asn1(context_specific = "0", tag_mode = "EXPLICIT", optional = "true")]
    pub tsa: Option<Any>,
    /// Extensions.
    #[asn1(context_specific = "1", tag_mode = "IMPLICIT", optional = "true")]
    pub extensions: Option<Any>,
}

/// RFC 3161 `TimeStampReq`, the client query.
#[derive(Clone, Debug, Sequence)]
pub struct TimeStampReq {
    /// Structure version; RFC 3161 defines only 1.
    pub version: u32,
    /// The digest to stamp.
    pub message_imprint: MessageImprint,
    /// Policy the client asks for.
    #[asn1(optional = "true")]
    pub req_policy: Option<ObjectIdentifier>,
    /// Nonce that must round-trip in the token.
    #[asn1(optional = "true")]
    pub nonce: Option<Int>,
    /// Whether the client wants the TSA certificate in the token.
    #[asn1(default = "Default::default")]
    pub cert_req: bool,
    /// Request extensions.
    #[asn1(context_specific = "0", tag_mode = "IMPLICIT", optional = "true")]
    pub extensions: Option<Any>,
}

/// RFC 3161 `PKIStatusInfo`.
#[derive(Clone, Debug, Sequence)]
pub struct PkiStatusInfo {
    /// 0 granted, 1 grantedWithMods, 2 rejection, 3 waiting, 4 revocationWarning, 5 revocationNotification.
    pub status: u32,
    /// Human-readable status text.
    #[asn1(optional = "true")]
    pub status_string: Option<Any>,
    /// Failure details.
    #[asn1(optional = "true")]
    pub fail_info: Option<Any>,
}

/// RFC 3161 `TimeStampResp`.
#[derive(Clone, Debug, Sequence)]
pub struct TimeStampResp {
    /// Status of the request.
    pub status: PkiStatusInfo,
    /// The token, present only when the status grants one.
    #[asn1(optional = "true")]
    pub time_stamp_token: Option<ContentInfo>,
}

/// The parts of a timestamp token this crate can inspect without verifying it.
#[derive(Clone, Debug)]
pub struct TimestampToken {
    /// The signed content.
    pub tst_info: TstInfo,
    /// DER of the encapsulated `TSTInfo`, the bytes the signer's message digest covers.
    pub econtent: Vec<u8>,
    /// Content type declared for the encapsulated content (`id-ct-TSTInfo`).
    pub econtent_type: ObjectIdentifier,
    /// The (first) signer's information.
    pub signer_info: SignerInfo,
    /// Certificates embedded in the token ([0] CertificateSet).
    pub certificates: Vec<Certificate>,
    /// Revocation information embedded in the token ([1] RevocationInfoChoices).
    pub crls: Option<cms::revocation::RevocationInfoChoices>,
}

/// Parse a DER `TimeStampResp` into its PKI status and, when granted, the token.
pub fn parse_timestamp_response(bytes: &[u8]) -> Result<(u32, Option<TimestampToken>)> {
    let (status, token, _) = parse_timestamp_response_with_token_der(bytes)?;
    Ok((status, token))
}

/// Like [`parse_timestamp_response`], also returning the DER of the granted
/// token: the bytes a caller attaches to whatever it timestamped.
pub fn parse_timestamp_response_with_token_der(
    bytes: &[u8],
) -> Result<(u32, Option<TimestampToken>, Option<Vec<u8>>)> {
    let response = TimeStampResp::from_der(bytes)?;
    let (token, token_der) = match &response.time_stamp_token {
        Some(content_info) => (
            Some(parse_token(content_info)?),
            Some(content_info.to_der()?),
        ),
        None => (None, None),
    };
    Ok((response.status.status, token, token_der))
}

/// Parse a CMS `ContentInfo` carrying a `TSTInfo` into its parts.
pub fn parse_token(content_info: &ContentInfo) -> Result<TimestampToken> {
    let signed_data: SignedData = content_info.content.decode_as()?;
    let econtent_type = signed_data.encap_content_info.econtent_type;
    let econtent = signed_data
        .encap_content_info
        .econtent
        .as_ref()
        .ok_or_else(|| anyhow!("timestamp token has no encapsulated content"))?;
    let octets: OctetString = econtent.decode_as()?;
    let tst_info = TstInfo::from_der(octets.as_bytes())?;
    let signer_info = signed_data
        .signer_infos
        .0
        .as_slice()
        .first()
        .cloned()
        .ok_or_else(|| anyhow!("timestamp token has no signer"))?;
    let mut certificates = Vec::new();
    if let Some(set) = &signed_data.certificates {
        for choice in set.0.iter() {
            if let CertificateChoices::Certificate(certificate) = choice {
                certificates.push(certificate.clone());
            }
        }
    }
    Ok(TimestampToken {
        tst_info,
        econtent: octets.as_bytes().to_vec(),
        econtent_type,
        signer_info,
        certificates,
        crls: signed_data.crls.clone(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use sha2::{Digest, Sha256};

    fn fixture(name: &str) -> Vec<u8> {
        let path = format!("{}/tests/fixtures/tsa/{name}", env!("CARGO_MANIFEST_DIR"));
        std::fs::read(path).expect("read fixture")
    }

    #[test]
    fn parses_the_granted_openssl_token() {
        let (status, token) = parse_timestamp_response(&fixture("resp.tsr")).expect("parse resp");
        assert_eq!(status, 0, "the fixture TSA grants the request");
        let token = token.expect("granted response carries a token");
        assert_eq!(token.tst_info.version, 1);
        assert_eq!(token.tst_info.policy.to_string(), "1.2.3.4.1");
    }

    #[test]
    fn message_imprint_covers_the_requested_data() {
        let (_, token) = parse_timestamp_response(&fixture("resp.tsr")).expect("parse resp");
        let imprint = token.expect("token").tst_info.message_imprint;
        assert_eq!(
            imprint.hash_algorithm.oid.to_string(),
            "2.16.840.1.101.3.4.2.1",
            "the fixture stamps with SHA-256"
        );
        let expected = Sha256::digest(fixture("data.txt"));
        assert_eq!(imprint.hashed_message.as_bytes(), &expected[..]);
    }

    #[test]
    fn nonce_round_trips_from_the_query() {
        let request = TimeStampReq::from_der(&fixture("req.tsq")).expect("parse query");
        let (_, token) = parse_timestamp_response(&fixture("resp.tsr")).expect("parse resp");
        let nonce = token.expect("token").tst_info.nonce;
        assert!(request.nonce.is_some(), "the fixture query carries a nonce");
        assert_eq!(nonce, request.nonce);
    }

    #[test]
    fn token_embeds_the_signer_and_its_issuer() {
        let (_, token) = parse_timestamp_response(&fixture("resp.tsr")).expect("parse resp");
        let certificates = token.expect("token").certificates;
        assert_eq!(certificates.len(), 2, "leaf plus root are embedded");
    }
}
