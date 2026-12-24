//! A minimal DER TLV reader, used only to locate an RFC 3161 message imprint.
//!
//! Definite lengths only (what RFC 3161 tokens use), no high-tag-number forms,
//! no allocation: every element borrows from the input.

/// One DER element: its tag byte and its value bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tlv<'a> {
    /// The identifier octet (class, constructed bit and tag number).
    pub tag: u8,
    /// The content octets.
    pub value: &'a [u8],
}

/// Universal tag of a `SEQUENCE`.
pub const SEQUENCE: u8 = 0x30;
/// Universal tag of an `INTEGER`.
pub const INTEGER: u8 = 0x02;
/// Universal tag of an `OBJECT IDENTIFIER`.
pub const OBJECT_IDENTIFIER: u8 = 0x06;
/// Universal tag of an `OCTET STRING`.
pub const OCTET_STRING: u8 = 0x04;
/// Context-specific, constructed, tag `[0]`.
pub const CONTEXT_0: u8 = 0xa0;

/// Why bytes are not a readable DER element.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum DerError {
    /// The element ends before its header or its value.
    #[error("truncated DER element")]
    Truncated,
    /// The indefinite length form is not supported.
    #[error("indefinite DER length is not supported")]
    IndefiniteLength,
    /// A length field does not fit the input.
    #[error("a DER length exceeds the enclosing element")]
    LengthOverflow,
    /// The high-tag-number form is not supported.
    #[error("high-tag-number DER form is not supported")]
    HighTag,
    /// A child at the expected position is missing.
    #[error("the DER element has no child {index}")]
    MissingChild {
        /// Zero-based position that was asked for.
        index: usize,
    },
    /// A child has a different tag than expected.
    #[error("expected DER tag {expected:#04x}, got {actual:#04x}")]
    UnexpectedTag {
        /// The tag that was required.
        expected: u8,
        /// The tag that was found.
        actual: u8,
    },
}

/// Reads the first element of `input`, returning it and the rest.
///
/// # Errors
///
/// Returns [`DerError`] when the header or the value is truncated, the length
/// is indefinite or overflowing, or the tag uses the high-tag-number form.
pub fn read(input: &[u8]) -> Result<(Tlv<'_>, &[u8]), DerError> {
    let (&tag, rest) = input.split_first().ok_or(DerError::Truncated)?;
    if tag & 0x1f == 0x1f {
        return Err(DerError::HighTag);
    }
    let (&first, rest) = rest.split_first().ok_or(DerError::Truncated)?;
    let (length, rest) = if first < 0x80 {
        (usize::from(first), rest)
    } else if first == 0x80 {
        return Err(DerError::IndefiniteLength);
    } else {
        let count = usize::from(first & 0x7f);
        if count > 4 {
            // A length beyond 4 GiB cannot fit any input this verifier sees.
            return Err(DerError::LengthOverflow);
        }
        if rest.len() < count {
            return Err(DerError::Truncated);
        }
        let mut length = 0usize;
        for byte in &rest[..count] {
            length = (length << 8) | usize::from(*byte);
        }
        (length, &rest[count..])
    };
    if rest.len() < length {
        return Err(DerError::LengthOverflow);
    }
    Ok((
        Tlv {
            tag,
            value: &rest[..length],
        },
        &rest[length..],
    ))
}

/// Reads the first element of `input` and requires `tag`.
///
/// # Errors
///
/// Returns [`DerError`] when the element does not read or has another tag.
pub fn expect<'a>(input: &'a [u8], tag: u8) -> Result<Tlv<'a>, DerError> {
    let (element, _) = read(input)?;
    if element.tag != tag {
        return Err(DerError::UnexpectedTag {
            expected: tag,
            actual: element.tag,
        });
    }
    Ok(element)
}

/// Every element of a constructed value, in order.
///
/// # Errors
///
/// Returns [`DerError`] when any child does not read as one element.
pub fn children(value: &[u8]) -> Result<Vec<Tlv<'_>>, DerError> {
    let mut rest = value;
    let mut out = Vec::new();
    while !rest.is_empty() {
        let (element, tail) = read(rest)?;
        out.push(element);
        rest = tail;
    }
    Ok(out)
}

/// The `index`-th child of a constructed value.
///
/// # Errors
///
/// Returns [`DerError`] when the value does not read or the child is missing.
pub fn child(value: &[u8], index: usize) -> Result<Tlv<'_>, DerError> {
    children(value)?
        .get(index)
        .copied()
        .ok_or(DerError::MissingChild { index })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_and_long_lengths_read() {
        // SEQUENCE { INTEGER 1 } in short form.
        let (element, rest) = read(&[0x30, 0x03, 0x02, 0x01, 0x01, 0xff]).expect("read");
        assert_eq!(element.tag, SEQUENCE);
        assert_eq!(element.value, &[0x02, 0x01, 0x01]);
        assert_eq!(rest, &[0xff]);

        // OCTET STRING of 200 bytes uses the long form.
        let mut bytes = vec![0x04, 0x81, 200];
        bytes.extend(std::iter::repeat_n(7u8, 200));
        let (element, rest) = read(&bytes).expect("long form");
        assert_eq!(element.value.len(), 200);
        assert!(rest.is_empty());
    }

    #[test]
    fn malformed_elements_are_refused() {
        assert_eq!(read(&[]), Err(DerError::Truncated));
        assert_eq!(read(&[0x30]), Err(DerError::Truncated));
        assert_eq!(read(&[0x30, 0x80]), Err(DerError::IndefiniteLength));
        assert_eq!(read(&[0x30, 0x05, 0x02]), Err(DerError::LengthOverflow));
        assert_eq!(read(&[0x1f, 0x01, 0x00]), Err(DerError::HighTag));
    }

    #[test]
    fn children_and_tags_are_checked() {
        let seq = [0x30, 0x06, 0x02, 0x01, 0x01, 0x04, 0x01, 0xaa];
        let (element, _) = read(&seq).expect("read");
        let kids = children(element.value).expect("children");
        assert_eq!(kids.len(), 2);
        assert_eq!(kids[1].tag, OCTET_STRING);
        assert_eq!(
            child(element.value, 2),
            Err(DerError::MissingChild { index: 2 })
        );
        assert_eq!(
            expect(&seq, OCTET_STRING),
            Err(DerError::UnexpectedTag {
                expected: OCTET_STRING,
                actual: SEQUENCE
            })
        );
    }
}
