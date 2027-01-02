//! Writes a ZeroTrust `verify-d2` compatible checkpoint bundle.
//!
//! File names and policy/key conventions are learned from a committed seed
//! that `verify-d2` accepts with exit 0. Unknown schemas are rejected rather
//! than invented.

use crate::{
    journal::Entry,
    merkle,
    note::{self, NoteLayout, SigLine},
    ExportError,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BundleSchema {
    pub learned_from: PathBuf,
    pub note_file: String,
    pub keys_dir: String,
    pub policy_file: String,
    pub extra_files: Vec<String>,
}

impl BundleSchema {
    /// Learns the file layout from a seed directory that `verify-d2` accepts.
    pub fn learn(seed: &Path) -> Result<Self, ExportError> {
        let mut note_file = None;
        let mut keys_dir = None;
        let mut policy_file = None;
        let mut extra = Vec::new();
        for e in std::fs::read_dir(seed).map_err(|x| ExportError::SchemaUnknown(x.to_string()))? {
            let e = e.map_err(|x| ExportError::SchemaUnknown(x.to_string()))?;
            let n = e.file_name().to_string_lossy().to_string();
            let ft = e
                .file_type()
                .map_err(|x| ExportError::SchemaUnknown(x.to_string()))?;
            if ft.is_dir() && n.to_lowercase().contains("key") {
                keys_dir = Some(n);
            } else if ft.is_file() && (n.ends_with(".note") || n.contains("checkpoint")) {
                note_file = Some(n);
            } else if ft.is_file() && n.to_lowercase().contains("polic") {
                policy_file = Some(n);
            } else if ft.is_file() {
                extra.push(n);
            }
        }
        Ok(Self {
            learned_from: seed.to_path_buf(),
            note_file: note_file
                .ok_or_else(|| ExportError::SchemaUnknown("no note in seed".into()))?,
            keys_dir: keys_dir
                .ok_or_else(|| ExportError::SchemaUnknown("no keys directory in seed".into()))?,
            policy_file: policy_file
                .ok_or_else(|| ExportError::SchemaUnknown("no policy in seed".into()))?,
            extra_files: extra,
        })
    }
}

/// Optional signed receipt and RFC 9162 inclusion proof artifacts. The caller
/// signs the receipt with its own key; this crate never generates key material.
#[derive(Clone, Debug)]
pub struct ReceiptArtifacts {
    pub canonical_json: Vec<u8>,
    pub envelope_json: Vec<u8>,
    pub leaf_canonical_json: Vec<u8>,
    pub inclusion_proof_txt: String,
}

pub struct ExportInput<'a> {
    pub entries: &'a [Entry],
    pub origin: &'a str,
    /// Cosignatures produced by the witness ceremony (ADR-0001/0002).
    pub signatures: Vec<SigLine>,
    /// Operator resolved from witness_id via the trust store (never from client).
    pub operators: std::collections::BTreeMap<String, String>,
    pub min_distinct_operators: usize,
    pub layout: &'a NoteLayout,
    pub schema: &'a BundleSchema,
    /// Policy and public keys copied from the synthetic PKI, not synthesized here.
    pub policy_bytes: Vec<u8>,
    pub witness_keys: Vec<(String, Vec<u8>)>,
    /// Optional signed receipt + inclusion proof for leaf index 0.
    pub receipt: Option<ReceiptArtifacts>,
}

#[derive(Debug, Serialize)]
pub struct ExportReport {
    pub tree_size: u64,
    pub root_hex: String,
    pub distinct_operators: usize,
    pub note_sha256: String,
    pub bundle_dir: String,
    pub evidence_class: String,
}

/// RFC 9162 inclusion proof for `index` formatted for `inclusion-proof.txt`.
pub fn proof_hex(index: usize, leaves: &[merkle::Hash]) -> String {
    let path = merkle::audit_path(index, leaves);
    path.iter()
        .map(|h| format!("{}\n", merkle::hex(h)))
        .collect()
}

pub fn export(inp: &ExportInput, out_dir: &Path) -> Result<ExportReport, ExportError> {
    // 1 · Verify journal chain before exporting (I11/I12).
    let mut prev = String::new();
    for (i, e) in inp.entries.iter().enumerate() {
        if e.seq != i as u64 + 1 || e.prev_hash != prev || e.hash != e.clone().compute_hash().hash {
            return Err(ExportError::Chain(format!("chain broken at seq {}", e.seq)));
        }
        prev = e.hash.clone();
    }

    // 2 · Leaves are canonical JSON of entry payloads (sorted keys, stable order).
    let data: Vec<Vec<u8>> = inp
        .entries
        .iter()
        .map(|e| serde_json::to_vec(&e.payload).map_err(|x| ExportError::Chain(x.to_string())))
        .collect::<Result<_, _>>()?;
    let leaves: Vec<merkle::Hash> = data.iter().map(|d| merkle::leaf_hash(d)).collect();
    let root = merkle::mth(&leaves);
    let tree_size = leaves.len() as u64;

    // 3 · B1 structural: origin log signature line must be present.
    if !inp.signatures.iter().any(|s| s.name == inp.origin) {
        return Err(ExportError::Chain(
            "missing origin log signature (B1)".into(),
        ));
    }
    // 4 · B2: deduplicate by operator, not by witness_id.
    let ops: BTreeSet<&str> = inp
        .signatures
        .iter()
        .filter(|s| s.name != inp.origin)
        .filter_map(|s| inp.operators.get(&s.name).map(|o| o.as_str()))
        .collect();
    if ops.len() < inp.min_distinct_operators {
        return Err(ExportError::Quorum {
            distinct: ops.len(),
            required: inp.min_distinct_operators,
        });
    }
    note::check_line_lengths(&inp.signatures, inp.origin, inp.layout)?;

    // 5 · Assemble note and write all ZeroTrust bundle artifacts.
    let body = note::note_body(inp.origin, tree_size, &root);
    let text = note::assemble(&body, &inp.signatures, inp.layout)?;
    std::fs::create_dir_all(out_dir).map_err(|x| ExportError::Io(x.to_string()))?;
    let w = |p: PathBuf, b: &[u8]| std::fs::write(p, b).map_err(|x| ExportError::Io(x.to_string()));

    w(out_dir.join(&inp.schema.note_file), text.as_bytes())?;
    w(out_dir.join("root.bin"), &root)?;
    let checkpoint_json = serde_json::json!({
        "root": merkle::hex(&root),
        "tree_size": tree_size,
        "leaf_index": 0,
    });
    w(
        out_dir.join("checkpoint.json"),
        &serde_json::to_vec_pretty(&checkpoint_json)
            .map_err(|x| ExportError::Chain(x.to_string()))?,
    )?;
    w(out_dir.join(&inp.schema.policy_file), &inp.policy_bytes)?;
    let kd = out_dir.join(&inp.schema.keys_dir);
    std::fs::create_dir_all(&kd).map_err(|x| ExportError::Io(x.to_string()))?;
    for (n, b) in &inp.witness_keys {
        w(kd.join(n), b)?;
    }
    let rd = out_dir.join("receipts");
    std::fs::create_dir_all(&rd).map_err(|x| ExportError::Io(x.to_string()))?;
    for e in inp.entries {
        w(
            rd.join(format!("{:06}.json", e.seq)),
            &serde_json::to_vec_pretty(e).map_err(|x| ExportError::Chain(x.to_string()))?,
        )?;
    }
    if let Some(rc) = &inp.receipt {
        let leaf_hash = merkle::leaf_hash(&rc.leaf_canonical_json);
        if !merkle::verify_inclusion(
            &leaf_hash,
            0,
            leaves.len(),
            &merkle::audit_path(0, &leaves),
            &root,
        ) {
            return Err(ExportError::Chain(
                "receipt inclusion proof does not match journal root".into(),
            ));
        }
        w(out_dir.join("receipt.canonical.json"), &rc.canonical_json)?;
        w(out_dir.join("receipt.envelope.json"), &rc.envelope_json)?;
        w(
            out_dir.join("receipt.leaf.canonical.json"),
            &rc.leaf_canonical_json,
        )?;
        w(
            out_dir.join("inclusion-proof.txt"),
            rc.inclusion_proof_txt.as_bytes(),
        )?;
    }
    let report = ExportReport {
        tree_size,
        root_hex: merkle::hex(&root),
        distinct_operators: ops.len(),
        note_sha256: crate::journal::sha256_hex(text.as_bytes()),
        bundle_dir: out_dir.display().to_string(),
        evidence_class: "SYNTHETIC".into(),
    };
    w(
        out_dir.join("export_report.json"),
        &serde_json::to_vec_pretty(&report).map_err(|x| ExportError::Chain(x.to_string()))?,
    )?;
    Ok(report)
}
