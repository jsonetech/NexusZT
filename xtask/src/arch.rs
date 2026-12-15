use anyhow::{bail, Context, Result};
use cargo_metadata::{Metadata, MetadataCommand, Package};
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};

pub fn run_all() -> Result<()> {
    let meta = MetadataCommand::new()
        .no_deps()
        .exec()
        .context("failed to run cargo metadata --no-deps")?;
    let full_meta = MetadataCommand::new()
        .exec()
        .context("failed to run cargo metadata")?;

    assert_workspace_acyclic(&full_meta)?;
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
    assert_crate_root_no_std(&meta, "nx-crypto-ct")?;
    assert_crate_root_no_std(&meta, "nx-assurance")?;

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

fn assert_workspace_acyclic(meta: &Metadata) -> Result<()> {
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

    assert_acyclic(&graph)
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

fn dependency_closure(meta: &Metadata, root_name: &str) -> HashSet<String> {
    let mut visited = HashSet::new();
    let Some(resolve) = &meta.resolve else {
        return visited;
    };
    let pkg_by_id: HashMap<_, _> = meta.packages.iter().map(|p| (&p.id, p)).collect();
    let node_by_id: HashMap<_, _> = resolve.nodes.iter().map(|n| (&n.id, n)).collect();

    let Some(root_pkg) = find_pkg(meta, root_name) else {
        return visited;
    };

    let mut queue = VecDeque::new();
    queue.push_back(&root_pkg.id);

    while let Some(id) = queue.pop_front() {
        if let Some(node) = node_by_id.get(id) {
            for dep in &node.deps {
                if let Some(pkg) = pkg_by_id.get(&dep.pkg) {
                    if visited.insert(pkg.name.clone()) {
                        queue.push_back(&pkg.id);
                    }
                }
            }
        }
    }
    visited
}

fn assert_no_deps(meta: &Metadata, crate_name: &str, forbidden: &[&str]) -> Result<()> {
    let closure = dependency_closure(meta, crate_name);
    for bad in forbidden {
        if closure.contains(*bad) {
            bail!("architecture violation: `{crate_name}` transitively depends on `{bad}`");
        }
    }
    Ok(())
}

fn assert_libs_isolated(meta: &Metadata) -> Result<()> {
    let workspace_crates: HashSet<_> = meta
        .workspace_packages()
        .iter()
        .filter(|p| p.manifest_path.as_str().contains("crates"))
        .map(|p| p.name.as_str())
        .collect();

    for pkg in meta.workspace_packages() {
        if pkg.manifest_path.as_str().contains("libs") {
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
    let Some(root) = find_pkg(meta, crate_name) else {
        return Ok(());
    };
    let direct_deps: HashSet<_> = root.dependencies.iter().map(|d| d.name.as_str()).collect();
    for pkg in &meta.packages {
        if (pkg.name == crate_name || direct_deps.contains(pkg.name.as_str()))
            && pkg
                .targets
                .iter()
                .any(|t| t.kind.contains(&cargo_metadata::TargetKind::CustomBuild))
        {
            bail!(
                "BINSEC eligibility violation: `{crate_name}` depends on `{}` which has a build.rs",
                pkg.name
            );
        }
    }
    Ok(())
}
