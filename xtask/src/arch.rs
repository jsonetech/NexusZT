use anyhow::{bail, Context, Result};
use cargo_metadata::{Metadata, MetadataCommand, Package};
use std::collections::{HashMap, HashSet, VecDeque};

pub fn run_all() -> Result<()> {
    let meta = MetadataCommand::new()
        .no_deps()
        .exec()
        .context("failed to run cargo metadata --no-deps")?;
    let full_meta = MetadataCommand::new()
        .exec()
        .context("failed to run cargo metadata")?;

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

    println!("xtask arch: all purity assertions passed");
    Ok(())
}

fn find_pkg<'a>(meta: &'a Metadata, name: &str) -> Option<&'a Package> {
    meta.packages.iter().find(|p| p.name == name)
}

fn dependency_closure<'a>(meta: &'a Metadata, root_name: &str) -> HashSet<String> {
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
