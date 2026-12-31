use anyhow::{bail, Context, Result};
use cargo_metadata::{Metadata, MetadataCommand, Package};
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};

/// Forbidden byte tokens for the ARTEX clean-room license guard (roadmap
/// §2.4 / §10). Matched case-insensitively against every file under
/// `crates/nexus-artex-*/`:
///
/// - `autumn-27` — the ARTEX copyright holder and its Go module path token
///   (`github.com/Autumn-27/artex`), so both the import path and any
///   copyright header carrying the holder name are caught.
/// - `github.com/baarai` — the upstream ARTEX repository host/path.
/// - `spdx-license-identifier: agpl` — any AGPL SPDX identifier (all AGPL
///   variants share this prefix); AGPL is banned workspace-wide by `deny.toml`
///   and must never appear inside a NexusZT crate.
const ARTEX_FORBIDDEN_TOKENS: [&str; 3] = [
    "autumn-27",
    "github.com/baarai",
    "spdx-license-identifier: agpl",
];

pub fn run_all() -> Result<()> {
    let meta = MetadataCommand::new()
        .no_deps()
        .exec()
        .context("failed to run cargo metadata --no-deps")?;
    let full_meta = MetadataCommand::new()
        .exec()
        .context("failed to run cargo metadata")?;

    assert_workspace_acyclic(&full_meta)?;
    assert_sentinel_binary_linkage(&full_meta)?;
    assert_no_deps(
        &full_meta,
        "nexus-acp",
        &[
            "agent-client-protocol",
            "axum",
            "tower",
            "hyper",
            "sqlx",
            "rusqlite",
            "tokio",
            "aya",
            "windows",
            "core-foundation",
            "nix",
        ],
    )?;

    assert_libs_isolated(&meta)?;
    assert_single_platform_crate(&meta)?;
    assert_no_platform_mechanism_claims(&meta)?;
    assert_binsec_eligible(&full_meta, "nx-crypto-ct")?;
    for crate_name in ["nx-crypto-ct", "nx-assurance"] {
        assert_crate_root_no_std(&meta, crate_name)?;
        assert_no_std_paths(&meta, crate_name)?;
    }
    assert_no_artex_license_contamination(&full_meta)?;

    println!("xtask arch: all purity assertions passed");
    Ok(())
}

/// ARTEX clean-room license guard (roadmap ART-0-03, §2.4 / §10).
///
/// Fails when any file under `crates/nexus-artex-*/` carries an ARTEX
/// copyright header, an ARTEX import path (`github.com/Autumn-27/artex`),
/// an upstream-repository reference, or an AGPL SPDX identifier. Passes
/// trivially while no `nexus-artex-*` crate exists yet.
fn assert_no_artex_license_contamination(meta: &Metadata) -> Result<()> {
    let crates_dir = meta.workspace_root.as_std_path().join("crates");
    let mut scanned_dirs = 0_usize;
    let mut scanned_files = 0_usize;

    let entries = match std::fs::read_dir(&crates_dir) {
        Ok(entries) => entries,
        Err(_) => {
            // No `crates/` directory at all: nothing to scan.
            println!("xtask arch: license guard: no `crates/` directory; nothing to scan");
            return Ok(());
        }
    };

    let mut artex_dirs: Vec<PathBuf> = Vec::new();
    for entry in entries {
        let entry = entry.context("failed to read a `crates/` directory entry")?;
        let path = entry.path();
        let is_dir = std::fs::metadata(&path)
            .with_context(|| format!("failed to inspect `{}`", path.display()))?
            .is_dir();
        if !is_dir {
            continue;
        }
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if name.starts_with("nexus-artex-") {
            artex_dirs.push(path);
        }
    }
    artex_dirs.sort();

    for dir in &artex_dirs {
        scanned_dirs += 1;
        let mut files = Vec::new();
        collect_all_files(dir, &mut files).with_context(|| {
            format!(
                "failed to enumerate `{}` for the license guard",
                dir.display()
            )
        })?;
        for file in files {
            scanned_files += 1;
            let content = std::fs::read(&file).with_context(|| {
                format!("failed to read `{}` for the license guard", file.display())
            })?;
            if let Some(reason) = artex_license_violation(&content) {
                bail!(
                    "license contamination violation: `{}` under `crates/nexus-artex-*/` {}",
                    file.display(),
                    reason
                );
            }
        }
    }

    if scanned_dirs == 0 {
        println!(
            "xtask arch: license guard: no `crates/nexus-artex-*/` crates found; guard trivially satisfied"
        );
    } else {
        println!(
            "xtask arch: license guard: scanned {scanned_files} file(s) under {scanned_dirs} `nexus-artex-*` crate(s); no ARTEX copyright, import path, or AGPL identifier found"
        );
    }
    Ok(())
}

/// Returns `Some(reason)` when `content` carries an ARTEX copyright header,
/// an ARTEX/upstream import path, or an AGPL SPDX identifier; `None` when the
/// content is clean. Pure and side-effect free so it is unit-testable.
///
/// All tokens are ASCII, so the scan lowercases the content lossily and
/// searches the text; non-UTF-8 files are handled without error.
pub(crate) fn artex_license_violation(content: &[u8]) -> Option<String> {
    let lowered = String::from_utf8_lossy(content).to_ascii_lowercase();

    for token in ARTEX_FORBIDDEN_TOKENS {
        if lowered.contains(token) {
            return Some(format!("contains the forbidden token `{token}`"));
        }
    }

    // Line-level check: a copyright notice naming ARTEX (in any comment style,
    // including SPDX-adjacent headers and block comments). Lowercasing does
    // not change the line structure, so line numbers are preserved.
    for (index, line) in lowered.lines().enumerate() {
        if line.contains("copyright") && line.contains("artex") {
            return Some(format!(
                "line {} carries an ARTEX copyright header",
                index + 1
            ));
        }
    }

    None
}

fn collect_all_files(dir: &Path, files: &mut Vec<PathBuf>) -> Result<()> {
    for entry in std::fs::read_dir(dir)
        .with_context(|| format!("failed to read directory `{}`", dir.display()))?
    {
        let entry = entry.with_context(|| {
            format!("failed to read a directory entry under `{}`", dir.display())
        })?;
        let path = entry.path();
        let metadata = std::fs::metadata(&path)
            .with_context(|| format!("failed to inspect path `{}`", path.display()))?;
        if metadata.is_dir() {
            collect_all_files(&path, files)?;
        } else if metadata.is_file() {
            files.push(path);
        }
    }
    Ok(())
}

fn find_pkg<'a>(meta: &'a Metadata, name: &str) -> Option<&'a Package> {
    meta.packages.iter().find(|p| p.name == name)
}

fn assert_crate_root_no_std(meta: &Metadata, crate_name: &str) -> Result<()> {
    let package = find_pkg(meta, crate_name).with_context(|| {
        format!(
            "architecture violation: workspace package `{crate_name}` missing from cargo metadata"
        )
    })?;
    let library_target = package
        .targets
        .iter()
        .find(|target| target.kind.contains(&cargo_metadata::TargetKind::Lib))
        .with_context(|| {
            format!(
                "architecture violation: `{crate_name}` has no library target in cargo metadata"
            )
        })?;
    let src_path = &library_target.src_path;
    let source = std::fs::read_to_string(src_path).with_context(|| {
        format!(
            "architecture violation: failed to read `{crate_name}` library crate root `{src_path}`"
        )
    })?;

    if !has_no_std_attribute(&source) {
        bail!("architecture violation: `{crate_name}` library crate root `{src_path}` must contain `#![no_std]`");
    }

    Ok(())
}

pub(crate) fn has_no_std_attribute(source: &str) -> bool {
    source.lines().any(|line| {
        line.trim()
            .strip_prefix("#![")
            .and_then(|line| line.strip_suffix(']'))
            .is_some_and(|attribute| attribute.trim() == "no_std")
    })
}

fn assert_no_std_paths(meta: &Metadata, crate_name: &str) -> Result<()> {
    let package = find_pkg(meta, crate_name).with_context(|| {
        format!(
            "architecture violation: workspace package `{crate_name}` missing from cargo metadata"
        )
    })?;
    let library_target = package
        .targets
        .iter()
        .find(|target| target.kind.contains(&cargo_metadata::TargetKind::Lib))
        .with_context(|| {
            format!(
                "architecture violation: `{crate_name}` has no library target in cargo metadata"
            )
        })?;
    let src_dir = library_target.src_path.parent().with_context(|| {
        format!(
            "architecture violation: `{crate_name}` library target `{}` has no source directory",
            library_target.src_path
        )
    })?;
    let mut sources = Vec::new();
    collect_rust_sources(src_dir.as_std_path(), &mut sources).with_context(|| {
        format!(
            "architecture violation: failed to enumerate `{crate_name}` library sources under `{src_dir}`"
        )
    })?;
    sources.sort();

    if sources.is_empty() {
        bail!("architecture violation: no Rust sources found for `{crate_name}` under `{src_dir}`");
    }

    for path in sources {
        let source = std::fs::read_to_string(&path).with_context(|| {
            format!(
                "architecture violation: failed to read `{crate_name}` production source `{}`",
                path.display()
            )
        })?;
        if has_std_path(&source) {
            bail!(
                "architecture violation: `{crate_name}` production source `{}` contains a `std::` path; use `core` or `alloc` instead",
                path.display()
            );
        }
    }

    Ok(())
}

fn collect_rust_sources(dir: &Path, sources: &mut Vec<PathBuf>) -> Result<()> {
    for entry in std::fs::read_dir(dir)
        .with_context(|| format!("failed to read source directory `{}`", dir.display()))?
    {
        let entry = entry.with_context(|| {
            format!("failed to read a directory entry under `{}`", dir.display())
        })?;
        let path = entry.path();
        let metadata = std::fs::metadata(&path)
            .with_context(|| format!("failed to inspect source path `{}`", path.display()))?;

        if metadata.is_dir() {
            collect_rust_sources(&path, sources)?;
        } else if metadata.is_file() && path.extension().is_some_and(|extension| extension == "rs")
        {
            sources.push(path);
        }
    }

    Ok(())
}

pub(crate) fn has_std_path(source: &str) -> bool {
    let bytes = source.as_bytes();
    let mut index = 0;
    let mut block_comment_depth = 0_usize;

    while index < bytes.len() {
        if block_comment_depth > 0 {
            if bytes[index..].starts_with(b"/*") {
                block_comment_depth += 1;
                index += 2;
            } else if bytes[index..].starts_with(b"*/") {
                block_comment_depth -= 1;
                index += 2;
            } else {
                index += 1;
            }
            continue;
        }

        if bytes[index..].starts_with(b"//") {
            index += 2;
            while index < bytes.len() && bytes[index] != b'\n' {
                index += 1;
            }
            continue;
        }
        if bytes[index..].starts_with(b"/*") {
            block_comment_depth = 1;
            index += 2;
            continue;
        }

        match bytes[index] {
            b'"' => index = quoted_string_end(bytes, index),
            b'\'' => {
                index = char_literal_end(source, index).unwrap_or(index + 1);
            }
            b'r' => {
                index = raw_string_end(bytes, index).unwrap_or(index + 1);
            }
            _ if is_std_path_at(bytes, index) => return true,
            _ => index += 1,
        }
    }

    false
}

fn quoted_string_end(bytes: &[u8], start: usize) -> usize {
    let mut index = start + 1;
    while index < bytes.len() {
        match bytes[index] {
            b'\\' => index = (index + 2).min(bytes.len()),
            b'"' => return index + 1,
            _ => index += 1,
        }
    }
    bytes.len()
}

fn raw_string_end(bytes: &[u8], start: usize) -> Option<usize> {
    let mut index = start + 1;
    let mut hashes = 0;
    while bytes.get(index) == Some(&b'#') {
        hashes += 1;
        index += 1;
    }
    if bytes.get(index) != Some(&b'"') {
        return None;
    }
    index += 1;

    while index < bytes.len() {
        if bytes[index] == b'"' {
            let mut end = index + 1;
            let mut matched_hashes = 0;
            while matched_hashes < hashes && bytes.get(end) == Some(&b'#') {
                matched_hashes += 1;
                end += 1;
            }
            if matched_hashes == hashes {
                return Some(end);
            }
        }
        index += 1;
    }

    Some(bytes.len())
}

fn char_literal_end(source: &str, start: usize) -> Option<usize> {
    let bytes = source.as_bytes();
    let mut index = start + 1;

    if bytes.get(index) == Some(&b'\\') {
        index += 1;
        match bytes.get(index)? {
            b'x' => {
                index += 1;
                for _ in 0..2 {
                    if !bytes.get(index)?.is_ascii_hexdigit() {
                        return None;
                    }
                    index += 1;
                }
            }
            b'u' => {
                index += 1;
                if bytes.get(index) != Some(&b'{') {
                    return None;
                }
                index += 1;
                while bytes.get(index) != Some(&b'}') {
                    if index >= bytes.len() {
                        return None;
                    }
                    index += 1;
                }
                index += 1;
            }
            _ => index += 1,
        }
    } else {
        let character = source.get(index..)?.chars().next()?;
        index += character.len_utf8();
    }

    (bytes.get(index) == Some(&b'\'')).then_some(index + 1)
}

fn is_std_path_at(bytes: &[u8], index: usize) -> bool {
    let preceded_by_identifier = index > 0
        && (bytes[index - 1].is_ascii_alphanumeric()
            || bytes[index - 1] == b'_'
            || bytes[index - 1] >= 0x80);
    !preceded_by_identifier && bytes[index..].starts_with(b"std::")
}

fn workspace_dependency_graph(meta: &Metadata) -> Result<BTreeMap<String, Vec<String>>> {
    let resolve = meta.resolve.as_ref().context(
        "architecture violation: cargo metadata did not include a resolved dependency graph",
    )?;
    let workspace_ids: HashSet<_> = meta.workspace_members.iter().collect();
    let packages: HashMap<_, _> = meta.packages.iter().map(|p| (&p.id, p)).collect();
    let nodes: HashMap<_, _> = resolve.nodes.iter().map(|n| (&n.id, n)).collect();
    let mut graph = BTreeMap::new();

    for id in &meta.workspace_members {
        let package = packages.get(id).with_context(|| {
            format!("architecture violation: workspace package `{id}` missing from cargo metadata")
        })?;
        let node = nodes.get(id).with_context(|| {
            format!(
                "architecture violation: dependency graph node for `{id}` missing from cargo metadata"
            )
        })?;
        let mut dependencies = Vec::new();

        for dependency in &node.deps {
            if workspace_ids.contains(&dependency.pkg) {
                let dependency_package = packages.get(&dependency.pkg).with_context(|| {
                    format!(
                        "architecture violation: workspace dependency `{}` missing from cargo metadata",
                        dependency.pkg
                    )
                })?;
                dependencies.push(dependency_package.name.to_string());
            }
        }

        dependencies.sort();
        dependencies.dedup();
        graph.insert(package.name.to_string(), dependencies);
    }

    if graph.is_empty() {
        bail!("architecture violation: workspace dependency graph is empty");
    }

    Ok(graph)
}

fn assert_workspace_acyclic(meta: &Metadata) -> Result<()> {
    assert_acyclic(&workspace_dependency_graph(meta)?)
}

fn assert_sentinel_binary_linkage(meta: &Metadata) -> Result<()> {
    let graph = workspace_dependency_graph(meta)?;
    let closure = transitive_closure(&graph, "nexus-sentinel")?;
    let forbidden = ["nexus-browser", "nexus-network", "nexus-secrets"];
    let mut violations: Vec<_> = forbidden
        .into_iter()
        .filter(|name| closure.contains(*name))
        .collect();

    if !violations.is_empty() {
        violations.sort_unstable();
        bail!(
            "architecture violation: `nexus-sentinel` transitively links forbidden capture/secrets crates: {}",
            violations.join(", ")
        );
    }

    Ok(())
}

pub(crate) fn transitive_closure(
    graph: &BTreeMap<String, Vec<String>>,
    root: &str,
) -> Result<HashSet<String>> {
    if !graph.contains_key(root) {
        bail!("architecture violation: root `{root}` missing from dependency graph");
    }

    let mut visited = HashSet::new();
    let mut queue = VecDeque::from([root]);

    while let Some(name) = queue.pop_front() {
        let dependencies = graph.get(name).with_context(|| {
            format!("architecture violation: dependency graph node `{name}` missing")
        })?;
        for dependency in dependencies {
            if !graph.contains_key(dependency) {
                bail!(
                    "architecture violation: dependency `{dependency}` missing from dependency graph"
                );
            }
            if visited.insert(dependency.clone()) {
                queue.push_back(dependency);
            }
        }
    }

    Ok(visited)
}

pub(crate) fn assert_acyclic(graph: &BTreeMap<String, Vec<String>>) -> Result<()> {
    let mut incoming: BTreeMap<_, _> = graph.keys().map(|name| (name.as_str(), 0)).collect();

    for dependencies in graph.values() {
        for dependency in dependencies {
            let count = incoming.get_mut(dependency.as_str()).with_context(|| {
                format!(
                    "architecture violation: dependency graph references unknown workspace crate `{dependency}`"
                )
            })?;
            *count += 1;
        }
    }

    let mut ready: VecDeque<_> = incoming
        .iter()
        .filter(|(_, count)| **count == 0)
        .map(|(name, _)| *name)
        .collect();
    let mut visited = 0;

    while let Some(name) = ready.pop_front() {
        visited += 1;
        for dependency in graph.get(name).into_iter().flatten() {
            let count = incoming
                .get_mut(dependency.as_str())
                .expect("dependency was inserted into the incoming map");
            *count -= 1;
            if *count == 0 {
                ready.push_back(dependency);
            }
        }
    }

    if visited != graph.len() {
        let cyclic: Vec<_> = incoming
            .iter()
            .filter(|(_, count)| **count > 0)
            .map(|(name, _)| *name)
            .collect();
        bail!(
            "architecture violation: workspace dependency cycle detected involving: {}",
            cyclic.join(", ")
        );
    }

    Ok(())
}

fn dependency_closure(meta: &Metadata, root_name: &str) -> Result<HashSet<String>> {
    let resolve = meta.resolve.as_ref().context(
        "architecture violation: cargo metadata did not include a resolved dependency graph",
    )?;
    let pkg_by_id: HashMap<_, _> = meta.packages.iter().map(|p| (&p.id, p)).collect();
    let node_by_id: HashMap<_, _> = resolve.nodes.iter().map(|n| (&n.id, n)).collect();
    let root_pkg = find_pkg(meta, root_name).with_context(|| {
        format!(
            "architecture violation: workspace package `{root_name}` missing from cargo metadata"
        )
    })?;

    let mut visited = HashSet::new();
    let mut queue = VecDeque::new();
    queue.push_back(&root_pkg.id);

    while let Some(id) = queue.pop_front() {
        let node = node_by_id.get(id).with_context(|| {
            format!("architecture violation: dependency graph node for `{id}` missing")
        })?;
        for dep in &node.deps {
            let pkg = pkg_by_id.get(&dep.pkg).with_context(|| {
                format!(
                    "architecture violation: dependency package `{}` missing from cargo metadata",
                    dep.pkg
                )
            })?;
            if visited.insert(pkg.name.to_string()) {
                queue.push_back(&pkg.id);
            }
        }
    }

    Ok(visited)
}

fn assert_no_deps(meta: &Metadata, crate_name: &str, forbidden: &[&str]) -> Result<()> {
    let closure = dependency_closure(meta, crate_name)?;
    for bad in forbidden {
        if closure.contains(*bad) {
            bail!("architecture violation: `{crate_name}` transitively depends on `{bad}`");
        }
    }
    Ok(())
}

fn package_area(meta: &Metadata, pkg: &Package) -> Result<Option<String>> {
    let manifest_dir = pkg.manifest_path.parent().with_context(|| {
        format!(
            "architecture violation: package `{}` manifest has no parent directory",
            pkg.name
        )
    })?;
    let relative = manifest_dir
        .strip_prefix(&meta.workspace_root)
        .with_context(|| {
            format!(
                "architecture violation: package `{}` manifest `{}` is outside workspace root `{}`",
                pkg.name, pkg.manifest_path, meta.workspace_root
            )
        })?;

    Ok(relative
        .components()
        .next()
        .map(|component| component.as_str().to_owned()))
}

fn assert_libs_isolated(meta: &Metadata) -> Result<()> {
    let mut workspace_crates = HashSet::new();
    for pkg in meta.workspace_packages() {
        if package_area(meta, pkg)?.as_deref() == Some("crates") {
            workspace_crates.insert(pkg.name.as_str());
        }
    }

    for pkg in meta.workspace_packages() {
        if package_area(meta, pkg)?.as_deref() == Some("libs") {
            for dep in &pkg.dependencies {
                if workspace_crates.contains(dep.name.as_str()) {
                    bail!(
                        "architecture violation: publishable lib `{}` depends on workspace crate `{}`",
                        pkg.name,
                        dep.name
                    );
                }
            }
        }
    }
    Ok(())
}

fn assert_single_platform_crate(meta: &Metadata) -> Result<()> {
    let platform_crates: Vec<_> = meta
        .workspace_packages()
        .iter()
        .filter(|p| p.name.starts_with("nx-platform"))
        .map(|p| p.name.as_str())
        .collect();

    if platform_crates.len() > 1 {
        bail!(
            "architecture violation: multiple platform crates found: {:?}",
            platform_crates
        );
    }
    Ok(())
}

fn assert_binsec_eligible(meta: &Metadata, crate_name: &str) -> Result<()> {
    let root = find_pkg(meta, crate_name).with_context(|| {
        format!("BINSEC eligibility violation: workspace package `{crate_name}` missing")
    })?;
    let direct_deps: HashSet<_> = root.dependencies.iter().map(|d| d.name.as_str()).collect();
    for pkg in &meta.packages {
        if pkg.name == crate_name || direct_deps.contains(pkg.name.as_str()) {
            if pkg
                .targets
                .iter()
                .any(|t| t.kind.contains(&cargo_metadata::TargetKind::CustomBuild))
            {
                bail!(
                    "BINSEC eligibility violation: `{crate_name}` depends on `{}` which has a build.rs",
                    pkg.name
                );
            }
            if pkg
                .targets
                .iter()
                .any(|t| t.kind.contains(&cargo_metadata::TargetKind::ProcMacro))
            {
                bail!(
                    "BINSEC eligibility violation: `{crate_name}` depends on `{}` which is a proc-macro",
                    pkg.name
                );
            }
        }
    }
    Ok(())
}

fn assert_no_platform_mechanism_claims(meta: &Metadata) -> Result<()> {
    let platform_pkg = find_pkg(meta, "nx-platform").with_context(|| {
        "architecture violation: workspace package `nx-platform` missing from cargo metadata"
    })?;

    let library_target = platform_pkg
        .targets
        .iter()
        .find(|t| t.kind.contains(&cargo_metadata::TargetKind::Lib))
        .with_context(|| {
            "architecture violation: `nx-platform` has no library target in cargo metadata"
        })?;

    let src_dir = library_target.src_path.parent().with_context(|| {
        format!(
            "architecture violation: `nx-platform` library target `{}` has no source directory",
            library_target.src_path
        )
    })?;

    let mut sources = Vec::new();
    collect_rust_sources(src_dir.as_std_path(), &mut sources).with_context(|| {
        format!(
            "architecture violation: failed to enumerate `nx-platform` library sources under `{}`",
            src_dir.as_std_path().display()
        )
    })?;

    if sources.is_empty() {
        bail!(
            "architecture violation: no Rust sources found for `nx-platform` under `{}`",
            src_dir.as_std_path().display()
        );
    }

    let mut file_contents: Vec<(PathBuf, String)> = Vec::new();
    for path in &sources {
        let content = std::fs::read_to_string(path).with_context(|| {
            format!(
                "architecture violation: failed to read `nx-platform` source `{}`",
                path.display()
            )
        })?;
        file_contents.push((path.clone(), content));
    }

    check_platform_probe_claims(&file_contents)
}

/// Consistency check: no `nx-platform` `probe()` may hardcode `Tier::T2` or
/// `Tier::T3` without a real detection mechanism behind it.
///
/// Stub mode (all probes report only T0/T1 without real detection) emits a
/// warning but does not fail — this is a consistency check, not a hard gate.
pub(crate) fn check_platform_probe_claims(sources: &[(PathBuf, String)]) -> Result<()> {
    let mut violations: Vec<String> = Vec::new();
    let mut has_t2_t3_with_detection = false;
    let mut has_any_probe = false;

    for (path, content) in sources {
        for body in extract_probe_bodies(content) {
            has_any_probe = true;
            if body.contains("Ok(Tier::T2)") || body.contains("Ok(Tier::T3)") {
                if probe_has_real_detection(&body) {
                    has_t2_t3_with_detection = true;
                } else {
                    violations.push(path.display().to_string());
                }
            }
        }
    }

    if !violations.is_empty() {
        violations.sort();
        violations.dedup();
        bail!(
            "architecture violation: `nx-platform` probe() hardcodes Tier::T2/T3 without real detection in: {}",
            violations.join(", ")
        );
    }

    if has_any_probe && !has_t2_t3_with_detection {
        println!(
            "xtask arch: warning: `nx-platform` probe() implementations report only T0/T1 (stub mode, no real T2/T3 mechanism detected)"
        );
    }

    Ok(())
}

/// Extracts the body of every `fn probe(...)` function in `source`.
/// Comments and string/char literals are stripped before scanning so brace
/// matching and pattern searches are not confused by nested text.
fn extract_probe_bodies(source: &str) -> Vec<String> {
    let cleaned = strip_comments_and_strings(source);
    let mut bodies = Vec::new();
    let mut search_from = 0;

    while let Some(rel_pos) = cleaned[search_from..].find("fn probe") {
        let abs_pos = search_from + rel_pos;

        // Word boundary: character before "fn" must not be an identifier char.
        if abs_pos > 0 {
            let prev = cleaned.as_bytes()[abs_pos - 1];
            if prev.is_ascii_alphanumeric() || prev == b'_' {
                search_from = abs_pos + 1;
                continue;
            }
        }

        let after_probe = abs_pos + 8; // len("fn probe")
        if let Some(rel_brace) = cleaned[after_probe..].find('{') {
            let abs_brace = after_probe + rel_brace;
            match extract_balanced_body_str(&cleaned, abs_brace + 1) {
                Some(body) => {
                    let body_len = body.len();
                    bodies.push(body);
                    search_from = abs_brace + body_len + 2; // skip `{` + body + `}`
                }
                None => search_from = abs_brace + 1,
            }
        } else {
            search_from = abs_pos + 8;
        }
    }

    bodies
}

/// Strips comments and string/char literals from Rust source, replacing each
/// removed span with a single space. ASCII code is preserved; everything else
/// becomes a space. The result is safe for brace matching and substring search.
fn strip_comments_and_strings(source: &str) -> String {
    let bytes = source.as_bytes();
    let mut result = String::with_capacity(source.len());
    let mut index = 0;

    while index < bytes.len() {
        if bytes[index..].starts_with(b"//") {
            result.push(' ');
            index = skip_line_comment(bytes, index);
            continue;
        }
        if bytes[index..].starts_with(b"/*") {
            result.push(' ');
            index = skip_block_comment(bytes, index);
            continue;
        }
        match bytes[index] {
            b'"' => {
                result.push(' ');
                index = quoted_string_end(bytes, index);
            }
            b'\'' => {
                result.push(' ');
                index = char_literal_end(source, index).unwrap_or(index + 1);
            }
            b'r' => {
                // Only `r` followed by `"` or `#` begins a raw string literal.
                if bytes.get(index + 1) == Some(&b'"') || bytes.get(index + 1) == Some(&b'#') {
                    result.push(' ');
                    index = raw_string_end(bytes, index).unwrap_or(index + 1);
                } else {
                    result.push(bytes[index] as char);
                    index += 1;
                }
            }
            b if b.is_ascii() => {
                result.push(b as char);
                index += 1;
            }
            _ => {
                result.push(' ');
                index += 1;
            }
        }
    }

    result
}

fn skip_line_comment(bytes: &[u8], index: usize) -> usize {
    let mut i = index + 2;
    while i < bytes.len() && bytes[i] != b'\n' {
        i += 1;
    }
    i
}

fn skip_block_comment(bytes: &[u8], index: usize) -> usize {
    let mut i = index + 2;
    while i + 1 < bytes.len() && &bytes[i..i + 2] != b"*/" {
        i += 1;
    }
    i + 2
}

/// Extracts the balanced-brace body starting at `from` (the character right
/// after an opening `{`). Works on comment/string-stripped source, so no
/// literal-awareness is needed here.
fn extract_balanced_body_str(source: &str, from: usize) -> Option<String> {
    let bytes = source.as_bytes();
    let mut depth = 1u32;
    let mut index = from;
    let start = from;

    while index < bytes.len() {
        match bytes[index] {
            b'{' => depth += 1,
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(source[start..index].to_string());
                }
            }
            _ => {}
        }
        index += 1;
    }

    None
}

/// Returns true when `body` contains a real detection mechanism (a conditional,
/// atomic capability load, file-system read, environment check, or conditional
/// compilation gate) rather than a bare hardcoded tier return.
fn probe_has_real_detection(body: &str) -> bool {
    body.contains("if ")
        || body.contains("match ")
        || body.contains(".load(")
        || body.contains("read_to_string")
        || body.contains("std::fs::")
        || body.contains("std::env::")
        || body.contains("std::process::")
        || body.contains("#[cfg(")
        || body.contains("cfg!(")
}

#[cfg(test)]
mod tests {
    use super::artex_license_violation;

    fn violation(content: &str) -> Option<String> {
        artex_license_violation(content.as_bytes())
    }

    #[test]
    fn clean_content_has_no_violation() {
        assert!(
            violation("// SPDX-License-Identifier: Apache-2.0\n\npub fn core_types() {}\n")
                .is_none()
        );
    }

    #[test]
    fn detects_artex_import_path() {
        let hit = violation("// see github.com/Autumn-27/artex/agent for the original\n");
        assert!(hit.is_some());
        assert!(hit.unwrap().contains("autumn-27"));
    }

    #[test]
    fn detects_copyright_holder_token() {
        assert!(violation("// Copyright (c) Autumn-27 contributors\n").is_some());
    }

    #[test]
    fn detects_artex_copyright_line() {
        assert!(violation("// Copyright (c) 2025 the ARTEX authors\n").is_some());
    }

    #[test]
    fn detects_upstream_repo_reference() {
        assert!(violation("// derived from github.com/BaaRai/ARTEX\n").is_some());
    }

    #[test]
    fn detects_agpl_spdx_identifier() {
        assert!(violation("// SPDX-License-Identifier: AGPL-3.0-or-later\n").is_some());
    }

    #[test]
    fn plain_artex_mention_without_copyright_is_allowed() {
        // Concept-level mentions of the upstream project name in our own
        // prose are not copyright contamination; only copyright lines and the
        // forbidden tokens above fail the guard.
        assert!(violation("//! Clean-room rewrite of the ARTEX planner concept.\n").is_none());
    }
}
