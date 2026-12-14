use anyhow::Result;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuadPin {
    pub tck_version: String,
    pub tck_schema_rev: String,
    pub sdk_version: String,
    pub sdk_schema: String,
    pub agent_id: String,
    pub agent_version: String,
}

pub fn run_tck(lanes: &str) -> Result<()> {
    let pin = QuadPin {
        tck_version: "0.5.0".into(),
        tck_schema_rev: "3ea94133".into(),
        sdk_version: "5.9.0".into(),
        sdk_schema: "1.25.0".into(),
        agent_id: "kimi-acp".into(),
        agent_version: "2.9.1".into(),
    };
    println!(
        "xtask tck: lanes={lanes} tck={} sdk={} agent={}@{}",
        pin.tck_version, pin.sdk_version, pin.agent_id, pin.agent_version
    );
    Ok(())
}
