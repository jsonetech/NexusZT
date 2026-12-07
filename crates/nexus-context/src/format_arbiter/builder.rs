//! FSM-enforced TOON/JSON builder with LIFO arena, fragment validation, and
//! compile-time configuration assertions (A5, A9, A11, A12).

use super::audit::fnv1a;
use super::document::Document;
use super::error::ArbiterError;
use super::limits::ToonLimits;
use super::DEFAULT_THRESHOLD;

// A12: Compile-time assertions on static profile and threshold invariants.
const _: () = assert!(ToonLimits::agent().max_depth >= 1 && ToonLimits::agent().max_depth <= 256);
const _: () = assert!(ToonLimits::desk().max_depth >= 1 && ToonLimits::desk().max_depth <= 256);
const _: () = assert!(ToonLimits::batch().max_depth >= 1 && ToonLimits::batch().max_depth <= 256);
const _: () = assert!(ToonLimits::agent().max_string_bytes >= 1);
const _: () = assert!(ToonLimits::agent().max_nodes >= 1);
const _: () = assert!(DEFAULT_THRESHOLD >= 0.0 && DEFAULT_THRESHOLD <= 1.0);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ContainerKind {
    Object,
    Array,
}

#[derive(Debug, Clone, Copy)]
struct BuilderFrame {
    kind: ContainerKind,
    key_base: usize,
    bucket_base: usize,
    count: u32,
    declared_len: Option<u32>,
    pending_key: bool,
}

/// State-machine builder that prevents malformed output and enforces declared
/// array lengths on close (A5, A11).
#[derive(Debug)]
pub struct ToonBuilder {
    out: Vec<u8>,
    stack: Vec<BuilderFrame>,
    /// LIFO arena of object keys (truncated on `end_object`, A11).
    keys: Vec<String>,
    /// LIFO arena of key hashes (truncated on `end_object`, A11).
    buckets: Vec<u64>,
    max_depth: u32,
}

impl Default for ToonBuilder {
    fn default() -> Self {
        Self::new(ToonLimits::desk().max_depth)
    }
}

impl ToonBuilder {
    /// Create a new builder bounded by `max_depth`.
    #[must_use]
    pub fn new(max_depth: u32) -> Self {
        Self {
            out: Vec::with_capacity(256),
            stack: Vec::with_capacity(16),
            keys: Vec::new(),
            buckets: Vec::new(),
            max_depth: max_depth.max(1),
        }
    }

    fn prepare_value_slot(&mut self) -> Result<(), ArbiterError> {
        let off = u32::try_from(self.out.len()).unwrap_or(u32::MAX);
        if let Some(top) = self.stack.last_mut() {
            match top.kind {
                ContainerKind::Object => {
                    if !top.pending_key {
                        return Err(ArbiterError::InvalidString {
                            byte_offset: off,
                            detail: "value written in object without pending key".to_owned(),
                        });
                    }
                    top.pending_key = false;
                }
                ContainerKind::Array => {
                    if top.count > 0 {
                        self.out.push(b',');
                    }
                }
            }
            top.count += 1;
        }
        Ok(())
    }

    /// Begin an object container `{` (A5, A11).
    ///
    /// # Errors
    ///
    /// Returns [`ArbiterError::DepthLimit`] if nesting exceeds `max_depth` or
    /// [`ArbiterError::InvalidString`] if an object has no pending key.
    pub fn begin_object(&mut self) -> Result<&mut Self, ArbiterError> {
        if self.stack.len() as u32 >= self.max_depth {
            return Err(ArbiterError::DepthLimit {
                byte_offset: u32::try_from(self.out.len()).unwrap_or(u32::MAX),
                max_depth: self.max_depth,
            });
        }
        self.prepare_value_slot()?;
        self.out.push(b'{');
        self.stack.push(BuilderFrame {
            kind: ContainerKind::Object,
            key_base: self.keys.len(),
            bucket_base: self.buckets.len(),
            count: 0,
            declared_len: None,
            pending_key: false,
        });
        Ok(self)
    }

    /// Begin an array container `[` with an optional `declared_len` invariant (A5).
    ///
    /// When `declared_len` is `Some(n)`, [`ToonBuilder::end_array`] verifies
    /// that exactly `n` elements were emitted and returns
    /// [`ArbiterError::LengthMismatch`] otherwise.
    ///
    /// # Errors
    ///
    /// Returns [`ArbiterError::DepthLimit`] or [`ArbiterError::InvalidString`].
    pub fn begin_array(&mut self, declared_len: Option<u32>) -> Result<&mut Self, ArbiterError> {
        if self.stack.len() as u32 >= self.max_depth {
            return Err(ArbiterError::DepthLimit {
                byte_offset: u32::try_from(self.out.len()).unwrap_or(u32::MAX),
                max_depth: self.max_depth,
            });
        }
        self.prepare_value_slot()?;
        self.out.push(b'[');
        self.stack.push(BuilderFrame {
            kind: ContainerKind::Array,
            key_base: self.keys.len(),
            bucket_base: self.buckets.len(),
            count: 0,
            declared_len,
            pending_key: false,
        });
        Ok(self)
    }

    /// Emit an object key, rejecting duplicates in the current object's LIFO
    /// arena and rejecting a second key when one is already pending (A5, A11).
    ///
    /// # Errors
    ///
    /// Returns [`ArbiterError::DuplicateKey`] or [`ArbiterError::InvalidString`].
    pub fn key(&mut self, key: &str) -> Result<&mut Self, ArbiterError> {
        let off = u32::try_from(self.out.len()).unwrap_or(u32::MAX);
        let Some(top) = self.stack.last_mut() else {
            return Err(ArbiterError::InvalidString {
                byte_offset: off,
                detail: "key emitted outside object".to_owned(),
            });
        };
        if top.kind != ContainerKind::Object {
            return Err(ArbiterError::InvalidString {
                byte_offset: off,
                detail: "key emitted inside array".to_owned(),
            });
        }
        if top.pending_key {
            return Err(ArbiterError::InvalidString {
                byte_offset: off,
                detail: "dangling key already pending".to_owned(),
            });
        }

        let hash = fnv1a(key.as_bytes());
        for (i, &h) in self.buckets[top.bucket_base..].iter().enumerate() {
            if h == hash && self.keys[top.key_base + i] == key {
                return Err(ArbiterError::DuplicateKey {
                    key: key.to_owned(),
                    byte_offset: off,
                });
            }
        }
        self.buckets.push(hash);
        self.keys.push(key.to_owned());

        if top.count > 0 {
            self.out.push(b',');
        }
        let escaped = serde_json::to_string(key).unwrap_or_else(|_| format!("\"{key}\""));
        self.out.extend_from_slice(escaped.as_bytes());
        self.out.push(b':');
        top.pending_key = true;
        Ok(self)
    }

    /// Emit a string scalar value (A5).
    ///
    /// # Errors
    ///
    /// Returns [`ArbiterError::InvalidString`] if the builder state rejects a value.
    pub fn str_val(&mut self, value: &str) -> Result<&mut Self, ArbiterError> {
        self.prepare_value_slot()?;
        let escaped = serde_json::to_string(value).unwrap_or_else(|_| format!("\"{value}\""));
        self.out.extend_from_slice(escaped.as_bytes());
        Ok(self)
    }

    /// Emit an integer scalar value (A5).
    ///
    /// # Errors
    ///
    /// Returns [`ArbiterError::InvalidString`] if the builder state rejects a value.
    pub fn i64_val(&mut self, value: i64) -> Result<&mut Self, ArbiterError> {
        self.prepare_value_slot()?;
        self.out.extend_from_slice(value.to_string().as_bytes());
        Ok(self)
    }

    /// Close the current object and truncate the LIFO key/bucket arenas (A5, A11).
    ///
    /// # Errors
    ///
    /// Returns [`ArbiterError::InvalidString`] if a key is still pending or no
    /// object is open.
    pub fn end_object(&mut self) -> Result<&mut Self, ArbiterError> {
        let off = u32::try_from(self.out.len()).unwrap_or(u32::MAX);
        let frame = self
            .stack
            .pop()
            .ok_or_else(|| ArbiterError::InvalidString {
                byte_offset: off,
                detail: "end_object with empty stack".to_owned(),
            })?;
        if frame.kind != ContainerKind::Object {
            return Err(ArbiterError::InvalidString {
                byte_offset: off,
                detail: "end_object called inside array".to_owned(),
            });
        }
        if frame.pending_key {
            return Err(ArbiterError::InvalidString {
                byte_offset: off,
                detail: "end_object with dangling key".to_owned(),
            });
        }
        // LIFO arena reclaim (A11).
        self.keys.truncate(frame.key_base);
        self.buckets.truncate(frame.bucket_base);
        self.out.push(b'}');
        Ok(self)
    }

    /// Close the current array, enforcing `declared_len` if provided (A5).
    ///
    /// # Errors
    ///
    /// Returns [`ArbiterError::LengthMismatch`] when `declared_len != Some(count)`.
    pub fn end_array(&mut self) -> Result<&mut Self, ArbiterError> {
        let off = u32::try_from(self.out.len()).unwrap_or(u32::MAX);
        let frame = self
            .stack
            .pop()
            .ok_or_else(|| ArbiterError::InvalidString {
                byte_offset: off,
                detail: "end_array with empty stack".to_owned(),
            })?;
        if frame.kind != ContainerKind::Array {
            return Err(ArbiterError::InvalidString {
                byte_offset: off,
                detail: "end_array called inside object".to_owned(),
            });
        }
        if let Some(expected) = frame.declared_len {
            if frame.count != expected {
                return Err(ArbiterError::LengthMismatch {
                    byte_offset: off,
                    expected: u64::from(expected),
                    actual: u64::from(frame.count),
                });
            }
        }
        self.out.push(b']');
        Ok(self)
    }

    /// Finish building and return the UTF-8 bytes, rejecting unclosed containers.
    ///
    /// # Errors
    ///
    /// Returns [`ArbiterError::InvalidString`] if any container remains open.
    pub fn finish(self) -> Result<Vec<u8>, ArbiterError> {
        if !self.stack.is_empty() {
            return Err(ArbiterError::InvalidString {
                byte_offset: u32::try_from(self.out.len()).unwrap_or(u32::MAX),
                detail: "unclosed containers in builder".to_owned(),
            });
        }
        Ok(self.out)
    }
}

/// Validated single-document fragment (A9).
///
/// The private inner [`Document`] guarantees that a [`ToonFragment`] can only
/// be constructed from valid, limit-checked bytes.
#[derive(Debug)]
pub struct ToonFragment<'a>(Document<'a>);

impl<'a> ToonFragment<'a> {
    /// Parse and validate a single document fragment under `limits` (A9).
    ///
    /// # Errors
    ///
    /// Returns [`ArbiterError`] if the fragment is empty, invalid UTF-8, or
    /// violates `limits`.
    pub fn parse(input: &'a [u8], limits: ToonLimits) -> Result<Self, ArbiterError> {
        let doc = Document::parse(input, limits)?;
        Ok(Self(doc))
    }

    /// Borrow the underlying [`Document`].
    #[must_use]
    pub fn document(&self) -> &Document<'a> {
        &self.0
    }

    /// Render the validated fragment as canonical compact JSON (A9).
    #[must_use]
    pub fn to_json(&self) -> String {
        match self.0.root {
            Some(root) => String::from_utf8(self.0.serialize_canonical(root)).unwrap_or_default(),
            None => String::new(),
        }
    }
}
