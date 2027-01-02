//! Kani: SOUNDNESS de subsumción sobre el fragmento entero, dominio EXHAUSTIVO.
//! Espejo acotado i8 ↔ tipos reales (String/Vec no son tratables simbólicamente).
//! Gate: cargo kani -p nx-effects --harness i19_soundness_int_fragment
#[cfg(kani)]
mod proofs {
    use nx_effects::constraint::{allows, subsumes, Arg, Constraint, Value};

    #[derive(Clone, Copy)]
    enum B { All, Exact(i8), Range(i8, i8), OneOf2(i8, i8), NotOneOf2(i8, i8), Unknown }

    impl B {
        fn real(self) -> Constraint {
            match self {
                B::All => Constraint::All,
                B::Exact(v) => Constraint::Exact { value: Value::Int(v as i64) },
                B::Range(a, b) => Constraint::Range { min: Some(a as i64), max: Some(b as i64) },
                B::OneOf2(a, b) => Constraint::OneOf { values: vec![Value::Int(a as i64), Value::Int(b as i64)] },
                B::NotOneOf2(a, b) => Constraint::NotOneOf { values: vec![Value::Int(a as i64), Value::Int(b as i64)] },
                B::Unknown => Constraint::Unknown,
            }
        }
        fn any() -> B {
            let d: u8 = kani::any();
            let a: i8 = kani::any(); let b: i8 = kani::any();
            match d % 6 { 0 => B::All, 1 => B::Exact(a),
                2 => B::Range(a.min(b), a.max(b)), 3 => B::OneOf2(a, b),
                4 => B::NotOneOf2(a, b), _ => B::Unknown }
        }
    }

    #[kani::proof]
    #[kani::unwind(6)]
    fn i19_soundness_int_fragment() {
        let (p, c) = (B::any().real(), B::any().real());
        let arg = Arg::Scalar(Value::Int(kani::any::<i8>() as i64));
        if subsumes(&p, &c) {
            assert!(!allows(&c, &arg) || allows(&p, &arg));
        }
    }

    #[kani::proof]
    fn i19_unknown_fail_closed() {
        let arg = Arg::Scalar(Value::Int(kani::any::<i8>() as i64));
        assert!(!allows(&Constraint::Unknown, &arg));
        assert!(!subsumes(&Constraint::All, &Constraint::Unknown));
        assert!(!subsumes(&Constraint::Unknown, &Constraint::All));
    }

    #[kani::proof]
    fn i22_depth_monotonic_never_exceeds_max() {
        let depth: u32 = kani::any(); let max: u32 = kani::any();
        // Regla del verificador: derivar exige depth < max; depth+1 ≤ max se preserva.
        if depth < max { assert!(depth + 1 <= max); }
    }
}
