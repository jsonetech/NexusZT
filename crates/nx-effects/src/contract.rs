//! Contratos ejecutables para invariantes cuyo dueño real es otro crate.
//! El test usa modelos; el wiring de producción (nexus-acp, nx-assurance, nx-crypto-ct)
//! DEBE ejecutar estas mismas funciones contra sus implementaciones. [D]
use crate::Exit;

/// Hecho de cosignatura ya verificado criptográficamente por el adaptador.
#[derive(Clone, Debug)]
pub struct CosigFact { pub operator: String, pub verified: bool }

/// B2 [V]: dedup por OPERADOR, nunca por witness_id.
pub fn distinct_verified_operators(cs: &[CosigFact]) -> usize {
    let mut ops: Vec<&str> = cs.iter().filter(|c| c.verified)
        .map(|c| c.operator.as_str()).collect();
    ops.sort_unstable(); ops.dedup(); ops.len()
}

/// Decisión de quórum fail-closed (B1∧B2∧A3) [V]. Contrato:
/// Ok ⇒ b1 ∧ keys ∧ distinct≥min. cosigs≥2 ∧ verified==0 ⇒ Quorum(17). ¬keys ⇒ nunca Ok.
pub fn quorum_decide(cs: &[CosigFact], min: usize, keys_provided: bool, b1_valid: bool) -> Exit {
    let distinct = distinct_verified_operators(cs);
    if !keys_provided { return Exit::Quorum; }
    if cs.len() >= 2 && cs.iter().all(|c| !c.verified) { return Exit::Quorum; } // A3
    if !b1_valid { return Exit::Policy; }
    if distinct >= min && min >= 2 { Exit::Ok } else { Exit::Quorum }
}

/// I14 · DoubleSigner: aceptar exige AMBAS firmas.
pub fn double_sign_accept(ed_ok: bool, pq_ok: bool) -> bool { ed_ok && pq_ok }

/// I17 · Contrato de commitment: open(m,s) válido; open(m,s') inválido si s'≠s.
pub trait CommitmentScheme {
    fn commit(&self, msg: &[u8], salt: &[u8; 32]) -> Vec<u8>;
    fn open(&self, c: &[u8], msg: &[u8], salt: &[u8; 32]) -> bool;
}

/// I6 · Contrato canónico: parse→encode = identidad, o FORMAT(4).
pub trait CanonicalFormat {
    fn parse(&self, bytes: &[u8]) -> Result<Vec<u8>, Exit>; // devuelve bytes re-encodeados
}

/// Batería de contrato de quórum: llámese con la fn REAL del adaptador en su CI.
pub fn run_quorum_contract(decide: impl Fn(&[CosigFact], usize, bool, bool) -> Exit) {
    let mk = |ops: &[(&str, bool)]| -> Vec<CosigFact> {
        ops.iter().map(|(o, v)| CosigFact { operator: o.to_string(), verified: *v }).collect()
    };
    // I2: dos witnesses del mismo operador cuentan 1
    assert_eq!(distinct_verified_operators(&mk(&[("A", true), ("A", true)])), 1);
    // I1/I3: sin claves jamás Ok
    for b1 in [true, false] {
        assert_ne!(decide(&mk(&[("A", true), ("B", true)]), 2, false, b1), Exit::Ok);
    }
    // I3 A3: ≥2 cosigs, 0 verificadas, claves ⇒ 17
    assert_eq!(decide(&mk(&[("A", false), ("B", false)]), 2, true, true), Exit::Quorum);
    // I4: Ok exige B1 + quórum de operadores distintos
    assert_eq!(decide(&mk(&[("A", true), ("A", true)]), 2, true, true), Exit::Quorum);
    assert_eq!(decide(&mk(&[("A", true), ("B", true)]), 2, true, false), Exit::Policy);
    assert_eq!(decide(&mk(&[("A", true), ("B", true)]), 2, true, true), Exit::Ok);
    // I14
    for ed in [true, false] { for pq in [true, false] {
        assert_eq!(double_sign_accept(ed, pq), ed && pq);
    }}
}
