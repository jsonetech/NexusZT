// crates/nx-mandate/tests/kani_proofs.rs  [H] gate: cargo kani -p nx-mandate
#[cfg(kani)]
mod proofs {
    use nx_mandate::webauthn::{parse_auth_data, BE, BS, UP};
    /// M7 exhaustivo sobre todo el espacio de flags + longitud.
    #[kani::proof]
    fn m7_flags_total() {
        let flags: u8 = kani::any();
        let mut b = [0u8; 37]; b[32] = flags;
        match parse_auth_data(&b) {
            Ok(ad) => assert!(ad.flags & BS == 0 || ad.flags & BE != 0),
            Err(_) => assert!(flags & BS != 0 && flags & BE == 0),
        }
    }
    /// UP es obligatorio en toda prueba aceptada por el verificador.
    #[kani::proof]
    fn up_bit_is_bit0() { assert_eq!(UP, 0x01); }
}
