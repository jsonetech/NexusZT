use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{bail, Context, Result};
use serde_json::Value;
use sha2::{Digest, Sha256};

const STARTUP_TIMEOUT: &str = "45";
const DEFAULT_TIMEOUT: &str = "90";
const TEST_TIMEOUT: &str = "300";
const CANCEL_PROMPT: &str = "Run a long cancelable background task";
const KEY_REQUIREMENTS: [&str; 5] = [
    "ACP-CANCEL-001",
    "ACP-CANCEL-002",
    "ACP-JSONRPC-007",
    "ACP-PERM-001",
    "ACP-PERM-002",
];

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Lane {
    A,
    B,
    C,
}

impl Lane {
    fn name(self) -> &'static str {
        match self {
            Self::A => "A",
            Self::B => "B",
            Self::C => "C",
        }
    }

    fn report_file(self) -> &'static str {
        match self {
            Self::A => "report-A.json",
            Self::B => "report-B.json",
            Self::C => "report-C.json",
        }
    }
}

pub fn parse_lanes(input: &str) -> Result<Vec<Lane>> {
    let mut lanes = Vec::new();
    for raw in input.split(',').map(str::trim).filter(|s| !s.is_empty()) {
        let lane = match raw.to_ascii_uppercase().as_str() {
            "A" => Lane::A,
            "B" => Lane::B,
            "C" => Lane::C,
            other => bail!("invalid TCK lane '{other}'; expected A, B, or C"),
        };
        if !lanes.contains(&lane) {
            lanes.push(lane);
        }
    }
    if lanes.is_empty() {
        bail!("at least one TCK lane is required (A, B, C)");
    }
    Ok(lanes)
}

#[derive(Clone, Debug)]
pub struct TckOptions {
    pub tck_tag: String,
    pub auth_method: Option<String>,
    pub out_dir: PathBuf,
    pub filter: Option<String>,
    pub cache_lane_a: bool,
}

impl Default for TckOptions {
    fn default() -> Self {
        Self {
            tck_tag: "v0.5.0".to_owned(),
            auth_method: None,
            out_dir: PathBuf::from("target/tck-reports"),
            filter: None,
            cache_lane_a: false,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CommandSpec {
    pub program: String,
    pub args: Vec<String>,
    pub current_dir: PathBuf,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CommandOutput {
    pub code: i32,
    pub stdout: String,
    pub stderr: String,
}

#[derive(Debug, Default, Eq, PartialEq)]
pub struct ReportAnalysis {
    pub regressions: Vec<String>,
    pub b_skipped: usize,
    pub c_skipped: usize,
}

#[allow(dead_code)] // Used by the xtask binary; integration tests include this file as a module.
pub fn run_tck(lanes: &str, agent_command: &str, options: TckOptions) -> Result<()> {
    let lanes = parse_lanes(lanes)?;
    if agent_command.trim().is_empty() {
        bail!("--agent must not be empty");
    }
    let work_dir = std::env::current_dir().context("failed to determine current directory")?;

    run_status(
        &CommandSpec {
            program: "cargo".to_owned(),
            args: vec![
                "build".to_owned(),
                "--release".to_owned(),
                "-p".to_owned(),
                "nexus-acp-nexus".to_owned(),
                "--bin".to_owned(),
                "nexus-acp-proxy".to_owned(),
            ],
            current_dir: work_dir.clone(),
        },
        "failed to build nexus-acp-proxy",
    )?;

    run_status(
        &CommandSpec {
            program: "uv".to_owned(),
            args: vec![
                "tool".to_owned(),
                "install".to_owned(),
                "--force".to_owned(),
                format!(
                    "git+https://github.com/agentclientprotocol/acp-tck@{}",
                    options.tck_tag
                ),
            ],
            current_dir: work_dir.clone(),
        },
        "failed to install acp-tck via uv",
    )?;

    let proxy_bin = work_dir
        .join("target")
        .join("release")
        .join(format!("nexus-acp-proxy{}", std::env::consts::EXE_SUFFIX));

    let lane_names: Vec<&str> = lanes.iter().map(|l| l.name()).collect();
    for lane_name in &lane_names {
        println!("=== TCX Lane {lane_name} ===");
    }

    execute_lanes_with(
        &lanes,
        agent_command,
        &options,
        &work_dir,
        &proxy_bin,
        &run_command,
    )
}

#[allow(dead_code)] // Used by the xtask binary; integration tests include this file as a module.
fn run_status(spec: &CommandSpec, message: &str) -> Result<()> {
    let output = run_command(spec)?;
    print_lane_output("setup", &output);
    if output.code != 0 {
        bail!("{message} (exit {})", output.code);
    }
    Ok(())
}

#[allow(dead_code)] // Used by the xtask binary; integration tests include this file as a module.
fn run_command(spec: &CommandSpec) -> Result<CommandOutput> {
    let output = Command::new(&spec.program)
        .args(&spec.args)
        .current_dir(&spec.current_dir)
        .output()
        .with_context(|| format!("failed to spawn {}", spec.program))?;
    Ok(CommandOutput {
        code: output.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
    })
}

fn posix(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

fn lane_spec(
    lane: Lane,
    agent_command: &str,
    options: &TckOptions,
    work_dir: &Path,
    proxy_bin: &Path,
) -> Result<CommandSpec> {
    let mut args = vec![
        "--report-json".to_owned(),
        posix(&options.out_dir.join(lane.report_file())),
        "--startup-timeout".to_owned(),
        STARTUP_TIMEOUT.to_owned(),
        "--timeout".to_owned(),
        DEFAULT_TIMEOUT.to_owned(),
        "--test-timeout".to_owned(),
        TEST_TIMEOUT.to_owned(),
        "--cancel-prompt".to_owned(),
        CANCEL_PROMPT.to_owned(),
    ];
    if let Some(auth) = &options.auth_method {
        args.push("--auth-method".to_owned());
        args.push(auth.clone());
    }
    if let Some(filter) = &options.filter {
        args.push("-k".to_owned());
        args.push(filter.clone());
    }
    args.push("--".to_owned());
    match lane {
        Lane::A => {
            let agent_args = shell_words::split(agent_command)
                .map_err(|error| anyhow::anyhow!("invalid --agent command: {error}"))?;
            args.extend(agent_args);
        }
        Lane::B => {
            args.push("agent-client-protocol-conductor".to_owned());
            args.push("agent".to_owned());
            args.push(agent_command.to_owned());
        }
        Lane::C => {
            args.push("agent-client-protocol-conductor".to_owned());
            args.push("agent".to_owned());
            args.push(posix(proxy_bin));
            args.push(agent_command.to_owned());
        }
    }
    Ok(CommandSpec {
        program: "acp-tck".to_owned(),
        args,
        current_dir: work_dir.to_path_buf(),
    })
}

pub fn lockfile_version(lockfile: &str, package: &str) -> Option<String> {
    let mut in_package = false;
    for line in lockfile.lines() {
        let trimmed = line.trim();
        if trimmed == "[[package]]" {
            in_package = false;
        } else if trimmed == format!("name = \"{package}\"") {
            in_package = true;
        } else if in_package && trimmed.starts_with("version = \"") {
            return trimmed
                .strip_prefix("version = \"")
                .and_then(|v| v.strip_suffix('"'))
                .map(str::to_owned);
        }
    }
    None
}

fn agent_cache_key(agent_command: &str, options: &TckOptions, work_dir: &Path) -> Result<String> {
    let agent_path = Path::new(agent_command);
    let agent_hash = if agent_path.is_file() {
        let bytes = fs::read(agent_path)
            .with_context(|| format!("failed to read agent binary {}", agent_path.display()))?;
        Sha256::digest(bytes)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>()
    } else {
        agent_command.to_owned()
    };
    let lockfile = fs::read_to_string(work_dir.join("Cargo.lock"))
        .context("failed to read Cargo.lock for lane A cache key")?;
    let sdk = lockfile_version(&lockfile, "agent-client-protocol").unwrap_or_default();
    let schema = lockfile_version(&lockfile, "agent-client-protocol-schema").unwrap_or_default();
    Ok(format!(
        "{agent_hash}|{}|{sdk}|{schema}|{}",
        options.tck_tag,
        options.filter.as_deref().unwrap_or_default()
    ))
}

pub fn execute_lanes_with<F>(
    lanes: &[Lane],
    agent_command: &str,
    options: &TckOptions,
    work_dir: &Path,
    proxy_bin: &Path,
    runner: &F,
) -> Result<()>
where
    F: Fn(&CommandSpec) -> Result<CommandOutput> + Sync,
{
    fs::create_dir_all(&options.out_dir)
        .with_context(|| format!("failed to create {}", options.out_dir.display()))?;
    let cache_file = options.out_dir.join("lane-a-cache.txt");
    let cache_key = agent_cache_key(agent_command, options, work_dir)?;
    let lane_a_cached = options.cache_lane_a
        && lanes.contains(&Lane::A)
        && options.out_dir.join(Lane::A.report_file()).is_file()
        && fs::read_to_string(&cache_file)
            .map(|cached| cached.trim() == cache_key)
            .unwrap_or(false);
    if lane_a_cached {
        println!("=== Lane A: cached report reused");
    }

    let mut outcomes = BTreeMap::new();
    let spec_a = lanes
        .contains(&Lane::A)
        .then(|| lane_spec(Lane::A, agent_command, options, work_dir, proxy_bin))
        .transpose()?;
    let spec_b = lanes
        .contains(&Lane::B)
        .then(|| lane_spec(Lane::B, agent_command, options, work_dir, proxy_bin))
        .transpose()?;
    if !lane_a_cached {
        match (spec_a, spec_b) {
            (Some(a), Some(b)) => {
                let (out_a, out_b) = std::thread::scope(|scope| {
                    let job_a = scope.spawn(|| runner(&a));
                    let job_b = scope.spawn(|| runner(&b));
                    (job_a.join(), job_b.join())
                });
                outcomes.insert(
                    Lane::A,
                    out_a.map_err(|_| anyhow::anyhow!("lane A worker panicked"))??,
                );
                outcomes.insert(
                    Lane::B,
                    out_b.map_err(|_| anyhow::anyhow!("lane B worker panicked"))??,
                );
            }
            (Some(a), None) => {
                outcomes.insert(Lane::A, runner(&a)?);
            }
            (None, Some(b)) => {
                outcomes.insert(Lane::B, runner(&b)?);
            }
            (None, None) => {}
        }
    } else if let Some(b) = spec_b {
        outcomes.insert(Lane::B, runner(&b)?);
    }
    if lanes.contains(&Lane::C) {
        let spec_c = lane_spec(Lane::C, agent_command, options, work_dir, proxy_bin)?;
        outcomes.insert(Lane::C, runner(&spec_c)?);
    }

    let mut failed = Vec::new();
    for (lane, output) in &outcomes {
        print_lane_output(lane.name(), output);
        if output.code != 0 {
            failed.push(format!("{}(exit {})", lane.name(), output.code));
        }
    }
    if !failed.is_empty() {
        bail!("acp-tck lane failures: {}", failed.join(", "));
    }

    if lanes.contains(&Lane::A) && !lane_a_cached {
        fs::write(&cache_file, format!("{cache_key}\n"))
            .with_context(|| format!("failed to write {}", cache_file.display()))?;
    }

    if [Lane::A, Lane::B, Lane::C]
        .iter()
        .all(|lane| lanes.contains(lane))
    {
        analyze_reports(&options.out_dir)?;
    } else {
        println!("B -> C regression diff skipped: requires lanes A, B, and C");
    }
    Ok(())
}

fn print_lane_output(label: &str, output: &CommandOutput) {
    let status = if output.code == 0 { "PASS" } else { "FAIL" };
    println!(
        "{} Lane {} (exit {}) [{}]",
        "=".repeat(10),
        label,
        output.code,
        status
    );
    if !output.stdout.trim().is_empty() {
        println!("{}", output.stdout.trim_end());
    }
    if !output.stderr.trim().is_empty() {
        eprintln!("{}", output.stderr.trim_end());
    }
}

fn load_report(out_dir: &Path, lane: Lane) -> Result<Value> {
    let path = out_dir.join(lane.report_file());
    let bytes = fs::read(&path)
        .with_context(|| format!("missing lane {} report {}", lane.name(), path.display()))?;
    serde_json::from_slice(&bytes).with_context(|| format!("invalid JSON in {}", path.display()))
}

fn status_map(report: &Value) -> BTreeMap<String, String> {
    report
        .get("requirements")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|req| {
            Some((
                req.get("id")?.as_str()?.to_owned(),
                req.get("status")?.as_str()?.to_owned(),
            ))
        })
        .collect()
}

pub fn analyze_values(a: &Value, b: &Value, c: &Value) -> Result<ReportAnalysis> {
    let versions: BTreeSet<(String, String)> = [a, b, c]
        .into_iter()
        .map(|report| {
            (
                report
                    .get("tck_version")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_owned(),
                report
                    .get("schema_revision")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_owned(),
            )
        })
        .collect();
    if versions.len() != 1
        || versions
            .iter()
            .any(|(version, schema)| version.is_empty() || schema.is_empty())
    {
        bail!("lanes report missing or different tck_version/schema_revision tuples: {versions:?}");
    }

    let map_b = status_map(b);
    let map_c = status_map(c);
    let regressions = map_b
        .iter()
        .filter(|(id, status_b)| {
            status_b.as_str() == "PASS" && map_c.get(*id).map(String::as_str) == Some("FAIL")
        })
        .map(|(id, _)| id.clone())
        .collect::<Vec<_>>();
    let count_skips = |map: &BTreeMap<String, String>| {
        map.values()
            .filter(|status| status.as_str() == "SKIPPED")
            .count()
    };
    Ok(ReportAnalysis {
        regressions,
        b_skipped: count_skips(&map_b),
        c_skipped: count_skips(&map_c),
    })
}

fn analyze_reports(out_dir: &Path) -> Result<()> {
    let a = load_report(out_dir, Lane::A)?;
    let b = load_report(out_dir, Lane::B)?;
    let c = load_report(out_dir, Lane::C)?;
    let analysis = analyze_values(&a, &b, &c)?;

    for (lane, report) in [(Lane::A, &a), (Lane::B, &b), (Lane::C, &c)] {
        let conformant = report
            .pointer("/verdict/conformant")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let tiers = report
            .pointer("/verdict/tier_counts")
            .cloned()
            .unwrap_or_else(|| Value::Object(Default::default()));
        println!(
            "Lane {}: conformant={} tier_counts={}",
            lane.name(),
            conformant,
            tiers
        );
    }
    println!("\nKey requirements:");
    for id in KEY_REQUIREMENTS {
        let format_status = |report: &Value| {
            status_map(report)
                .get(id)
                .cloned()
                .unwrap_or_else(|| "N/A".to_owned())
        };
        println!(
            "  {:18} A: {} B: {} C: {}",
            id,
            format_status(&a),
            format_status(&b),
            format_status(&c)
        );
    }

    let mut slowest = c
        .get("requirements")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|req| req.get("tests")?.as_array())
        .flatten()
        .filter_map(|test| {
            Some((
                test.get("duration_s")?.as_f64()?,
                test.get("nodeid")?.as_str()?.to_owned(),
            ))
        })
        .collect::<Vec<_>>();
    slowest.sort_by(|left, right| {
        right
            .0
            .partial_cmp(&left.0)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    println!("\nTop 3 slowest tests (Lane C):");
    for (duration, nodeid) in slowest.into_iter().take(3) {
        println!("  {duration:.3}s  {nodeid}");
    }

    println!("\n{}", "=".repeat(60));
    if !analysis.regressions.is_empty() {
        bail!(
            "REGRESSION: {} requirement(s) PASS in Lane B but FAIL in Lane C: {}",
            analysis.regressions.len(),
            analysis.regressions.join(", ")
        );
    }
    if analysis.c_skipped > analysis.b_skipped {
        bail!(
            "REGRESSION: skipped requirements increased B={} -> C={}",
            analysis.b_skipped,
            analysis.c_skipped
        );
    }
    println!(
        "PASS: no B->C regressions (skipped B={} C={})",
        analysis.b_skipped, analysis.c_skipped
    );
    Ok(())
}
