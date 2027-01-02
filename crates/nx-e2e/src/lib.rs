//! TEST-ONLY doubles for the O -> A0 -> bundle E2E cycle.
//!
//! Reconciliation note: `nx-effects`, `nx-mandate` and `nx-effects-adapters`
//! belong to Block 3 (T3.2). This crate therefore carries a compact, self-
//! contained model of those A0 semantics so Block 2 can prove E2E-01..08
//! without a forward dependency. When Block 3 lands, replace these doubles
//! with the real crates; never treat these doubles as production evidence (C2).

#![forbid(unsafe_code)]

use nx_evidence_export::merkle;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

pub use nx_evidence_export::journal::{sha256_hex, Entry};

pub const NOW: u64 = 1_800_000_000_000;

// ---------- ports (minimal A0 shape) ----------

pub trait Clock {
    fn now_ms(&self) -> u64;
}

pub trait SigVerifier {
    fn verify(&self, key: &str, msg: &[u8], sig: &str) -> bool;
}

pub trait TrustStore {
    fn root_key(&self, issuer: &str) -> Option<String>;
    fn mandate_key(&self, operator: &str) -> Option<String>;
    fn tenant(&self) -> &str;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReceiptRef {
    pub receipt_id: String,
    pub leaf_hash: String,
    pub tree_size: u64,
}

#[derive(Debug)]
pub enum SealError {
    CorruptLog,
    Durable(String),
}

pub trait ReceiptSealer {
    fn seal(&mut self, event: &Value) -> Result<ReceiptRef, SealError>;
    fn head(&self) -> (u64, Option<String>);
}

#[derive(Debug)]
pub enum TargetError {
    Unavailable,
    TransportLost,
}

pub trait EffectTarget {
    fn supports_idempotency(&self) -> bool;
    fn lookup(&self, key: &str) -> Option<String>;
    fn execute(&mut self, key: &str, effect: &Value) -> Result<String, TargetError>;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MandateStatus {
    Unknown,
    Active,
    Revoked,
}

pub trait MandateRegistry {
    fn status(&self, id: &str) -> MandateStatus;
}

// ---------- domain model (minimal A0 shape) ----------

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BlastRadius {
    pub max_records: u64,
    pub max_external_calls: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Mandate {
    pub mandate_id: String,
    pub originator: String,
    pub outcome_hash: String,
    pub tools_allowed: Vec<String>,
    pub tools_forbidden: Vec<String>,
    pub budget_units: u64,
    pub blast_radius: BlastRadius,
    pub deadline_ms: u64,
    pub irreversible_preapproved: bool,
    pub sig: String,
}

impl Mandate {
    /// Canonical bytes exclude the signature field itself.
    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut m = self.clone();
        m.sig.clear();
        serde_json::to_vec(&m).expect("mandate serialization cannot fail")
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum EffectClass {
    Reversible,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Capability {
    pub iss: String,
    pub jti: String,
    pub iat: u64,
    pub exp: u64,
    pub del_depth: u64,
    pub del_max_depth: u64,
    pub par_hash: Option<String>,
    pub mandate_id: String,
    pub tools: Vec<String>,
    pub argument_constraints: BTreeMap<String, serde_json::Value>,
    pub budget_units: u64,
    pub blast_radius: BlastRadius,
    pub effect_class: EffectClass,
    pub sig: String,
}

impl Capability {
    /// Canonical bytes exclude the signature field itself.
    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut c = self.clone();
        c.sig.clear();
        serde_json::to_vec(&c).expect("capability serialization cannot fail")
    }
}

// ---------- journal ----------

pub trait Journal: Send + Sync {
    fn append(&self, ts: u64, fence: u64, kind: &str, payload: Value) -> Result<Entry, String>;
    fn snapshot(&self) -> Vec<Entry>;
}

pub struct FileJournal {
    path: PathBuf,
    state: Mutex<(u64, Vec<Entry>)>,
}

impl FileJournal {
    pub fn open(path: &Path) -> Result<Self, String> {
        let mut entries = Vec::new();
        if path.exists() {
            let raw = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
            for line in raw.lines().filter(|l| !l.trim().is_empty()) {
                let e: Entry = serde_json::from_str(line).map_err(|e| e.to_string())?;
                entries.push(e);
            }
        }
        let seq = entries.len() as u64;
        Ok(Self {
            path: path.to_path_buf(),
            state: Mutex::new((seq, entries)),
        })
    }
}

impl Journal for FileJournal {
    fn append(&self, ts: u64, fence: u64, kind: &str, payload: Value) -> Result<Entry, String> {
        let mut guard = self.state.lock().map_err(|e| e.to_string())?;
        let (seq, entries) = &mut *guard;
        *seq += 1;
        let e = Entry {
            seq: *seq,
            ts,
            fence,
            kind: kind.into(),
            payload,
            prev_hash: entries.last().map(|x| x.hash.clone()).unwrap_or_default(),
            hash: String::new(),
        }
        .compute_hash();
        let line = serde_json::to_string(&e).map_err(|e| e.to_string())?;
        use std::io::Write;
        let mut f = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)
            .map_err(|e| e.to_string())?;
        writeln!(f, "{line}").map_err(|e| e.to_string())?;
        f.sync_all().map_err(|e| e.to_string())?;
        entries.push(e.clone());
        Ok(e)
    }

    fn snapshot(&self) -> Vec<Entry> {
        self.state.lock().map(|g| g.1.clone()).unwrap_or_default()
    }
}

#[derive(Clone)]
pub struct SharedJournal(Arc<dyn Journal>);

impl SharedJournal {
    pub fn new(j: FileJournal) -> Self {
        Self(Arc::new(j))
    }
    pub fn snapshot(&self) -> Vec<Entry> {
        self.0.snapshot()
    }
    pub fn append(&self, ts: u64, fence: u64, kind: &str, payload: Value) -> Result<Entry, String> {
        self.0.append(ts, fence, kind, payload)
    }
}

// ---------- doubles (sha256 model, NOT cryptography) ----------

#[derive(Debug)]
pub struct FakeClock(pub u64);
impl Clock for FakeClock {
    fn now_ms(&self) -> u64 {
        self.0
    }
}

/// "Signature" = sha256(key || msg). MODEL ONLY, never production crypto.
#[derive(Debug)]
pub struct FakeSig;
impl SigVerifier for FakeSig {
    fn verify(&self, k: &str, m: &[u8], s: &str) -> bool {
        sign(k, m) == s
    }
}

pub fn sign(k: &str, m: &[u8]) -> String {
    sha256_hex(&[k.as_bytes(), m].concat())
}

#[derive(Debug)]
pub struct Trust(pub String);
impl TrustStore for Trust {
    fn root_key(&self, issuer: &str) -> Option<String> {
        (issuer == "iss-test").then(|| "K-ROOT".into())
    }
    fn mandate_key(&self, operator: &str) -> Option<String> {
        (operator == "alice").then(|| "K-ALICE".into())
    }
    fn tenant(&self) -> &str {
        &self.0
    }
}

/// RFC 9162 real sealing over canonical event bytes.
#[derive(Debug, Default)]
pub struct RfcSealer {
    pub leaves: Vec<[u8; 32]>,
    pub corrupt: bool,
}

impl ReceiptSealer for RfcSealer {
    fn seal(&mut self, ev: &Value) -> Result<ReceiptRef, SealError> {
        if self.corrupt {
            return Err(SealError::CorruptLog);
        }
        let bytes = serde_json::to_vec(ev).map_err(|e| SealError::Durable(e.to_string()))?;
        let leaf = merkle::leaf_hash(&bytes);
        self.leaves.push(leaf);
        Ok(ReceiptRef {
            receipt_id: format!("r{}", self.leaves.len()),
            leaf_hash: merkle::hex(&leaf),
            tree_size: self.leaves.len() as u64,
        })
    }

    fn head(&self) -> (u64, Option<String>) {
        (
            self.leaves.len() as u64,
            self.leaves.last().map(|h| merkle::hex(h)),
        )
    }
}

#[derive(Debug, Default)]
pub struct MemTarget {
    pub effects: HashMap<String, String>,
    pub exec_count: u64,
    pub fail_next: bool,
    pub lose_after_exec: bool,
    pub idem: bool,
}

impl EffectTarget for MemTarget {
    fn supports_idempotency(&self) -> bool {
        self.idem
    }
    fn lookup(&self, key: &str) -> Option<String> {
        self.effects.get(key).cloned()
    }
    fn execute(&mut self, key: &str, _: &Value) -> Result<String, TargetError> {
        if let Some(r) = self.effects.get(key) {
            return Ok(r.clone());
        }
        if self.fail_next {
            self.fail_next = false;
            return Err(TargetError::Unavailable);
        }
        self.exec_count += 1;
        let r = format!("ext-{key}");
        self.effects.insert(key.into(), r.clone());
        if self.lose_after_exec {
            self.lose_after_exec = false;
            return Err(TargetError::TransportLost);
        }
        Ok(r)
    }
}

/// GAP-1: `Unknown` must DENY; Active is an explicit opt-in from the journal.
#[derive(Debug)]
pub struct FakeRegistry(pub HashMap<String, MandateStatus>);
impl MandateRegistry for FakeRegistry {
    fn status(&self, id: &str) -> MandateStatus {
        self.0.get(id).copied().unwrap_or(MandateStatus::Unknown)
    }
}

pub fn mandate(id: &str) -> Mandate {
    let mut m = Mandate {
        mandate_id: id.into(),
        originator: "alice".into(),
        outcome_hash: sha256_hex(b"reconcile-q4"),
        tools_allowed: vec!["invoice.draft".into()],
        tools_forbidden: vec!["payment.execute".into()],
        budget_units: 10,
        blast_radius: BlastRadius {
            max_records: 10,
            max_external_calls: 5,
        },
        deadline_ms: NOW + 3_600_000,
        irreversible_preapproved: false,
        sig: String::new(),
    };
    m.sig = sign("K-ALICE", &m.canonical_bytes());
    m
}

pub fn capability(mandate_id: &str) -> Capability {
    let mut c = Capability {
        iss: "iss-test".into(),
        jti: "aat-1".into(),
        iat: NOW / 1000 - 10,
        exp: NOW / 1000 + 300,
        del_depth: 0,
        del_max_depth: 3,
        par_hash: None,
        mandate_id: mandate_id.into(),
        tools: vec!["invoice.draft".into()],
        argument_constraints: BTreeMap::<String, Value>::new(),
        budget_units: 100,
        blast_radius: BlastRadius {
            max_records: 10,
            max_external_calls: 5,
        },
        effect_class: EffectClass::Reversible,
        sig: String::new(),
    };
    c.sig = sign("K-ROOT", &c.canonical_bytes());
    c
}

// ---------- A0 executor (double) ----------

pub struct EffectRequest {
    pub idem_key: Option<String>,
    pub tenant: String,
    pub chain: Vec<Capability>,
    pub mandate: Mandate,
    pub tool: String,
    pub args: BTreeMap<String, Value>,
    pub effect: Value,
    pub dry_run: bool,
    pub fence: u64,
}

#[derive(Debug)]
pub struct Denial {
    pub exit: u64,
    pub reason: String,
    pub receipt_id: Option<String>,
}

#[derive(Debug)]
pub enum Outcome {
    Committed {
        receipt: ReceiptRef,
        external_ref: String,
        replay: bool,
    },
    Denied(Denial),
}

pub struct Executor<C: Clock, V: SigVerifier, S: ReceiptSealer, T: EffectTarget, R: MandateRegistry>
{
    pub journal: SharedJournal,
    clock: Box<C>,
    sig: Box<V>,
    trust: Box<dyn TrustStore>,
    sealer: S,
    target: T,
    registry: R,
}

impl<C: Clock, V: SigVerifier, S: ReceiptSealer, T: EffectTarget, R: MandateRegistry>
    Executor<C, V, S, T, R>
{
    pub fn open(
        clock: Box<C>,
        trust: Box<dyn TrustStore>,
        sig: Box<V>,
        sealer: S,
        target: T,
        registry: R,
        journal: SharedJournal,
    ) -> Result<Self, String> {
        Ok(Self {
            journal,
            clock,
            sig,
            trust,
            sealer,
            target,
            registry,
        })
    }

    fn deny(&mut self, exit: u64, reason: &str) -> Outcome {
        let ev =
            json!({"kind":"policy_decision","exit":exit,"reason":reason,"ts":self.clock.now_ms()});
        let receipt_id = self.sealer.seal(&ev).ok().map(|r| r.receipt_id);
        let _ = self
            .journal
            .append(self.clock.now_ms(), 1, "policy_decision", ev);
        Outcome::Denied(Denial {
            exit,
            reason: reason.into(),
            receipt_id,
        })
    }

    pub fn execute(&mut self, req: EffectRequest) -> Outcome {
        match self.registry.status(&req.mandate.mandate_id) {
            MandateStatus::Active => {}
            other => {
                return self.deny(
                    18,
                    &format!("mandate status {other:?} is not Active (GAP-1)"),
                )
            }
        }
        if !self.sig.verify(
            &self
                .trust
                .mandate_key(&req.mandate.originator)
                .unwrap_or_default(),
            &req.mandate.canonical_bytes(),
            &req.mandate.sig,
        ) {
            return self.deny(10, "mandate signature invalid");
        }
        let Some(cap) = req.chain.first() else {
            return self.deny(18, "empty capability chain");
        };
        if !self.sig.verify(
            &self.trust.root_key(&cap.iss).unwrap_or_default(),
            &cap.canonical_bytes(),
            &cap.sig,
        ) {
            return self.deny(10, "capability signature invalid");
        }
        if cap.mandate_id != req.mandate.mandate_id
            || !cap.tools.contains(&req.tool)
            || req.mandate.tools_forbidden.contains(&req.tool)
        {
            return self.deny(18, "capability/mandate scope violation");
        }
        if self.clock.now_ms() > req.mandate.deadline_ms || self.clock.now_ms() / 1000 > cap.exp {
            return self.deny(18, "mandate or capability expired");
        }
        let Some(idem) = req.idem_key.as_deref() else {
            return self.deny(18, "idempotency key required");
        };
        let decision = json!({"kind":"policy_decision","exit":0,"mandate_id":req.mandate.mandate_id,
            "tool":req.tool,"ts":self.clock.now_ms()});
        if self.sealer.seal(&decision).is_err() {
            return self.deny(10, "sealer failure on policy_decision");
        }
        if let Err(e) = self
            .journal
            .append(self.clock.now_ms(), 1, "policy_decision", decision)
        {
            return self.deny(18, &format!("journal append failed: {e}"));
        }
        if let Some(existing) = self.target.lookup(idem) {
            let ev = json!({"kind":"effect_committed","idem_key":idem,"external_ref":existing,"replay":true});
            let receipt = match self.sealer.seal(&ev) {
                Ok(r) => r,
                Err(_) => return self.deny(10, "sealer failure"),
            };
            return Outcome::Committed {
                receipt,
                external_ref: existing,
                replay: true,
            };
        }
        let intent = json!({"kind":"effect_intent","idem_key":idem,"tool":req.tool,
            "mandate_id":req.mandate.mandate_id,"effect":req.effect});
        if self.sealer.seal(&intent).is_err() {
            return self.deny(10, "sealer failure on intent");
        }
        let _ = self
            .journal
            .append(self.clock.now_ms(), req.fence, "effect_intent", intent);
        let external_ref = match self.target.execute(idem, &req.effect) {
            Ok(r) => r,
            Err(_) => return self.deny(18, "effect target unavailable"),
        };
        let committed = json!({"kind":"effect_committed","idem_key":idem,
            "external_ref":external_ref,"mandate_id":req.mandate.mandate_id,"replay":false});
        let receipt = match self.sealer.seal(&committed) {
            Ok(r) => r,
            Err(_) => return self.deny(10, "sealer failure on commit"),
        };
        let _ = self.journal.append(
            self.clock.now_ms(),
            req.fence,
            "effect_committed",
            committed,
        );
        Outcome::Committed {
            receipt,
            external_ref,
            replay: false,
        }
    }
}

pub fn open_executor(
    dir: &Path,
    registry: FakeRegistry,
    target: MemTarget,
) -> Executor<FakeClock, FakeSig, RfcSealer, MemTarget, FakeRegistry> {
    let j = FileJournal::open(&dir.join("journal.jsonl")).unwrap();
    // Rehydrate the RFC 9162 sealer from existing journal payloads so that
    // receipt tree sizes stay monotonic across mint -> A0.
    let mut sealer = RfcSealer::default();
    for e in j.snapshot() {
        let bytes = serde_json::to_vec(&e.payload).unwrap();
        sealer.leaves.push(merkle::leaf_hash(&bytes));
    }
    Executor::open(
        Box::new(FakeClock(NOW)),
        Box::new(Trust("t1".into())),
        Box::new(FakeSig),
        sealer,
        target,
        registry,
        SharedJournal::new(j),
    )
    .unwrap()
}

pub fn effect_req(idem: &str, m: Mandate, c: Capability) -> EffectRequest {
    EffectRequest {
        idem_key: Some(idem.into()),
        tenant: "t1".into(),
        chain: vec![c],
        mandate: m,
        tool: "invoice.draft".into(),
        args: BTreeMap::new(),
        effect: json!({"op":"draft","invoice":"INV-7"}),
        dry_run: false,
        fence: 1,
    }
}
