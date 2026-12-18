#[allow(dead_code)]
#[path = "../src/lib.rs"]
mod xtask;

use std::path::PathBuf;

fn platform_source(content: &str) -> Vec<(PathBuf, String)> {
    vec![(
        PathBuf::from("crates/nx-platform/src/lib.rs"),
        content.to_owned(),
    )]
}

#[test]
fn rejects_platform_crate_claiming_t2_without_real_detection() {
    let sources = platform_source(
        r#"
impl EnforcementPort for FakePlatform {
    fn probe(&self) -> Result<Tier, ProbeError> {
        Ok(Tier::T2)
    }
}
"#,
    );

    let error = xtask::arch::check_platform_probe_claims(&sources)
        .expect_err("hardcoded Tier::T2 probe() must be rejected");
    assert!(
        error.to_string().contains("Tier::T2/T3"),
        "unexpected error message: {error}"
    );
}

#[test]
fn rejects_platform_crate_claiming_t3_without_real_detection() {
    let sources = platform_source(
        r#"
impl EnforcementPort for FakePlatform {
    fn probe(&self) -> Result<Tier, ProbeError> {
        Ok(Tier::T3)
    }
}
"#,
    );

    let error = xtask::arch::check_platform_probe_claims(&sources)
        .expect_err("hardcoded Tier::T3 probe() must be rejected");
    assert!(
        error.to_string().contains("Tier::T2/T3"),
        "unexpected error message: {error}"
    );
}

#[test]
fn accepts_platform_crate_claiming_t2_with_real_detection() {
    let sources = platform_source(
        r#"
impl EnforcementPort for NativeE2Enforcer {
    fn probe(&self) -> Result<Tier, ProbeError> {
        if real_e2_mechanism_active() {
            Ok(Tier::T2)
        } else {
            Ok(Tier::T0)
        }
    }
}
"#,
    );

    xtask::arch::check_platform_probe_claims(&sources)
        .expect("Tier::T2 with real detection must pass");
}

#[test]
fn accepts_platform_crate_stub_mode_t0_t1_only() {
    let sources = platform_source(
        r#"
impl EnforcementPort for ProtocolEnforcer {
    fn probe(&self) -> Result<Tier, ProbeError> {
        if POLICY_ENFORCEMENT_CAPABILITY.load(Ordering::Acquire) {
            Ok(Tier::T1)
        } else {
            Ok(Tier::T0)
        }
    }
}
"#,
    );

    xtask::arch::check_platform_probe_claims(&sources)
        .expect("T0/T1 stub mode must pass (warning only)");
}

#[test]
fn accepts_platform_source_without_probe() {
    let sources = platform_source(
        r#"
pub struct FakePlatform;

impl FakePlatform {
    pub fn new() -> Self {
        Self
    }
}
"#,
    );

    xtask::arch::check_platform_probe_claims(&sources).expect("source without probe() must pass");
}
