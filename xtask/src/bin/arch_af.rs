//! Structural AF / E2E architecture gate (G1-G6 + G7-G11 + G12-G16 + G17-G19).
//!
//! D1 hardening: `closure()` fails explicitly when the subject crate is
//! missing from `cargo metadata` or when package-id parsing yields no names.
//! An empty closure is NEVER a PASS. No SKIP is counted as green.
//!
//! Scope note: `nx-mandate` and `nx-effects-adapters` remain Block 3 (T3.2)
//! deliverables not yet probed. `nx-effects` (Block 3A) IS probed from G17 on.
//! Do not add a missing crate to the subject list to make a gate green.

use serde_json::Value;
use std::collections::{HashMap, HashSet, VecDeque};
use std::process::Command;

type Result<T> = std::result::Result<T, String>;

/// Canonical package identity comes from `cargo metadata.packages`, never from
/// guessing the opaque `id` string format (which varies across cargo versions).
fn pkg_identity(id: &str) -> Result<(String, String)> {
    let tail = id.rsplit('#').next().unwrap_or(id);
    let (name, version) = tail
        .split_once('@')
        .or_else(|| tail.split_once(':'))
        .unwrap_or((tail, ""));
    if name.is_empty() || version.is_empty() {
        return Err(format!("cannot parse package name/version from id `{id}`"));
    }
    Ok((name.to_string(), version.to_string()))
}

struct Graph {
    /// package id -> (name, version)
    names: HashMap<String, (String, String)>,
    /// package id -> normal dependency package ids (dev/build excluded)
    adj: HashMap<String, Vec<String>>,
    /// workspace member package ids
    ws_members: HashSet<String>,
}

impl Graph {
    fn from_metadata() -> Result<Self> {
        let out = Command::new(env!("CARGO"))
            .args(["metadata", "--format-version", "1"])
            .output()
            .map_err(|e| format!("cargo metadata failed to launch: {e}"))?;
        if !out.status.success() {
            return Err(format!(
                "cargo metadata exited {:?}: {}",
                out.status.code(),
                String::from_utf8_lossy(&out.stderr)
            ));
        }
        let md: Value = serde_json::from_slice(&out.stdout)
            .map_err(|e| format!("invalid cargo metadata json: {e}"))?;
        let ws_members: HashSet<String> = md["workspace_members"]
            .as_array()
            .ok_or_else(|| "cargo metadata missing workspace_members".to_string())?
            .iter()
            .map(|v| {
                v.as_str()
                    .ok_or_else(|| "workspace_members entry is not a string".to_string())
                    .map(str::to_string)
            })
            .collect::<Result<HashSet<_>>>()?;
        let packages = md["packages"]
            .as_array()
            .ok_or_else(|| "cargo metadata missing packages".to_string())?;
        let mut names = HashMap::new();
        for p in packages {
            let id = p["id"]
                .as_str()
                .ok_or_else(|| "packages entry missing id".to_string())?
                .to_string();
            let name = p["name"]
                .as_str()
                .ok_or_else(|| format!("packages entry {id} missing name"))?
                .to_string();
            let version = p["version"]
                .as_str()
                .ok_or_else(|| format!("packages entry {id} missing version"))?
                .to_string();
            names.insert(id, (name, version));
        }
        let nodes = md["resolve"]["nodes"]
            .as_array()
            .ok_or_else(|| "cargo metadata missing resolve.nodes".to_string())?;
        let mut adj = HashMap::new();
        for n in nodes {
            let id = n["id"]
                .as_str()
                .ok_or_else(|| "resolve node missing id".to_string())?
                .to_string();
            if !names.contains_key(&id) {
                let _ = pkg_identity(&id)?;
                return Err(format!(
                    "resolve node `{id}` has no matching packages entry"
                ));
            }
            let deps: Vec<String> = n["deps"]
                .as_array()
                .ok_or_else(|| format!("node {id} missing deps"))?
                .iter()
                .filter(|d| {
                    d["dep_kinds"]
                        .as_array()
                        .map(|ks| ks.iter().any(|k| k["kind"].is_null()))
                        .unwrap_or(true)
                })
                .map(|d| {
                    d["pkg"]
                        .as_str()
                        .ok_or_else(|| format!("node {id} dep missing pkg"))
                        .map(str::to_string)
                })
                .collect::<Result<Vec<_>>>()?;
            adj.insert(id, deps);
        }
        Ok(Self {
            names,
            adj,
            ws_members,
        })
    }

    /// Workspace-only normal-dependency closure (matches `xtask/src/arch.rs`).
    fn workspace_closure(&self, root_name: &str) -> Result<HashSet<String>> {
        if !self
            .ws_members
            .iter()
            .any(|id| self.names.get(id).is_some_and(|(n, _)| n == root_name))
        {
            return Err(format!(
                "workspace subject crate `{root_name}` does NOT exist in cargo metadata"
            ));
        }
        let mut seen = HashSet::new();
        seen.insert(root_name.to_string());
        let mut queue = VecDeque::new();
        for id in &self.ws_members {
            if self.names.get(id).is_some_and(|(n, _)| n == root_name) {
                queue.push_back(id.clone());
            }
        }
        while let Some(id) = queue.pop_front() {
            if let Some(ds) = self.adj.get(&id) {
                for dep in ds {
                    if self.ws_members.contains(dep) {
                        let Some((dep_name, _)) = self.names.get(dep) else {
                            return Err(format!("workspace dep `{dep}` has no parsed name"));
                        };
                        if seen.insert(dep_name.clone()) {
                            queue.push_back(dep.clone());
                        }
                    }
                }
            }
        }
        Ok(seen)
    }

    fn has_crate(&self, root_name: &str) -> bool {
        self.names.values().any(|(n, _)| n == root_name)
    }

    /// Direct normal-dependency names of a subject crate (dev/build excluded).
    /// D1: returns Err if the subject is absent or ambiguous.
    fn direct_deps(&self, root_name: &str) -> Result<Vec<String>> {
        let roots: Vec<&String> = self
            .names
            .iter()
            .filter(|(_, (n, _))| n == root_name)
            .map(|(id, _)| id)
            .collect();
        if roots.is_empty() {
            return Err(format!(
                "subject crate `{root_name}` does NOT exist in cargo metadata"
            ));
        }
        if roots.len() > 1 {
            return Err(format!(
                "subject crate `{root_name}` is ambiguous ({} package ids)",
                roots.len()
            ));
        }
        let mut out = Vec::new();
        if let Some(ds) = self.adj.get(roots[0]) {
            for dep in ds {
                let Some((dep_name, _)) = self.names.get(dep) else {
                    return Err(format!("dependency `{dep}` has no parsed package name"));
                };
                out.push(dep_name.clone());
            }
        }
        Ok(out)
    }

    /// Normal-dependency closure INCLUDING the subject itself.
    /// D1: returns Err if the subject is absent, duplicated, or the BFS is empty.
    fn closure(&self, root_name: &str) -> Result<HashSet<String>> {
        let roots: Vec<&String> = self
            .names
            .iter()
            .filter(|(_, (n, _))| n == root_name)
            .map(|(id, _)| id)
            .collect();
        if roots.is_empty() {
            return Err(format!(
                "subject crate `{root_name}` does NOT exist in cargo metadata"
            ));
        }
        if roots.len() > 1 {
            return Err(format!(
                "subject crate `{root_name}` is ambiguous ({} package ids)",
                roots.len()
            ));
        }
        let mut seen = HashSet::new();
        seen.insert(root_name.to_string());
        let mut queue = VecDeque::from([roots[0].clone()]);
        while let Some(id) = queue.pop_front() {
            if let Some(ds) = self.adj.get(&id) {
                for dep in ds {
                    let Some((dep_name, _)) = self.names.get(dep) else {
                        return Err(format!(
                            "dependency `{dep}` of `{id}` has no parsed package name"
                        ));
                    };
                    if seen.insert(dep_name.clone()) {
                        queue.push_back(dep.clone());
                    }
                }
            }
        }
        if seen.is_empty() {
            return Err(format!("empty closure for subject crate `{root_name}`"));
        }
        Ok(seen)
    }

    fn versions_of(&self, name: &str) -> Vec<String> {
        self.names
            .values()
            .filter(|(n, _)| n == name)
            .map(|(_, v)| v.clone())
            .collect()
    }
}

const INFERENCE_ASYNC: [&str; 12] = [
    "nx-llm",
    "nx-agent-core",
    "nexus-agent",
    "strands",
    "tiktoken-rs",
    "tokenizers",
    "nexus-providers",
    "nexus-network",
    "nexus-browser",
    "chromiumoxide",
    "reqwest",
    "tokio",
];

fn main() {
    let graph = match Graph::from_metadata() {
        Ok(g) => g,
        Err(e) => {
            println!("[FAIL] G0/metadata: {e}");
            std::process::exit(1);
        }
    };
    let mut fail = 0usize;
    let mut gate = |id: &str, ok: bool, detail: String| {
        println!("[{}] {id}: {detail}", if ok { "PASS" } else { "FAIL" });
        if !ok {
            fail += 1;
        }
    };

    // G0: every checked subject must be proven to exist before any gate can pass.
    let subjects = [
        "nx-evidence-export",
        "nx-e2e",
        "nexus-sentinel",
        "nexus-gateway",
        "nexus-acp",
        "nx-effects",
    ];
    let missing: Vec<_> = subjects
        .iter()
        .filter(|s| !graph.has_crate(s))
        .copied()
        .collect();
    gate(
        "G0/subject-existence",
        missing.is_empty(),
        format!("checked={:?} missing={missing:?}", subjects),
    );

    // D1 negative control: a deliberately nonexistent crate MUST be rejected.
    let negative = graph.closure("nx-crate-that-does-not-exist");
    gate(
        "G0/nonexistent-crate-rejected",
        negative.is_err(),
        format!("result={negative:?}"),
    );

    // G1 / AF-A1 / I21: Block 2 export + E2E subjects have no inference/async.
    let mut g1_hits = Vec::new();
    let mut g1_ok = true;
    for subject in ["nx-evidence-export", "nx-e2e"] {
        match graph.closure(subject) {
            Ok(c) => {
                let hits: Vec<_> = c
                    .iter()
                    .filter(|n| INFERENCE_ASYNC.contains(&n.as_str()))
                    .cloned()
                    .collect();
                g1_hits.extend(hits);
            }
            Err(e) => {
                g1_ok = false;
                g1_hits.push(e);
            }
        }
    }
    gate(
        "G1/AF-A1/I21",
        g1_ok && g1_hits.is_empty(),
        format!("violations={g1_hits:?}"),
    );

    // G2 / I16: sentinel links no workspace capture/secrets crates
    // (re-expresses xtask/src/arch.rs::assert_sentinel_binary_linkage).
    // Third-party `reqwest` is present on the pre-existing OTLP export path;
    // it is reported explicitly rather than silently counted as a workspace hit.
    let (g2_ok, g2_detail) = match graph.workspace_closure("nexus-sentinel") {
        Ok(sent) => {
            let bad = ["nexus-network", "nexus-secrets", "nexus-browser"];
            let hits: Vec<_> = sent
                .iter()
                .filter(|n| bad.contains(&n.as_str()))
                .cloned()
                .collect();
            let otlp_reqwest = graph
                .closure("nexus-sentinel")
                .is_ok_and(|c| c.contains("reqwest"));
            (
                hits.is_empty(),
                format!(
                    "workspace_closure={} violations={hits:?}; third_party_reqwest_via_otlp={otlp_reqwest}",
                    sent.len()
                ),
            )
        }
        Err(e) => (false, e),
    };
    gate("G2/I16", g2_ok, g2_detail);

    // G3 / I23: protobuf 2.x absent (RUSTSEC-2024-0437).
    let pb2: Vec<_> = graph
        .versions_of("protobuf")
        .into_iter()
        .filter(|v| v.starts_with("2."))
        .collect();
    gate("G3/I23", pb2.is_empty(), format!("protobuf_2x={pb2:?}"));

    // G4 / I24: CMS ASN.1 stack alignment on the pinned der 0.7 generation.
    // Baseline has a second, independent der 0.8 generation via nexus-verify's
    // p256/p384/rsa path; it is reported here, not hidden.
    let mut ders: Vec<String> = graph
        .versions_of("der")
        .into_iter()
        .map(|v| v.split('.').take(2).collect::<Vec<_>>().join("."))
        .collect();
    ders.sort();
    ders.dedup();
    let cms_ok = graph
        .versions_of("cms")
        .iter()
        .all(|v| v.starts_with("0.2."))
        && graph.versions_of("spki").contains(&"0.7.3".to_string())
        && graph
            .versions_of("x509-cert")
            .iter()
            .all(|v| v.starts_with("0.2."))
        && ders.contains(&"0.7".to_string());
    gate(
        "G4/I24-cms-der-alignment",
        cms_ok,
        format!(
            "cms={:?} spki={:?} x509-cert={:?} der_generations={ders:?} (baseline also has der 0.8 via nexus-verify)",
            graph.versions_of("cms"),
            graph.versions_of("spki"),
            graph.versions_of("x509-cert")
        ),
    );

    // G5: forbid(unsafe_code) on Block 2 A0/export crates.
    let mut g5_missing = Vec::new();
    for (name, path) in [
        ("nx-evidence-export", "crates/nx-evidence-export/src/lib.rs"),
        ("nx-e2e", "crates/nx-e2e/src/lib.rs"),
    ] {
        match std::fs::read_to_string(path) {
            Ok(s) if s.contains("#![forbid(unsafe_code)]") => {}
            Ok(_) => g5_missing.push(format!("{name}: attribute absent")),
            Err(e) => g5_missing.push(format!("{name}: {e}")),
        }
    }
    gate(
        "G5/forbid-unsafe",
        g5_missing.is_empty(),
        format!("missing={g5_missing:?}"),
    );

    // G6 / I8: no key-injection API in export/e2e sources.
    let mut inject = Vec::new();
    for dir in ["crates/nx-evidence-export/src", "crates/nx-e2e/src"] {
        if let Ok(rd) = std::fs::read_dir(dir) {
            for f in rd.flatten() {
                if let Ok(s) = std::fs::read_to_string(f.path()) {
                    for pat in ["fn add_key", "fn set_key", "fn inject_key", "fn import_key"] {
                        if s.contains(pat) {
                            inject.push(format!("{:?}:{pat}", f.path()));
                        }
                    }
                }
            }
        } else {
            inject.push(format!("unreadable:{dir}"));
        }
    }
    gate("G6/I8", inject.is_empty(), format!("hits={inject:?}"));

    // G7 / AF-A1 adapters: nx-effects-adapters closure free of inference/async
    // (the crate is std puro por diseño; el async vive en el gateway).
    // [DEV-3C-6] Staged patch L7963-L7973 referenced a free `closure()` fn and a
    // `forbidden` local that do not exist in the hardened arch_af.rs; reconciled
    // against the real Graph::closure() (Result, D1: missing subject ⇒ Err ⇒ FAIL).
    let mut g7_ok = false;
    let g7_detail;
    match graph.closure("nx-effects-adapters") {
        Ok(c) => {
            let hits: Vec<_> = c
                .iter()
                .filter(|n| INFERENCE_ASYNC.contains(&n.as_str()))
                .cloned()
                .collect();
            g7_ok = hits.is_empty();
            g7_detail = format!("closure={} violations={hits:?}", c.len());
        }
        Err(e) => g7_detail = e,
    }
    gate("G7/AF-A1-adapters", g7_ok, g7_detail);

    // G8 / core-purity: the A0 core NEVER reaches the adapters.
    let mut g8_ok = false;
    let g8_detail;
    match graph.closure("nx-effects") {
        Ok(a0) => {
            g8_ok = !a0.contains("nx-effects-adapters");
            g8_detail =
                format!("nx-effects closure={} reaches_adapters={}", a0.len(), !g8_ok);
        }
        Err(e) => g8_detail = e,
    }
    gate("G8/core-purity", g8_ok, g8_detail);

    // G9 / mint-separation: the executor CANNOT mint authority.
    // [DEV-3C-7] Staged patch L9004-L9026 reconciled against Graph::closure()
    // (Result) per D1 hardening; missing subject ⇒ Err ⇒ FAIL, never vacuous PASS.
    let mut g9_ok = false;
    let g9_detail;
    match graph.closure("nx-effects") {
        Ok(a0) => {
            g9_ok = !a0.contains("nx-mandate");
            g9_detail =
                format!("nx-effects closure={} reaches_nx_mandate={}", a0.len(), !g9_ok);
        }
        Err(e) => g9_detail = e,
    }
    gate("G9/mint-separation", g9_ok, g9_detail);

    // G10 / no-effects-in-mandate: nx-mandate never executes effects.
    let mut exec_hits = Vec::new();
    let mut g10_dir_ok = false;
    if let Ok(rd) = std::fs::read_dir("crates/nx-mandate/src") {
        g10_dir_ok = true;
        for f in rd.flatten() {
            if let Ok(s) = std::fs::read_to_string(f.path()) {
                for pat in ["EffectTarget", "fn execute(", "fn commit(", "fn compensate("] {
                    if s.contains(pat) {
                        exec_hits.push(format!("{:?}:{pat}", f.path()));
                    }
                }
            }
        }
    }
    if !g10_dir_ok {
        exec_hits.push("unreadable:crates/nx-mandate/src".into());
    }
    gate(
        "G10/no-effects-in-mandate",
        exec_hits.is_empty(),
        format!("{exec_hits:?}"),
    );

    // G11 / crypto-by-port: WebAuthn crypto lives outside the nx-mandate core.
    let mut g11_ok = false;
    let g11_detail;
    match graph.closure("nx-mandate") {
        Ok(core) => {
            let crypto_hits: Vec<_> = core
                .iter()
                .filter(|n| {
                    ["p256", "ring", "webauthn-rs", "webauthn-rs-core", "k256"]
                        .contains(&n.as_str())
                })
                .cloned()
                .collect();
            g11_ok = crypto_hits.is_empty();
            g11_detail = format!("closure={} crypto_hits={crypto_hits:?}", core.len());
        }
        Err(e) => g11_detail = e,
    }
    gate("G11/crypto-by-port", g11_ok, g11_detail);

    // G12 / export-purity: nx-evidence-export closure free of inference/async.
    let mut g12_ok = false;
    let g12_detail;
    match graph.closure("nx-evidence-export") {
        Ok(c) => {
            let hits: Vec<_> = c
                .iter()
                .filter(|n| INFERENCE_ASYNC.contains(&n.as_str()))
                .cloned()
                .collect();
            g12_ok = hits.is_empty();
            g12_detail = format!("closure={} violations={hits:?}", c.len());
        }
        Err(e) => g12_detail = e,
    }
    gate("G12/export-purity", g12_ok, g12_detail);

    // G13 / e2e-not-shipped: nx-e2e is test-only; shipped binaries do not link it.
    let mut shipped = HashSet::new();
    let mut g13_err = None;
    for root in ["nexus-gateway", "nexus-sentinel"] {
        match graph.closure(root) {
            Ok(c) => shipped.extend(c),
            Err(e) => g13_err = Some(e),
        }
    }
    gate(
        "G13/e2e-not-shipped",
        g13_err.is_none() && !shipped.contains("nx-e2e"),
        format!("shipped_closure={} err={g13_err:?}", shipped.len()),
    );

    // G14 / C1: RFC 9162 mth() and regression property must be present.
    let merkle =
        std::fs::read_to_string("crates/nx-evidence-export/src/merkle.rs").unwrap_or_default();
    let props = std::fs::read_to_string("crates/nx-evidence-export/tests/merkle_props.rs")
        .unwrap_or_default();
    let c1_tokens = [
        "fn split",
        "fn mth",
        "fn audit_path",
        "fn verify_inclusion",
        "fn empty_root",
    ];
    let c1_ok =
        c1_tokens.iter().all(|t| merkle.contains(t)) && props.contains("three_leaves_not_pairwise");
    gate(
        "G14/C1-rfc9162",
        c1_ok,
        "split/mth/audit_path/verify_inclusion/empty_root + three_leaves_not_pairwise".into(),
    );

    // G15 / C2: real E2E test stays ignored and feature-gated; doubles are separate.
    let real = std::fs::read_to_string("crates/nx-e2e/tests/e2e_real.rs").unwrap_or_default();
    gate(
        "G15/C2-real-e2e-gated",
        real.contains("#[ignore") && real.contains("real-wiring"),
        "e2e_real.rs is #[ignore] + real-wiring gated".into(),
    );

    // G17 / A0 boundary: nx-effects closure free of inference/async crates.
    // The crate's Cargo.toml carries an explicit PROHIBIDO list; this gate
    // enforces it structurally via the dependency closure.
    let mut g17_ok = false;
    let g17_detail;
    match graph.closure("nx-effects") {
        Ok(c) => {
            let hits: Vec<_> = c
                .iter()
                .filter(|n| INFERENCE_ASYNC.contains(&n.as_str()))
                .cloned()
                .collect();
            g17_ok = hits.is_empty();
            g17_detail = format!("closure={} violations={hits:?}", c.len());
        }
        Err(e) => g17_detail = e,
    }
    gate("G17/A0-boundary", g17_ok, g17_detail);

    // G18 / A0 purity: nx-effects DIRECT normal deps limited to the approved set.
    // Transitive deps (serde_core, syn, quote, ...) are not checked here; G17
    // already enforces the inference/async boundary on the full closure. This gate
    // catches a forbidden DIRECT dep sneaking in even if not in INFERENCE_ASYNC.
    let approved_nx_effects: HashSet<&str> = ["serde", "serde_json", "thiserror", "sha2", "base64"]
        .into_iter()
        .collect();
    let mut g18_ok = false;
    let g18_detail;
    match graph.direct_deps("nx-effects") {
        Ok(d) => {
            let extra: Vec<_> = d
                .iter()
                .filter(|n| !approved_nx_effects.contains(n.as_str()))
                .cloned()
                .collect();
            g18_ok = extra.is_empty();
            g18_detail = format!("direct_deps={d:?} non_approved={extra:?}");
        }
        Err(e) => g18_detail = e,
    }
    gate("G18/A0-purity", g18_ok, g18_detail);

    // G19 / forbid(unsafe_code) on nx-effects (A0 executor must be safe Rust).
    let nx_lib = std::fs::read_to_string("crates/nx-effects/src/lib.rs").unwrap_or_default();
    gate(
        "G19/forbid-unsafe",
        nx_lib.contains("#![forbid(unsafe_code)]"),
        "crates/nx-effects/src/lib.rs must carry #![forbid(unsafe_code)]".into(),
    );

    std::process::exit(if fail == 0 { 0 } else { 1 });
}
