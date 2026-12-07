//! Zero-copy, iterative FSM JSON/document parser with generational handles (A1..A4, A6, A10, A14, B9, B11, C12).
//!
//! [`Document<'a>`] borrows `&'a [u8]` directly and stores [`Span`] byte offsets
//! instead of allocating `String`s or `Vec`s per node. Parsing uses an explicit
//! iterative state machine ([`FrameState`]) bounded by [`ToonLimits::max_depth`]
//! so adversarial nesting never overflows the call stack.

use std::cell::OnceCell;
use std::collections::HashMap;

use sha2::{Digest, Sha256};

use super::audit::fnv1a;
use super::error::ArbiterError;
use super::limits::ToonLimits;
use super::{exact_integer, Span};

/// Kind of a parsed [`Node`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeKind {
    /// JSON/document object `{ ... }`.
    Object,
    /// JSON/document array `[ ... ]`.
    Array,
    /// Quoted string value.
    String,
    /// Numeric literal (stored verbatim as a [`Span`]).
    Number,
    /// Boolean literal (`true` or `false`).
    Bool,
    /// `null` literal.
    Null,
}

/// A lazy-parsed number backed by a zero-copy [`Span`] (A6).
#[derive(Debug, Clone)]
pub struct NumberNode {
    /// Byte span of the verbatim number text.
    pub span: Span,
    cached: OnceCell<f64>,
}

impl NumberNode {
    /// Construct a [`NumberNode`] from a verbatim byte [`Span`].
    #[must_use]
    pub fn new(span: Span) -> Self {
        Self {
            span,
            cached: OnceCell::new(),
        }
    }

    /// Borrow the verbatim number text from `input`.
    #[must_use]
    pub fn as_str<'a>(&self, input: &'a str) -> &'a str {
        self.span.get(input)
    }

    /// Lazily parse as `f64`, caching the result in `OnceCell`.
    #[must_use]
    pub fn as_f64(&self, input: &str) -> f64 {
        *self
            .cached
            .get_or_init(|| self.as_str(input).parse::<f64>().unwrap_or(f64::NAN))
    }

    /// Parse as an exact `i128` without passing through `f64`.
    #[must_use]
    pub fn as_i128_exact(&self, input: &str) -> Option<i128> {
        exact_integer(self.as_str(input))
    }
}

/// A zero-copy node inside [`Document<'a>`] (A1, A6, B9).
#[derive(Debug, Clone)]
pub struct Node {
    /// Value kind.
    pub kind: NodeKind,
    /// Byte span of the value in the document buffer.
    pub span: Span,
    /// Byte span of the object key (without quotes), if this node is an object entry.
    pub key_span: Option<Span>,
    /// Index of the first child node (for objects/arrays).
    pub first_child: Option<u32>,
    /// Index of the next sibling node.
    pub next_sibling: Option<u32>,
    /// Number of direct children.
    pub child_count: u32,
    /// Non-cryptographic index hash of `key_span` (FNV-1a, A10).
    pub key_hash: u64,
    /// Boolean value (valid when `kind == NodeKind::Bool`).
    pub boolean: bool,
    /// Lazy-parsed `f64` cache (valid when `kind == NodeKind::Number`, A6).
    number_cached: OnceCell<f64>,
    /// Lazy-sorted `(key_hash, child_idx)` buckets for O(1)/O(log n) `find_key` (B9).
    buckets: OnceCell<Vec<(u64, u32)>>,
}

impl Node {
    fn new(kind: NodeKind, span: Span) -> Self {
        Self {
            kind,
            span,
            key_span: None,
            first_child: None,
            next_sibling: None,
            child_count: 0,
            key_hash: 0,
            boolean: false,
            number_cached: OnceCell::new(),
            buckets: OnceCell::new(),
        }
    }

    /// Lazily parse and cache `f64` for a [`NodeKind::Number`] node (A6).
    #[must_use]
    pub fn as_f64(&self, input: &str) -> Option<f64> {
        if self.kind != NodeKind::Number {
            return None;
        }
        Some(
            *self
                .number_cached
                .get_or_init(|| self.span.get(input).parse::<f64>().unwrap_or(f64::NAN)),
        )
    }

    /// Parse a [`NodeKind::Number`] node as an exact `i128` without `f64` (A6).
    #[must_use]
    pub fn as_i128_exact(&self, input: &str) -> Option<i128> {
        if self.kind != NodeKind::Number {
            return None;
        }
        exact_integer(self.span.get(input))
    }
}

/// Generational handle to a node in a [`Document<'a>`] (A3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NodeHandle {
    /// Generation of the document when this handle was created.
    pub doc_generation: u64,
    /// Node index inside `Document::nodes`.
    pub node: u32,
}

impl NodeHandle {
    /// Dereference the handle against `doc`, returning `None` if `doc` was reparsed (A3).
    #[must_use]
    pub fn deref<'a>(&self, doc: &'a Document<'a>) -> Option<&'a Node> {
        if self.doc_generation != doc.generation {
            return None;
        }
        doc.nodes.get(self.node as usize)
    }
}

/// Explicit 8-state parser FSM (A2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameState {
    /// Expecting first element or `]` in an array.
    ArrayFirst,
    /// Expecting a value after `,` in an array.
    ArrayNeedValue,
    /// Expecting `,` or `]` after a value in an array.
    ArrayAfterValue,
    /// Expecting first key or `}` in an object.
    ObjectFirst,
    /// Expecting a key after `,` in an object.
    ObjectNeedKey,
    /// Expecting `:` after a key in an object.
    ObjectNeedColon,
    /// Expecting a value after `:` in an object.
    ObjectNeedValue,
    /// Expecting `,` or `}` after a value in an object.
    ObjectAfterValue,
}

#[derive(Debug)]
struct Frame {
    node: u32,
    state: FrameState,
    pending_key: Option<Span>,
    pending_hash: u64,
    last_child: Option<u32>,
    seen_keys: HashMap<u64, Vec<Span>>,
}

/// Non-cryptographic index hash for object key buckets (FNV-1a 64-bit, A10).
#[inline]
#[must_use]
pub fn index_hash(key: &[u8]) -> u64 {
    fnv1a(key)
}

/// Cryptographic integrity hash of canonical bytes (SHA-256, A4, A10).
#[must_use]
pub fn content_hash_bytes(canonical: &[u8]) -> [u8; 32] {
    Sha256::digest(canonical).into()
}

/// Zero-copy parsed document borrowing `&'a [u8]` (A1, A2, A3, B9, B11, C12).
#[derive(Debug)]
pub struct Document<'a> {
    /// Borrowed raw UTF-8 input bytes.
    pub input: &'a [u8],
    /// Flat node arena.
    pub nodes: Vec<Node>,
    /// Root node index.
    pub root: Option<u32>,
    /// Monotonic generation counter incremented on [`Document::reparse`].
    pub generation: u64,
}

impl<'a> Document<'a> {
    /// Parse `input` iteratively under `limits` (A1, A2, A13, A14, D13).
    ///
    /// # Errors
    ///
    /// Returns [`ArbiterError`] on invalid UTF-8, empty input, depth/node/size
    /// limit violations, duplicate object keys, or malformed JSON syntax.
    pub fn parse(input: &'a [u8], limits: ToonLimits) -> Result<Self, ArbiterError> {
        Self::parse_with_generation(input, limits, 1)
    }

    /// Reparse with new input, incrementing `generation` and clearing all derived
    /// `OnceCell` caches by construction (C12).
    ///
    /// # Errors
    ///
    /// Returns [`ArbiterError`] if `new_input` fails validation or parsing.
    pub fn reparse(self, new_input: &'a [u8], limits: ToonLimits) -> Result<Self, ArbiterError> {
        Self::parse_with_generation(new_input, limits, self.generation.wrapping_add(1))
    }

    fn parse_with_generation(
        input: &'a [u8],
        limits: ToonLimits,
        generation: u64,
    ) -> Result<Self, ArbiterError> {
        let text = std::str::from_utf8(input).map_err(|err| ArbiterError::InvalidString {
            byte_offset: u32::try_from(err.valid_up_to()).unwrap_or(u32::MAX),
            detail: "invalid UTF-8".to_owned(),
        })?;

        if input.len() as u64 > limits.max_input_bytes {
            return Err(ArbiterError::BlockTooLarge {
                byte_offset: 0,
                size: input.len() as u64,
                max: limits.max_input_bytes,
            });
        }

        let mut parser = Parser::new(input, text, limits);
        parser.run()?;
        Ok(Self {
            input,
            nodes: parser.nodes,
            root: parser.root,
            generation,
        })
    }

    /// Borrow the input as `&str` (validated at parse time).
    #[must_use]
    pub fn as_str(&self) -> &'a str {
        // Validated in `parse_with_generation` via `std::str::from_utf8`.
        std::str::from_utf8(self.input).unwrap_or("")
    }

    /// Create a generational [`NodeHandle`] for `node` (A3).
    #[must_use]
    pub fn handle(&self, node: u32) -> Option<NodeHandle> {
        if (node as usize) < self.nodes.len() {
            Some(NodeHandle {
                doc_generation: self.generation,
                node,
            })
        } else {
            None
        }
    }

    /// Find `key` inside object `obj_idx`, lazily building and sorting the
    /// object's `(key_hash, child_idx)` buckets on first access (B9).
    #[must_use]
    pub fn find_key(&self, obj_idx: u32, key: &str) -> Option<u32> {
        let obj = self.nodes.get(obj_idx as usize)?;
        if obj.kind != NodeKind::Object {
            return None;
        }
        let text = self.as_str();
        let buckets = obj.buckets.get_or_init(|| {
            let mut entries = Vec::with_capacity(obj.child_count as usize);
            let mut cur = obj.first_child;
            while let Some(idx) = cur {
                if let Some(child) = self.nodes.get(idx as usize) {
                    entries.push((child.key_hash, idx));
                    cur = child.next_sibling;
                } else {
                    break;
                }
            }
            entries.sort_unstable_by_key(|&(h, _)| h);
            entries
        });

        let target = index_hash(key.as_bytes());
        let pos = buckets.partition_point(|&(h, _)| h < target);
        for &(h, idx) in buckets.get(pos..).unwrap_or(&[]) {
            if h != target {
                break;
            }
            if let Some(child) = self.nodes.get(idx as usize) {
                if let Some(kspan) = child.key_span {
                    if kspan.get(text) == key {
                        return Some(idx);
                    }
                }
            }
        }
        None
    }

    /// Serialize `node` canonically (keys sorted, no whitespace, verbatim numbers) (A4).
    #[must_use]
    pub fn serialize_canonical(&self, node: u32) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.input.len().min(4096));
        self.write_canonical(node, &mut out);
        out
    }

    fn write_canonical(&self, node_idx: u32, out: &mut Vec<u8>) {
        let Some(node) = self.nodes.get(node_idx as usize) else {
            return;
        };
        let text = self.as_str();
        match node.kind {
            NodeKind::Null => out.extend_from_slice(b"null"),
            NodeKind::Bool => out.extend_from_slice(if node.boolean { b"true" } else { b"false" }),
            NodeKind::Number => out.extend_from_slice(node.span.get(text).as_bytes()),
            NodeKind::String => {
                out.push(b'"');
                out.extend_from_slice(node.span.get(text).as_bytes());
                out.push(b'"');
            }
            NodeKind::Array => {
                out.push(b'[');
                let mut cur = node.first_child;
                let mut first = true;
                while let Some(idx) = cur {
                    if !first {
                        out.push(b',');
                    }
                    first = false;
                    self.write_canonical(idx, out);
                    cur = self.nodes.get(idx as usize).and_then(|n| n.next_sibling);
                }
                out.push(b']');
            }
            NodeKind::Object => {
                let mut children: Vec<(&str, u32)> = Vec::with_capacity(node.child_count as usize);
                let mut cur = node.first_child;
                while let Some(idx) = cur {
                    if let Some(child) = self.nodes.get(idx as usize) {
                        let key = child.key_span.map_or("", |s| s.get(text));
                        children.push((key, idx));
                        cur = child.next_sibling;
                    } else {
                        break;
                    }
                }
                children.sort_unstable_by(|a, b| a.0.cmp(b.0));
                out.push(b'{');
                for (i, (key, idx)) in children.into_iter().enumerate() {
                    if i > 0 {
                        out.push(b',');
                    }
                    out.push(b'"');
                    out.extend_from_slice(key.as_bytes());
                    out.extend_from_slice(b"\":");
                    self.write_canonical(idx, out);
                }
                out.push(b'}');
            }
        }
    }

    /// SHA-256 content hash of the canonical serialization (A4, A10).
    #[must_use]
    pub fn content_hash(&self) -> [u8; 32] {
        match self.root {
            Some(root) => content_hash_bytes(&self.serialize_canonical(root)),
            None => content_hash_bytes(b""),
        }
    }

    /// Flatten `root` into `(path, value)` entries for Prometheus/ledger/auditor (B11).
    #[must_use]
    pub fn to_flat_frame(&self, root: u32) -> FlatFrame {
        let mut entries = Vec::new();
        self.collect_flat(root, String::new(), &mut entries);
        FlatFrame { entries }
    }

    fn collect_flat(&self, node_idx: u32, prefix: String, out: &mut Vec<FlatEntry>) {
        let Some(node) = self.nodes.get(node_idx as usize) else {
            return;
        };
        let text = self.as_str();
        match node.kind {
            NodeKind::Null => out.push(FlatEntry {
                path: prefix,
                value: FlatValue::Null,
            }),
            NodeKind::Bool => out.push(FlatEntry {
                path: prefix,
                value: FlatValue::Bool(node.boolean),
            }),
            NodeKind::Number => {
                let val = if let Some(i) = node.as_i128_exact(text) {
                    if let Ok(i64_val) = i64::try_from(i) {
                        FlatValue::Int(i64_val)
                    } else {
                        FlatValue::Float(node.as_f64(text).unwrap_or(f64::NAN))
                    }
                } else {
                    FlatValue::Float(node.as_f64(text).unwrap_or(f64::NAN))
                };
                out.push(FlatEntry {
                    path: prefix,
                    value: val,
                });
            }
            NodeKind::String => out.push(FlatEntry {
                path: prefix,
                value: FlatValue::Str(node.span.get(text).to_owned()),
            }),
            NodeKind::Array => {
                let mut cur = node.first_child;
                let mut i = 0usize;
                while let Some(idx) = cur {
                    let child_path = format!("{prefix}[{i}]");
                    self.collect_flat(idx, child_path, out);
                    i += 1;
                    cur = self.nodes.get(idx as usize).and_then(|n| n.next_sibling);
                }
            }
            NodeKind::Object => {
                let mut cur = node.first_child;
                while let Some(idx) = cur {
                    if let Some(child) = self.nodes.get(idx as usize) {
                        let key = child.key_span.map_or("", |s| s.get(text));
                        let child_path = if prefix.is_empty() {
                            key.to_owned()
                        } else {
                            format!("{prefix}.{key}")
                        };
                        self.collect_flat(idx, child_path, out);
                        cur = child.next_sibling;
                    } else {
                        break;
                    }
                }
            }
        }
    }
}

/// Flat representation of a [`Document`] for non-TOON consumers (B11).
#[derive(Debug, Clone, PartialEq)]
pub struct FlatFrame {
    /// Flattened `(path, value)` entries.
    pub entries: Vec<FlatEntry>,
}

/// One flattened `(path, value)` entry in a [`FlatFrame`] (B11).
#[derive(Debug, Clone, PartialEq)]
pub struct FlatEntry {
    /// Dotted/indexed path (e.g. `"users[0].id"`).
    pub path: String,
    /// Scalar value.
    pub value: FlatValue,
}

/// Scalar value in a [`FlatFrame`] (B11).
#[derive(Debug, Clone, PartialEq)]
pub enum FlatValue {
    /// Signed 64-bit integer.
    Int(i64),
    /// IEEE-754 float.
    Float(f64),
    /// String value.
    Str(String),
    /// Boolean value.
    Bool(bool),
    /// Null value.
    Null,
}

struct Parser<'a> {
    bytes: &'a [u8],
    text: &'a str,
    pos: usize,
    limits: ToonLimits,
    stack: Vec<Frame>,
    nodes: Vec<Node>,
    root: Option<u32>,
}

impl<'a> Parser<'a> {
    fn new(bytes: &'a [u8], text: &'a str, limits: ToonLimits) -> Self {
        Self {
            bytes,
            text,
            pos: 0,
            limits,
            stack: Vec::with_capacity(limits.max_depth.min(64) as usize),
            nodes: Vec::with_capacity(16),
            root: None,
        }
    }

    fn skip_ws(&mut self) {
        while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
    }

    fn byte_off(&self) -> u32 {
        u32::try_from(self.pos).unwrap_or(u32::MAX)
    }

    fn push_node(&mut self, node: Node) -> Result<u32, ArbiterError> {
        if self.nodes.len() as u64 >= self.limits.max_nodes {
            return Err(ArbiterError::BlockTooLarge {
                byte_offset: self.byte_off(),
                size: self.nodes.len() as u64 + 1,
                max: self.limits.max_nodes,
            });
        }
        let idx = u32::try_from(self.nodes.len()).map_err(|_| ArbiterError::BlockTooLarge {
            byte_offset: self.byte_off(),
            size: self.nodes.len() as u64,
            max: self.limits.max_nodes,
        })?;
        self.nodes.push(node);
        Ok(idx)
    }

    fn attach_child(&mut self, child_idx: u32) -> Result<(), ArbiterError> {
        let Some(parent) = self.stack.last_mut() else {
            self.root = Some(child_idx);
            return Ok(());
        };
        if let Some(key_span) = parent.pending_key.take() {
            let key_str = key_span.get(self.text);
            let hash = parent.pending_hash;
            let bucket = parent.seen_keys.entry(hash).or_default();
            if bucket.iter().any(|s| s.get(self.text) == key_str) {
                return Err(ArbiterError::DuplicateKey {
                    key: key_str.to_owned(),
                    byte_offset: key_span.start,
                });
            }
            bucket.push(key_span);
            self.nodes[child_idx as usize].key_span = Some(key_span);
            self.nodes[child_idx as usize].key_hash = hash;
        }

        let parent_idx = parent.node as usize;
        if let Some(prev) = parent.last_child {
            self.nodes[prev as usize].next_sibling = Some(child_idx);
        } else {
            self.nodes[parent_idx].first_child = Some(child_idx);
        }
        parent.last_child = Some(child_idx);
        self.nodes[parent_idx].child_count += 1;
        Ok(())
    }

    fn push_container(&mut self, kind: NodeKind, state: FrameState) -> Result<(), ArbiterError> {
        if self.stack.len() as u32 >= self.limits.max_depth {
            return Err(ArbiterError::DepthLimit {
                byte_offset: self.byte_off(),
                max_depth: self.limits.max_depth,
            });
        }
        let start = self.byte_off();
        let idx = self.push_node(Node::new(kind, Span::new(start, 0)))?;
        self.attach_child(idx)?;
        self.pos += 1;
        self.stack.push(Frame {
            node: idx,
            state,
            pending_key: None,
            pending_hash: 0,
            last_child: None,
            seen_keys: HashMap::new(),
        });
        Ok(())
    }

    fn parse_string_span(&mut self) -> Result<Span, ArbiterError> {
        let quote_pos = self.pos;
        self.pos += 1; // skip opening '"'
        let content_start = self.pos;
        while self.pos < self.bytes.len() {
            match self.bytes[self.pos] {
                b'\\' => {
                    self.pos += 1;
                    if self.pos >= self.bytes.len() {
                        return Err(ArbiterError::InvalidString {
                            byte_offset: self.byte_off(),
                            detail: "unterminated escape".to_owned(),
                        });
                    }
                    self.pos += 1;
                }
                b'"' => {
                    let len = self.pos - content_start;
                    if len as u64 > self.limits.max_string_bytes {
                        return Err(ArbiterError::InvalidString {
                            byte_offset: u32::try_from(quote_pos).unwrap_or(u32::MAX),
                            detail: format!(
                                "string length {len} exceeds limit {}",
                                self.limits.max_string_bytes
                            ),
                        });
                    }
                    self.pos += 1; // skip closing '"'
                    return Ok(Span::new(
                        u32::try_from(content_start).unwrap_or(u32::MAX),
                        u32::try_from(len).unwrap_or(u32::MAX),
                    ));
                }
                b if b < 0x20 => {
                    return Err(ArbiterError::InvalidString {
                        byte_offset: self.byte_off(),
                        detail: "unescaped control character in string".to_owned(),
                    });
                }
                _ => self.pos += 1,
            }
        }
        Err(ArbiterError::InvalidString {
            byte_offset: u32::try_from(quote_pos).unwrap_or(u32::MAX),
            detail: "unterminated string".to_owned(),
        })
    }

    fn parse_scalar_value(&mut self) -> Result<u32, ArbiterError> {
        let start = self.pos;
        match self.bytes[self.pos] {
            b'"' => {
                let span = self.parse_string_span()?;
                self.push_node(Node::new(NodeKind::String, span))
            }
            b't' if self.bytes[self.pos..].starts_with(b"true") => {
                self.pos += 4;
                let mut n = Node::new(NodeKind::Bool, Span::new(start as u32, 4));
                n.boolean = true;
                self.push_node(n)
            }
            b'f' if self.bytes[self.pos..].starts_with(b"false") => {
                self.pos += 5;
                self.push_node(Node::new(NodeKind::Bool, Span::new(start as u32, 5)))
            }
            b'n' if self.bytes[self.pos..].starts_with(b"null") => {
                self.pos += 4;
                self.push_node(Node::new(NodeKind::Null, Span::new(start as u32, 4)))
            }
            b'-' | b'0'..=b'9' => {
                while self.pos < self.bytes.len() {
                    let b = self.bytes[self.pos];
                    if b.is_ascii_digit() || matches!(b, b'-' | b'+' | b'.' | b'e' | b'E') {
                        self.pos += 1;
                    } else {
                        break;
                    }
                }
                let span = Span::new(start as u32, (self.pos - start) as u32);
                if span.get(self.text).parse::<f64>().is_err() {
                    return Err(ArbiterError::InvalidString {
                        byte_offset: start as u32,
                        detail: "invalid number".to_owned(),
                    });
                }
                self.push_node(Node::new(NodeKind::Number, span))
            }
            other => Err(ArbiterError::InvalidString {
                byte_offset: self.byte_off(),
                detail: format!("unexpected byte 0x{other:02x}"),
            }),
        }
    }

    fn run(&mut self) -> Result<(), ArbiterError> {
        self.skip_ws();
        if self.pos >= self.bytes.len() {
            return Err(ArbiterError::EmptyBlock { byte_offset: 0 });
        }

        // Parse root value (either container or scalar).
        match self.bytes[self.pos] {
            b'{' => self.push_container(NodeKind::Object, FrameState::ObjectFirst)?,
            b'[' => self.push_container(NodeKind::Array, FrameState::ArrayFirst)?,
            _ => {
                let idx = self.parse_scalar_value()?;
                self.root = Some(idx);
                self.skip_ws();
                if self.pos < self.bytes.len() {
                    return Err(ArbiterError::InvalidString {
                        byte_offset: self.byte_off(),
                        detail: "trailing bytes after root value".to_owned(),
                    });
                }
                return Ok(());
            }
        }

        while let Some(state) = self.stack.last().map(|f| f.state) {
            self.skip_ws();
            if self.pos >= self.bytes.len() {
                return Err(ArbiterError::InvalidString {
                    byte_offset: self.byte_off(),
                    detail: "unexpected end of input".to_owned(),
                });
            }
            let b = self.bytes[self.pos];
            match state {
                FrameState::ArrayFirst | FrameState::ArrayNeedValue => {
                    if b == b']' && state == FrameState::ArrayFirst {
                        self.close_container(b']')?;
                        continue;
                    }
                    if b == b'{' {
                        if let Some(top) = self.stack.last_mut() {
                            top.state = FrameState::ArrayAfterValue;
                        }
                        self.push_container(NodeKind::Object, FrameState::ObjectFirst)?;
                    } else if b == b'[' {
                        if let Some(top) = self.stack.last_mut() {
                            top.state = FrameState::ArrayAfterValue;
                        }
                        self.push_container(NodeKind::Array, FrameState::ArrayFirst)?;
                    } else {
                        let idx = self.parse_scalar_value()?;
                        self.attach_child(idx)?;
                        if let Some(top) = self.stack.last_mut() {
                            top.state = FrameState::ArrayAfterValue;
                        }
                    }
                }
                FrameState::ArrayAfterValue => match b {
                    b',' => {
                        self.pos += 1;
                        if let Some(top) = self.stack.last_mut() {
                            top.state = FrameState::ArrayNeedValue;
                        }
                    }
                    b']' => self.close_container(b']')?,
                    _ => {
                        return Err(ArbiterError::InvalidString {
                            byte_offset: self.byte_off(),
                            detail: "expected ',' or ']' in array".to_owned(),
                        });
                    }
                },
                FrameState::ObjectFirst | FrameState::ObjectNeedKey => {
                    if b == b'}' && state == FrameState::ObjectFirst {
                        self.close_container(b'}')?;
                        continue;
                    }
                    if b != b'"' {
                        return Err(ArbiterError::InvalidString {
                            byte_offset: self.byte_off(),
                            detail: "expected object key string".to_owned(),
                        });
                    }
                    let key_span = self.parse_string_span()?;
                    let hash = index_hash(key_span.get(self.text).as_bytes());
                    if let Some(top) = self.stack.last_mut() {
                        top.pending_key = Some(key_span);
                        top.pending_hash = hash;
                        top.state = FrameState::ObjectNeedColon;
                    }
                }
                FrameState::ObjectNeedColon => {
                    if b != b':' {
                        return Err(ArbiterError::InvalidString {
                            byte_offset: self.byte_off(),
                            detail: "expected ':' after object key".to_owned(),
                        });
                    }
                    self.pos += 1;
                    if let Some(top) = self.stack.last_mut() {
                        top.state = FrameState::ObjectNeedValue;
                    }
                }
                FrameState::ObjectNeedValue => {
                    if b == b'{' {
                        if let Some(top) = self.stack.last_mut() {
                            top.state = FrameState::ObjectAfterValue;
                        }
                        self.push_container(NodeKind::Object, FrameState::ObjectFirst)?;
                    } else if b == b'[' {
                        if let Some(top) = self.stack.last_mut() {
                            top.state = FrameState::ObjectAfterValue;
                        }
                        self.push_container(NodeKind::Array, FrameState::ArrayFirst)?;
                    } else {
                        let idx = self.parse_scalar_value()?;
                        self.attach_child(idx)?;
                        if let Some(top) = self.stack.last_mut() {
                            top.state = FrameState::ObjectAfterValue;
                        }
                    }
                }
                FrameState::ObjectAfterValue => match b {
                    b',' => {
                        self.pos += 1;
                        if let Some(top) = self.stack.last_mut() {
                            top.state = FrameState::ObjectNeedKey;
                        }
                    }
                    b'}' => self.close_container(b'}')?,
                    _ => {
                        return Err(ArbiterError::InvalidString {
                            byte_offset: self.byte_off(),
                            detail: "expected ',' or '}' in object".to_owned(),
                        });
                    }
                },
            }
        }

        self.skip_ws();
        if self.pos < self.bytes.len() {
            return Err(ArbiterError::InvalidString {
                byte_offset: self.byte_off(),
                detail: "trailing bytes after root container".to_owned(),
            });
        }
        Ok(())
    }

    fn close_container(&mut self, _expected: u8) -> Result<(), ArbiterError> {
        self.pos += 1;
        let frame = self.stack.pop().ok_or(ArbiterError::InvalidString {
            byte_offset: self.byte_off(),
            detail: "unbalanced container".to_owned(),
        })?;
        let end = self.byte_off();
        let node = &mut self.nodes[frame.node as usize];
        node.span.len = end.saturating_sub(node.span.start);
        Ok(())
    }
}
