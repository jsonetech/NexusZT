//! A0. Orden fijo: estructural → replay/dedup → cadena AAT → mandato → args/budget
//! → clase/idempotencia → dry_run → decision-receipt → INTENT(fsync) → execute
//! → COMMITTED(fsync) → seal → ack. Toda denegación se sella. Cero inferencia.
use crate::{
    capability::{args_permitted, verify_chain, Capability, EffectClass},
    constraint::Arg, journal::SharedJournal, ledger::{EffectStatus, Ledger},
    mandate::Mandate, ports::*, sha256_hex, Code, Denial, Exit,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;

#[derive(Clone, Debug)]
pub struct EffectRequest {
    pub idem_key: Option<String>, // REQUIRED (AF: sin él ⇒ USAGE 2)
    pub tenant: String,
    pub chain: Vec<Capability>,
    pub mandate: Mandate,
    pub tool: String,
    pub args: BTreeMap<String, Arg>,
    pub effect: Value,
    pub dry_run: bool,
    pub fence: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "outcome", rename_all = "snake_case")]
pub enum Outcome {
    Committed { receipt: ReceiptRef, external_ref: String, replay: bool },
    Denied(Denial),
    DryRun { projected_exit: u8, would_seal: Vec<String> },
}

#[derive(Debug)]
pub struct Executor {
    pub clock: Box<dyn Clock>,
    pub trust: Box<dyn TrustStore>,
    pub sigv: Box<dyn SigVerifier>,
    pub sealer: Box<dyn ReceiptSealer>,
    pub target: Box<dyn EffectTarget>,
    pub journal: SharedJournal,
    pub ledger: Ledger,
    pub registry: Box<dyn MandateRegistry>,
}

impl Executor {
    pub fn open(
        clock: Box<dyn Clock>, trust: Box<dyn TrustStore>, sigv: Box<dyn SigVerifier>,
        sealer: Box<dyn ReceiptSealer>, target: Box<dyn EffectTarget>, journal: SharedJournal,
        registry: Box<dyn MandateRegistry>,
    ) -> Result<Self, Denial> {
        let ledger = Ledger::replay(&journal.snapshot());
        let mut ex = Self { clock, trust, sigv, sealer, target, journal, ledger, registry };
        // I12: cola parcial detectada en apertura ⇒ el hueco se sella, no se oculta.
        let torn = ex.journal.0.lock().unwrap_or_else(|p| p.into_inner()).torn_tail_bytes;
        if torn > 0 {
            let _ = ex.seal_event("gap", json!({"torn_tail_bytes": torn, "reason": "torn_write"}));
        }
        Ok(ex)
    }

    fn seal_event(&mut self, kind: &str, payload: Value) -> Option<ReceiptRef> {
        self.sealer.seal(&json!({"kind": kind, "payload": payload,
            "ts": self.clock.now_ms(), "tenant": self.trust.tenant()})).ok()
    }

    fn deny(&mut self, mut d: Denial, ctx: Value) -> Outcome {
        d.receipt_id = self.seal_event("denied", json!({"denial": &d, "ctx": ctx}))
            .map(|r| r.receipt_id);
        Outcome::Denied(d)
    }

    pub fn execute(&mut self, req: EffectRequest) -> Outcome {
        let now = self.clock.now_ms();
        // 1 · Estructural
        let Some(idem) = req.idem_key.clone().filter(|s| !s.is_empty()) else {
            return self.deny(Denial::new(Code::Usage, "Idempotency-Key requerida",
                "enviar UUID único por efecto"), json!({"stage": "structural"}));
        };
        if req.tenant != self.trust.tenant() {
            return self.deny(Denial::new(Code::Policy, "tenant distinto (I15)",
                "usar el gateway del tenant correcto"), json!({"idem": idem}));
        }
        let effect_hash = sha256_hex(&serde_json::to_vec(&req.effect).unwrap_or_default());

        // 2 · Replay / dedup (I18)
        if let Some(r) = self.ledger.by_idem.get(&idem).cloned() {
            if r.effect_hash != effect_hash {
                return self.deny(Denial::new(Code::IdempotencyConflict,
                    "misma key, efecto distinto", "nueva Idempotency-Key"), json!({"idem": idem}));
            }
            if r.status == EffectStatus::Committed {
                let receipt = self.seal_event("replay_served", json!({"idem": idem}))
                    .unwrap_or(ReceiptRef { receipt_id: r.receipt_id.clone().unwrap_or_default(),
                        leaf_hash: String::new(), tree_size: 0 });
                return Outcome::Committed { receipt,
                    external_ref: r.external_ref.clone().unwrap_or_default(), replay: true };
            }
            return self.finish_intent(&idem, &effect_hash, &req.mandate.mandate_id, req.fence, now);
        }

        // 3 · Cadena de capacidad (offline)
        let Some(leaf) = req.chain.last().cloned() else {
            return self.deny(Denial::new(Code::Format, "cadena vacía", "enviar AAT"), json!({"idem": idem}));
        };
        if let Err(d) = verify_chain(&req.chain, now, self.trust.as_ref(), self.sigv.as_ref()) {
            return self.deny(d, json!({"idem": idem, "stage": "capability"}));
        }
        // 4 · Mandato + ligadura (I22)
        if let Err(d) = req.mandate.verify(now, self.trust.as_ref(), self.sigv.as_ref()) {
            return self.deny(d, json!({"idem": idem, "stage": "mandate"}));
        }
        // GAP-1: check MandateRegistry (ADR-0003 D4)
        if self.registry.status(&req.mandate.mandate_id) != MandateStatus::Active {
            return self.deny(Denial::new(Code::Policy, "mandato no ACTIVE (revocado o desconocido)",
                "solicitar nuevo mandato al originador"),
                json!({"idem": idem, "mandate_id": req.mandate.mandate_id, "stage": "registry"}));
        }
        if req.mandate.mandate_id != leaf.mandate_id {
            return self.deny(Denial::new(Code::Policy, "mandate_id no ligado al token",
                "token y mandato deben referir el mismo mandate_id"), json!({"idem": idem}));
        }
        if !req.mandate.permits_tool(&req.tool) || !leaf.tools.contains(&req.tool) {
            return self.deny(Denial::new(Code::Policy, "tool fuera de mandato/capacidad",
                "solicitar mandato que autorice el tool"), json!({"idem": idem, "tool": req.tool}));
        }
        // 5 · Args + budget + blast radius
        if let Err(d) = args_permitted(&leaf, &req.args) {
            return self.deny(d, json!({"idem": idem, "stage": "args"}));
        }
        let spent = self.ledger.spent_units(&req.mandate.mandate_id);
        let budget = leaf.budget_units.min(req.mandate.budget_units);
        if spent + 1 > budget {
            return self.deny(Denial::new(Code::Policy, "presupuesto agotado",
                "solicitar ampliación de presupuesto (nuevo mandato)"), json!({"idem": idem, "spent": spent}));
        }
        // 6 · Clase de efecto + idempotencia del destino (AF-16)
        if leaf.effect_class == EffectClass::Irreversible
            && !self.target.supports_idempotency()
            && !req.mandate.irreversible_preapproved
        {
            return self.deny(Denial::new(Code::Policy,
                "efecto irreversible sin idempotencia ni aprobación ex-ante",
                "obtener aprobación humana explícita en el mandato"), json!({"idem": idem}));
        }
        // 7 · dry_run: proyección sin mutar nada (W9/AF)
        if req.dry_run {
            return Outcome::DryRun { projected_exit: Exit::Ok as u8,
                would_seal: vec!["policy_decision".into(), "effect_intent".into(),
                    "effect_committed".into()] };
        }
        // 8 · Decisión sellada ANTES del efecto
        let decision = self.seal_event("policy_decision", json!({
            "idem": idem, "verdict": "ALLOW", "mandate_id": req.mandate.mandate_id,
            "aat_jti": leaf.jti, "del_depth": leaf.del_depth, "effect_hash": effect_hash,
            "deterministic": true }));
        if decision.is_none() {
            return self.deny(Denial::new(Code::SealFailed, "no se pudo sellar la decisión",
                "revisar durability del log"), json!({"idem": idem}));
        }
        // 9 · INTENT durable → execute → COMMITTED durable → seal → ack
        if self.journal.append(now, req.fence, "effect_intent", json!({
            "idem": idem, "effect_hash": effect_hash, "mandate_id": req.mandate.mandate_id,
            "effect": req.effect })).is_err()
        {
            return self.deny(Denial::new(Code::SealFailed, "INTENT no durable",
                "reintentar; sin INTENT no hay efecto"), json!({"idem": idem}));
        }
        self.ledger = Ledger::replay(&self.journal.snapshot());
        self.finish_intent(&idem, &effect_hash, &req.mandate.mandate_id, req.fence, now)
    }

    /// Núcleo exactamente-una-vez: reconcilia contra el destino por idempotency key.
    fn finish_intent(&mut self, idem: &str, effect_hash: &str, mandate_id: &str,
                     fence: u64, now: u64) -> Outcome
    {
        // ¿El destino ya tiene el efecto? (crash entre execute y COMMITTED)
        let existing = self.target.lookup(idem);
        let external_ref = match existing {
            Some(r) => r, // reconciliación: NO re-ejecutar
            None => {
                let effect = self.ledger.by_idem.get(idem)
                    .and_then(|_| self.journal.snapshot().iter().rev()
                        .find(|e| e.kind == "effect_intent"
                            && e.payload.get("idem").and_then(|v| v.as_str()) == Some(idem))
                        .map(|e| e.payload.get("effect").cloned().unwrap_or(Value::Null)))
                    .unwrap_or(Value::Null);
                match self.target.execute(idem, &effect) {
                    Ok(r) => r,
                    Err(TargetError::Permanent(m)) => {
                        let _ = self.journal.append(now, fence, "effect_failed", json!({"idem": idem}));
                        self.ledger = Ledger::replay(&self.journal.snapshot());
                        return self.deny(Denial::new(Code::Policy, &m, "corregir efecto"),
                            json!({"idem": idem}));
                    }
                    Err(e) => {
                        let _ = self.journal.append(now, fence, "effect_failed",
                            json!({"idem": idem, "error": e.to_string()}));
                        self.ledger = Ledger::replay(&self.journal.snapshot());
                        return self.deny(Denial::new(Code::TargetUnavailable,
                            &e.to_string(), "recover() reintentará con la MISMA key"),
                            json!({"idem": idem}));
                    }
                }
            }
        };
        let receipt = match self.seal_event("effect_committed", json!({
            "idem": idem, "effect_hash": effect_hash, "external_ref": external_ref }))
        {
            Some(r) => r,
            None => return self.deny(Denial::new(Code::SealFailed,
                "efecto ejecutado pero COMMITTED no sellado",
                "recover() reconciliará; no re-ejecutar manualmente"), json!({"idem": idem})),
        };
        if self.journal.append(now, fence, "effect_committed", json!({
            "idem": idem, "external_ref": external_ref, "receipt_id": receipt.receipt_id })).is_err()
        {
            return self.deny(Denial::new(Code::SealFailed, "COMMITTED no durable",
                "recover() reconciliará"), json!({"idem": idem}));
        }
        self.ledger = Ledger::replay(&self.journal.snapshot());
        let _ = mandate_id;
        Outcome::Committed { receipt, external_ref, replay: false }
    }

    /// Recuperación tras crash: INTENT sin COMMITTED ⇒ lookup → reconcile o re-execute
    /// con la MISMA idempotency key. Determinista; cero re-inferencia (AF-A6).
    pub fn recover(&mut self, fence: u64) -> Vec<Outcome> {
        let now = self.clock.now_ms();
        let pending: Vec<_> = self.ledger.pending();
        pending.into_iter()
            .map(|r| self.finish_intent(&r.idem, &r.effect_hash, &r.mandate_id, fence, now))
            .collect()
    }
}
