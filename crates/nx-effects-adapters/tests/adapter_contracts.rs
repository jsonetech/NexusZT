//! Tests de la LÓGICA DE PRODUCCIÓN de los adaptadores (no del producto aún).
//! Upstreams hostiles deliberados: corruptos, no-monotónicos, con panic.
//! [H] Gate: cargo test -p nx-effects-adapters
use nx_effects::ports::{ReceiptSealer, SealError, SigVerifier};
use nx_effects_adapters::acp::*;
use nx_effects_adapters::assurance::*;
use nx_effects_adapters::signer::*;
use serde_json::json;
use std::collections::HashMap;

// ---------- ACP: upstreams hostiles ----------
#[derive(Debug)] struct GoodLog { n: u64 }
impl AcpLog for GoodLog {
    fn append(&mut self, _: &[u8]) -> Result<AcpAppend, AcpError> {
        self.n += 1;
        Ok(AcpAppend { tree_size: self.n, leaf_hex: format!("{:064x}", self.n), receipt_id: None })
    }
    fn head(&self) -> AcpHead { AcpHead { tree_size: self.n, root_hex: "r".into(), last_leaf_hex: None } }
}
#[derive(Debug)] struct CorruptLog;
impl AcpLog for CorruptLog {
    fn append(&mut self, _: &[u8]) -> Result<AcpAppend, AcpError> { Err(AcpError::Corrupt) }
    fn head(&self) -> AcpHead { AcpHead { tree_size: 0, root_hex: "r".into(), last_leaf_hex: None } }
}
#[derive(Debug)] struct JumpingLog;
impl AcpLog for JumpingLog {
    fn append(&mut self, _: &[u8]) -> Result<AcpAppend, AcpError> {
        Ok(AcpAppend { tree_size: 5, leaf_hex: "a".repeat(64), receipt_id: None }) // salto 0→5
    }
    fn head(&self) -> AcpHead { AcpHead { tree_size: 0, root_hex: "r".into(), last_leaf_hex: None } }
}

#[test]
fn acp_monotonic_and_id_derivation() {
    let mut s = AcpSealer::new(Box::new(GoodLog { n: 41 }), "t1");
    let r = s.seal(&json!({"kind":"policy_decision"})).unwrap();
    assert_eq!(r.tree_size, 42);
    assert!(r.receipt_id.starts_with("rcpt:t1:42:"));
    assert_eq!(s.head().0, 42);
}
#[test]
fn acp_corrupt_latches_permanently() {
    let mut s = AcpSealer::new(Box::new(CorruptLog), "t1");
    assert!(matches!(s.seal(&json!({})), Err(SealError::CorruptLog)));
    // LATCH: el segundo intento falla SIN tocar upstream, aunque este "se cure".
    assert!(matches!(s.seal(&json!({})), Err(SealError::Durable(_))));
}
#[test]
fn acp_non_monotonic_latches() {
    let mut s = AcpSealer::new(Box::new(JumpingLog), "t1");
    assert!(matches!(s.seal(&json!({})), Err(SealError::Durable(_))));
    assert!(matches!(s.seal(&json!({})), Err(SealError::Durable(_)))); // latch
}
#[cfg(not(feature = "real-wiring"))]
#[test]
fn canonical_json_sorted_keys_gate() {
    // Gate de feature-unification: en el build por defecto (sin real-wiring),
    // preserve_order NO debe colarse al grafo.
    let mut m = serde_json::Map::new();
    m.insert("z".into(), json!(1)); m.insert("a".into(), json!(2));
    assert_eq!(serde_json::to_vec(&serde_json::Value::Object(m)).unwrap(),
               br#"{"a":2,"z":1}"#);
}

#[test]
fn canonical_json_sealer_sorts_keys_under_any_feature() {
    // Independientemente de serde_json/preserve_order (activado por nexus-acp
    // bajo --features real-wiring), AcpSealer::seal debe sellar claves ordenadas.
    use std::sync::{Arc, Mutex};
    let captured = Arc::new(Mutex::new(Vec::<u8>::new()));
    #[derive(Debug)]
    struct SharedCapture(Arc<Mutex<Vec<u8>>>, u64);
    impl AcpLog for SharedCapture {
        fn append(&mut self, payload_canonical: &[u8]) -> Result<AcpAppend, AcpError> {
            *self.0.lock().unwrap() = payload_canonical.to_vec();
            self.1 += 1;
            Ok(AcpAppend {
                tree_size: self.1,
                leaf_hex: format!("{:064x}", self.1),
                receipt_id: None,
            })
        }
        fn head(&self) -> AcpHead {
            AcpHead {
                tree_size: self.1,
                root_hex: "r".into(),
                last_leaf_hex: None,
            }
        }
    }
    let mut m = serde_json::Map::new();
    m.insert("z".into(), json!(1));
    m.insert("a".into(), json!(2));
    let mut s = AcpSealer::new(Box::new(SharedCapture(captured.clone(), 0)), "t1");
    s.seal(&serde_json::Value::Object(m)).unwrap();
    assert_eq!(&*captured.lock().unwrap(), br#"{"a":2,"z":1}"#);
}
#[test]
fn bridge_sync_roundtrip() {
    let sync = nx_effects_adapters::bridge::spawn_sync(Box::new(GoodLog { n: 0 }));
    let mut s = AcpSealer::new(Box::new(sync), "t1");
    for i in 1..=25 { assert_eq!(s.seal(&json!({"i":i})).unwrap().tree_size, i); }
}

// ---------- SIGNER: cripto de referencia REAL (dev-deps) ----------
//
// API reconciliation notes (ml-dsa 0.1.3 + ed25519-dalek 3.0.0):
//
// ml-dsa 0.1.3 with default features (alloc, getrandom):
//   - SigningKey::generate() takes 0 arguments (internal CSPRNG via getrandom).
//     The Generate trait's generate() method uses the system CSPRNG.
//   - SigningKey does NOT implement Keypair trait when alloc is enabled
//     (cfg(not(feature = "alloc"))). Use AsRef<VerifyingKey<P>> instead.
//   - VerifyingKey::decode() expects &EncodedVerifyingKey<P> which is
//     &Array<u8, N>, not &[u8]. Use .encode() to get bytes, .decode(&enc) to restore.
//   - Signature::encode() returns EncodedSignature<P> = Array<u8, N>.
//     Convert to Vec<u8> via .to_vec() or .as_slice().
//   - Traits KeyExport, SignatureEncoding, Verifier need explicit imports.
//
// ed25519-dalek 3.0.0:
//   - SigningKey::generate() requires the rand_core feature (available via workspace).
//   - VerifyingKey::from_bytes() takes &[u8; 32], returns Result.
//   - Signature::from_bytes() takes &[u8; 64], returns Result.
//   - verify_strict() is the strict verification method.
mod refcrypto {
    use super::*;
    // ml-dsa 0.1.3: Generate::generate() takes 0 args (internal CSPRNG)
    use ml_dsa::Generate as _;
    // ml-dsa 0.1.3: AsRef<VerifyingKey<P>> for SigningKey<P> (alloc feature)
    // Keypair trait is NOT implemented when alloc is enabled
    #[derive(Debug)] pub struct RefCrypto;
    impl CryptoVerify for RefCrypto {
        fn ed25519(&self, pk: &[u8; 32], msg: &[u8], sig: &[u8]) -> bool {
            let Ok(vk) = ed25519_dalek::VerifyingKey::from_bytes(pk) else { return false };
            let Ok(s) = <[u8; 64]>::try_from(sig) else { return false };
            vk.verify_strict(msg, &ed25519_dalek::Signature::from_bytes(&s)).is_ok()
        }
        fn mldsa65(&self, pk: &[u8], msg: &[u8], sig: &[u8]) -> bool {
            // ml-dsa 0.1.3: VerifyingKey::decode expects &EncodedVerifyingKey<P>
            // which is &Array<u8, N>. We reconstruct from raw bytes via
            // hybrid_array::Array::try_from().
            use ml_dsa::{MlDsa65, VerifyingKey, EncodedVerifyingKey};
            let enc: EncodedVerifyingKey<MlDsa65> = match EncodedVerifyingKey::<MlDsa65>::try_from(pk) {
                Ok(e) => e,
                Err(_) => return false,
            };
            let vk = VerifyingKey::<MlDsa65>::decode(&enc);
            let Ok(s) = ml_dsa::Signature::<MlDsa65>::try_from(sig) else { return false };
            use ml_dsa::signature::Verifier as _;
            vk.verify(msg, &s).is_ok()
        }
    }
    #[derive(Debug)] struct FixedClock(u64);
    impl nx_effects::ports::Clock for FixedClock { fn now_ms(&self) -> u64 { self.0 } }

    pub fn fixture(now: u64, expired: bool) -> (SignerTrust, ed25519_dalek::SigningKey, ml_dsa::SigningKey<ml_dsa::MlDsa65>) {
        // ed25519-dalek 3.0.0: SigningKey::generate requires CryptoRng from rand_core 0.10.
        // rand_core 0.10 has no OsRng. Use getrandom::fill to generate secret bytes,
        // then construct SigningKey from bytes. SecretKey = [u8; 32].
        let mut secret = [0u8; 32];
        getrandom::getrandom(&mut secret).expect("getrandom failed");
        let ed = ed25519_dalek::SigningKey::from_bytes(&secret);
        // ml-dsa 0.1.3: generate() takes 0 args (uses internal CSPRNG)
        let pq = ml_dsa::SigningKey::<ml_dsa::MlDsa65>::generate();
        let anchor = AnchoredKey {
            key_id: "K1".into(), ed25519_pk: ed.verifying_key().to_bytes(),
            // ml-dsa 0.1.3: use AsRef<VerifyingKey<P>> (alloc feature), then .encode()
            mldsa65_pk: pq.as_ref().encode().as_slice().to_vec(),
            not_before_ms: None,
            not_after_ms: if expired { Some(now - 1) } else { Some(now + 3_600_000) },
        };
        let mut iss = HashMap::new(); iss.insert("iss-test".to_string(), "K1".to_string());
        let mut org = HashMap::new(); org.insert("alice".to_string(), "K1".to_string());
        let t = SignerTrust::new("t1", vec![anchor], iss, org,
            Box::new(FixedClock(now)), Box::new(RefCrypto)).unwrap();
        (t, ed, pq)
    }
    pub fn sign_both(ed: &ed25519_dalek::SigningKey, pq: &ml_dsa::SigningKey<ml_dsa::MlDsa65>, msg: &[u8]) -> String {
        use ed25519_dalek::Signer as _;
        // ml-dsa 0.1.3: Signature::encode() returns EncodedSignature<P> = Array<u8, N>
        // Convert to slice for encode_double_signature
        let ed_sig = ed.sign(msg);
        let pq_sig = pq.sign(msg);
        let ed_bytes: &[u8] = &ed_sig.to_bytes();
        let pq_enc = pq_sig.encode();
        let pq_bytes: &[u8] = pq_enc.as_slice();
        encode_double_signature(ed_bytes, pq_bytes).unwrap()
    }
}

#[test]
fn signer_double_accept_and_bitflip_reject() {
    let now = 1_800_000_000_000;
    let (t, ed, pq) = refcrypto::fixture(now, false);
    let msg = b"canonical-capability-bytes";
    let env = refcrypto::sign_both(&ed, &pq, msg);
    assert!(t.verify("K1", msg, &env), "doble firma válida debe aceptar");
    assert!(!t.verify("K1", b"otro-msg", &env), "mensaje distinto ⇒ false");
    assert!(!t.verify("DESCONOCIDA", msg, &env), "clave no anclada ⇒ false");
    // Voltear un bit en cada región ⇒ false (I14 todo-o-nada).
    use base64::Engine;
    let raw = base64::engine::general_purpose::STANDARD.decode(&env).unwrap();
    for idx in [1usize, 40, 100, 2000, 3373] {
        let mut bad = raw.clone(); bad[idx] ^= 0x01;
        let b64 = base64::engine::general_purpose::STANDARD.encode(&bad);
        assert!(!t.verify("K1", msg, &b64), "bit {idx} volteado aceptado");
    }
    // Truncado / versión errónea / b64 no canónico ⇒ false.
    let trunc = base64::engine::general_purpose::STANDARD.encode(&raw[..3000]);
    assert!(!t.verify("K1", msg, &trunc));
    let mut v = raw.clone(); v[0] = 0x01;
    assert!(!t.verify("K1", msg, &base64::engine::general_purpose::STANDARD.encode(&v)));
    assert!(!t.verify("K1", msg, &(env.clone() + "A")));
}
#[test]
fn signer_expired_anchor_rejects() {
    let now = 1_800_000_000_000;
    let (t, ed, pq) = refcrypto::fixture(now, true);
    let env = refcrypto::sign_both(&ed, &pq, b"m");
    assert!(!t.verify("K1", b"m", &env));
}
#[test]
fn signer_startup_fail_closed() {
    // Binding colgante ⇒ el sistema NO arranca (filosofía W13).
    let mut iss = HashMap::new(); iss.insert("iss".to_string(), "FANTASMA".to_string());
    let r = SignerTrust::new("t1", vec![], iss, HashMap::new(),
        Box::new(nx_effects::ports::SystemClock), Box::new(refcrypto::RefCrypto));
    assert!(r.is_err());
}
#[test]
fn signer_upstream_panic_is_false_not_crash() {
    #[derive(Debug)] struct PanicCrypto;
    impl CryptoVerify for PanicCrypto {
        fn ed25519(&self, _: &[u8; 32], _: &[u8], _: &[u8]) -> bool { panic!("upstream roto") }
        fn mldsa65(&self, _: &[u8], _: &[u8], _: &[u8]) -> bool { true }
    }
    let now = 1_800_000_000_000;
    let (mut _t, ed, pq) = refcrypto::fixture(now, false);
    let anchor = AnchoredKey { key_id: "K1".into(), ed25519_pk: ed.verifying_key().to_bytes(),
        // ml-dsa 0.1.3: use AsRef<VerifyingKey<P>> (alloc feature), then .encode()
        mldsa65_pk: pq.as_ref().encode().as_slice().to_vec(), not_before_ms: None, not_after_ms: None };
    let mut iss = HashMap::new(); iss.insert("i".into(), "K1".into());
    let t = SignerTrust::new("t1", vec![anchor], iss, HashMap::new(),
        Box::new(nx_effects::ports::SystemClock), Box::new(PanicCrypto)).unwrap();
    let env = refcrypto::sign_both(&ed, &pq, b"m");
    assert!(!t.verify("K1", b"m", &env)); // panic ⇒ false, A0 sobrevive
}

// ---------- ASSURANCE: contrato + diferencial de dos niveles ----------
use nx_effects::contract::{quorum_decide, run_quorum_contract, CosigFact};
use proptest::prelude::*;

fn facts_strat() -> impl Strategy<Value = Vec<CosigFact>> {
    prop::collection::vec((0u8..3, any::<bool>()), 0..6).prop_map(|v| {
        v.into_iter().enumerate().map(|(_i, (o, ver))|
            CosigFact { operator: format!("op{o}"), verified: ver }).collect()
    })
}
proptest! {
    #[test]
    fn assurance_differential_hard_properties(f in facts_strat(), min in 2usize..5,
                                              keys in any::<bool>(), b1 in any::<bool>()) {
        let bridge = AssuranceBridge(ReferenceAssurance);
        let up = bridge.decide_fn()(&f, min, keys, b1);
        let model = quorum_decide(&f, min, keys, b1);
        // (a) Propiedades duras SIEMPRE:
        prop_assert_eq!(up == nx_effects::Exit::Ok, model == nx_effects::Exit::Ok);
        if !keys { prop_assert_ne!(up, nx_effects::Exit::Ok); }
        // (b) Igualdad exacta con ≤1 clase de fallo:
        if fault_classes(&f, min, keys, b1) <= 1 { prop_assert_eq!(up, model); }
    }
}
#[test]
fn assurance_contract_suite_passes_on_reference() {
    let bridge = AssuranceBridge(ReferenceAssurance);
    run_quorum_contract(bridge.decide_fn());
}
#[test]
#[ignore = "diagnóstico: escribe audit/precedence.json para triage WIRE-6"]
fn assurance_precedence_report() {
    // Dominio exhaustivo pequeño; con el upstream REAL, las divergencias
    // multi-fallo se registran aquí para decisión ADR, no se silencian.
    let bridge = AssuranceBridge(ReferenceAssurance);
    let mut div = vec![];
    for mask in 0u16..16 { for ops in 0u8..8 {
        let f: Vec<CosigFact> = (0..4).filter(|i| mask & (1 << i) != 0)
            .map(|i| CosigFact { operator: format!("op{}", (ops >> i) & 1),
                                 verified: (mask >> (i + 4)) & 1 == 1 }).collect();
        for min in [2, 3] { for keys in [true, false] { for b1 in [true, false] {
            let up = bridge.decide_fn()(&f, min, keys, b1);
            let m = quorum_decide(&f, min, keys, b1);
            if up != m && fault_classes(&f, min, keys, b1) > 1 {
                // Manually convert CosigFact to JSON-serializable form
                // (CosigFact does not implement serde::Serialize)
                let facts_json: Vec<serde_json::Value> = f.iter()
                    .map(|c| json!({"operator": c.operator, "verified": c.verified}))
                    .collect();
                div.push(json!({"facts": facts_json, "min": min, "keys": keys, "b1": b1,
                                "upstream": up as u8, "model": m as u8}));
            }
        }}}
    }}
    std::fs::create_dir_all("audit").ok();
    std::fs::write("audit/precedence.json", serde_json::to_vec_pretty(&div).unwrap()).unwrap();
}
