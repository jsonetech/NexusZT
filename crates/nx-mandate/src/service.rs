//! mint(): verify assertion → re-validar política → seal authorized →
//! DoubleSigner → seal created → SignedMandate. Si el pre-commit falla,
//! NO se produce firma (M11).
// [DEV-3C-1] Staged `service.rs` imported `Challengeless` from `crate::{...}`,
// but no such type is defined or exported anywhere in the staged crate or the
// rest of the spec extract (single occurrence = dead residue, risk-register
// residual). Removed the unused import; no behavior changes. Do NOT invent a
// `Challengeless` type.
use crate::{
    ceremony::Store, policy::{self, Policy}, ports::*, webauthn::{self, *},
    Code, Denial, SignedMandate,
};
use nx_effects::{
    mandate::Mandate,
    ports::{ReceiptRef, ReceiptSealer},
    sha256_hex,
};
use serde_json::json;

#[derive(Debug)]
pub struct MintInput<'a> {
    pub ceremony_id: &'a str,
    pub mandate: Mandate,               // con sig vacío
    pub credential_id: Vec<u8>,
    pub client_data_json: Vec<u8>,
    pub authenticator_data: Vec<u8>,
    pub signature: Vec<u8>,
    pub shown_context_hash: Option<String>,
    pub quorum_humans: Option<usize>,   // resuelto server-side, nunca del body
}

#[derive(Debug)]
pub struct Service {
    pub policy: Policy,
    pub store: Store,
    pub creds: Box<dyn CredentialRegistry>,
    pub assertion_crypto: Box<dyn AssertionCrypto>,
    pub signer: Box<dyn MandateSigner>,
    pub sealer: Box<dyn ReceiptSealer + Send>,
    pub clock: Box<dyn nx_effects::ports::Clock + Send + Sync>,
}

impl Service {
    pub fn mint(&mut self, inp: MintInput) -> Result<SignedMandate, Denial> {
        let now = self.clock.now_ms();
        let canon = inp.mandate.canonical_bytes();

        // 1 · toma de ceremonia (consume el challenge SIEMPRE)
        let cer = self.store.take(inp.ceremony_id, now, self.policy.min_decision_ms_high)?;
        if cer.mandate_hash != sha256_hex(&canon) {
            return Err(crate::deny(Code::Policy,
                "el mandato presentado no es el mostrado al humano",
                "firmar exactamente el mandato de la ceremonia"));
        }
        // 2 · credencial anclada
        let mut cred = self.creds.get(&inp.credential_id).ok_or_else(||
            crate::deny(Code::Policy, "credencial no anclada", "registrar credencial"))?;
        if cred.originator != inp.mandate.originator || cred.originator != cer.originator {
            return Err(crate::deny(Code::Policy, "originador no coincide con la credencial",
                "usar la credencial del originador del mandato"));
        }
        // 3 · assertion
        let ctx = VerifyCtx {
            rp_id: &self.policy.rp_id,
            allowed_origins: &self.policy.allowed_origins,
            require_uv: self.policy.require_uv || cer.high_consequence,
            crypto: self.assertion_crypto.as_ref(),
        };
        let (proof, new_sc) = webauthn::verify_assertion(&cred, &AssertionInput {
            client_data_json: &inp.client_data_json,
            authenticator_data: &inp.authenticator_data,
            signature: &inp.signature,
            credential_id: &inp.credential_id,
            expected_challenge: &cer.challenge,
            decided_ms: now,
            shown_context_hash: inp.shown_context_hash.clone(),
        }, &ctx)?;
        // 4 · política re-validada en el instante de firmar
        policy::validate(&inp.mandate, now, &self.policy, inp.quorum_humans)?;

        // 5 · FASE 1: pre-commit en el log. Sin esto, no hay firma.
        let mandate_hash = sha256_hex(&canon);
        let authorized = self.seal(&json!({
            "kind": "mandate_authorized", "mandate_id": inp.mandate.mandate_id,
            "mandate_hash": mandate_hash, "originator": proof.originator,
            "human_proof": proof, "ts": now }))
            .ok_or_else(|| crate::deny(Code::SealFailed,
                "pre-commit no durable: no se firmará", "revisar durability del log"))?;

        // 6 · DoubleSigner
        let sig = self.signer.sign_envelope(&canon).map_err(|e|
            crate::deny(Code::Crypto, &format!("firma fallida: {e}"), "revisar custodia"))?;
        let mut mandate = inp.mandate.clone();
        mandate.sig = sig.clone();

        // 7 · FASE 2: created. Sin esto, el registro no marca ACTIVE ⇒ A0 rechaza.
        let created = self.seal(&json!({
            "kind": "mandate_created", "mandate_id": mandate.mandate_id,
            "mandate_hash": mandate_hash, "sig_hash": sha256_hex(sig.as_bytes()),
            "signer_key_id": self.signer.key_id(), "human_proof": proof, "ts": now }))
            .ok_or_else(|| crate::deny(Code::SealFailed,
                "mandate_created no sellado: el mandato NO queda ACTIVE",
                "re-emitir; auditar mandate_authorized huérfano"))?;

        // 8 · contador monotónico
        self.creds.advance_sign_count(&inp.credential_id, new_sc)?;
        cred.sign_count = new_sc;

        Ok(SignedMandate {
            mandate, signer_key_id: self.signer.key_id().into(),
            human_proof: proof, authorized_receipt: authorized, created_receipt: created,
        })
    }

    fn seal(&mut self, ev: &serde_json::Value) -> Option<ReceiptRef> { self.sealer.seal(ev).ok() }
}
