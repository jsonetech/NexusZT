use anyhow::{bail, Context, Result};
use cargo_metadata::{Metadata, MetadataCommand, Package};
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};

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
    assert_binsec_eligible(&full_meta, "nx-crypto-ct")?;
    for crate_name in ["nx-crypto-ct", "nx-assurance"] {
        assert_crate_root_no_std(&meta, crate_name)?;
        assert_no_std_paths(&meta, crate_name)?;
    }

    println!("xtask arch: all purity assertions passed");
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
            format!("architecture violation: dependency graph node for `{id}` missing from cargo metadata")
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
                dependencies.push(dependency_package.name.clone());
            }
        }

        dependencies.sort();
        dependencies.dedup();
        graph.insert(package.name.clone(), dependencies);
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
            if visited.insert(pkg.name.clone()) {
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
