//! RFC 3161 message-imprint extraction from a `TimeStampResp`.
//!
//! What this module establishes: the token embedded in a timestamp response is
//! a CMS `SignedData` whose encapsulated content is a `TSTInfo`, and the
//! `TSTInfo` carries a `messageImprint` (digest algorithm and digest). It
//! establishes nothing about the token's signature or certificate chain:
//! verifying those needs the X.509 stack that lives in `nexus-gateway`, and
//! the caller must not present a matching imprint as a trusted timestamp.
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

use crate::der::{self, DerError, Tlv};

/// The DER content octets of the SHA-256 object identifier
/// (`2.16.840.1.101.3.4.2.1`), the only digest this verifier knows.
pub const OID_SHA256: [u8; 9] = [0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x02, 0x01];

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
