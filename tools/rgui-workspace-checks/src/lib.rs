use std::collections::BTreeSet;

use cargo_metadata::{DependencyKind, Metadata, PackageId};

#[must_use]
pub fn normal_dependency_names(package: &cargo_metadata::Package) -> BTreeSet<String> {
    package
        .dependencies
        .iter()
        .filter(|dependency| dependency.kind == DependencyKind::Normal)
        .map(|dependency| dependency.name.clone())
        .collect()
}

#[must_use]
pub fn runtime_closure_without_proc_macro_children(
    metadata: &Metadata,
    roots: &[&str],
) -> BTreeSet<String> {
    let Some(resolve) = metadata.resolve.as_ref() else {
        return BTreeSet::new();
    };

    let packages: std::collections::BTreeMap<_, _> = metadata
        .packages
        .iter()
        .map(|package| (package.id.clone(), package))
        .collect();
    let nodes: std::collections::BTreeMap<_, _> = resolve
        .nodes
        .iter()
        .map(|node| (node.id.clone(), node))
        .collect();

    let mut closure = BTreeSet::new();
    let mut pending: Vec<PackageId> = packages
        .values()
        .filter(|package| roots.contains(&package.name.as_str()))
        .map(|package| package.id.clone())
        .collect();

    while let Some(package_id) = pending.pop() {
        let Some(package) = packages.get(&package_id) else {
            continue;
        };
        if !closure.insert(package.name.clone()) {
            continue;
        }
        if package.targets.iter().any(|target| target.is_proc_macro()) {
            continue;
        }
        let Some(node) = nodes.get(&package_id) else {
            continue;
        };
        for dependency in &node.deps {
            let follows_normal = dependency
                .dep_kinds
                .iter()
                .any(|kind| kind.kind == DependencyKind::Normal);
            if follows_normal && !closure.contains(package_name(&packages, &dependency.pkg)) {
                pending.push(dependency.pkg.clone());
            }
        }
    }

    closure
}

fn package_name<'a>(
    packages: &'a std::collections::BTreeMap<PackageId, &'a cargo_metadata::Package>,
    package_id: &PackageId,
) -> &'a str {
    packages
        .get(package_id)
        .map_or("", |package| package.name.as_str())
}
