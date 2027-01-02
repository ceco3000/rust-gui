use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
use std::fs;
use std::path::Path;

use cargo_metadata::{Metadata, MetadataCommand, Package};
use rgui_workspace_checks::{normal_dependency_names, runtime_closure_without_proc_macro_children};

const PANEL: &str = "rgui-component-panel";
const BUTTON: &str = "rgui-component-button";
const COUNTER_CARD: &str = "rgui-component-counter-card";

fn workspace_metadata() -> Metadata {
    let mut command = MetadataCommand::new();
    let mut options = vec!["--offline".to_owned()];
    if let Ok(config) = std::env::var("RGUI_CARGO_METADATA_CONFIG") {
        options.extend(["--config".to_owned(), config]);
    }
    command.other_options(options);
    command.exec().unwrap()
}

fn name_set(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

fn is_in_workspace_dir(package: &Package, workspace_root: &Path, directory: &str) -> bool {
    package
        .manifest_path
        .as_std_path()
        .strip_prefix(workspace_root)
        .ok()
        .and_then(|relative| relative.components().next())
        .is_some_and(|component| component.as_os_str() == OsStr::new(directory))
}

fn workspace_packages_in_dir<'a>(metadata: &'a Metadata, directory: &str) -> Vec<&'a Package> {
    let workspace_root = metadata.workspace_root.as_std_path();
    metadata
        .packages
        .iter()
        .filter(|package| metadata.workspace_members.contains(&package.id))
        .filter(|package| is_in_workspace_dir(package, workspace_root, directory))
        .collect()
}

fn package_by_name<'a>(packages: &'a [&'a Package], name: &str) -> &'a Package {
    packages
        .iter()
        .find(|package| package.name.as_str() == name)
        .unwrap_or_else(|| panic!("missing workspace component package: {name}"))
}

fn workspace_package_by_name<'a>(metadata: &'a Metadata, name: &str) -> &'a Package {
    metadata
        .packages
        .iter()
        .find(|package| {
            metadata.workspace_members.contains(&package.id) && package.name.as_str() == name
        })
        .unwrap_or_else(|| panic!("missing workspace package: {name}"))
}

fn component_names(packages: &[&Package]) -> BTreeSet<String> {
    packages
        .iter()
        .map(|package| package.name.clone())
        .collect()
}

fn component_graph(
    packages: &[&Package],
    names: &BTreeSet<String>,
) -> BTreeMap<String, BTreeSet<String>> {
    packages
        .iter()
        .map(|package| {
            let dependencies = normal_dependency_names(package)
                .into_iter()
                .filter(|dependency| names.contains(dependency))
                .collect();
            (package.name.clone(), dependencies)
        })
        .collect()
}

fn assert_acyclic(
    name: &str,
    graph: &BTreeMap<String, BTreeSet<String>>,
    visiting: &mut BTreeSet<String>,
    visited: &mut BTreeSet<String>,
) {
    if visited.contains(name) {
        return;
    }
    assert!(
        visiting.insert(name.to_owned()),
        "component dependency cycle detected at {name}"
    );
    if let Some(dependencies) = graph.get(name) {
        for dependency in dependencies {
            assert!(
                !visiting.contains(dependency),
                "component dependency cycle includes edge {name} -> {dependency}"
            );
            assert_acyclic(dependency, graph, visiting, visited);
        }
    }
    visiting.remove(name);
    visited.insert(name.to_owned());
}

fn component_level(
    name: &str,
    graph: &BTreeMap<String, BTreeSet<String>>,
    memo: &mut BTreeMap<String, usize>,
) -> usize {
    if let Some(level) = memo.get(name) {
        return *level;
    }
    let level = graph
        .get(name)
        .filter(|dependencies| !dependencies.is_empty())
        .map_or(0, |dependencies| {
            1 + dependencies
                .iter()
                .map(|dependency| component_level(dependency, graph, memo))
                .max()
                .unwrap_or(0)
        });
    memo.insert(name.to_owned(), level);
    level
}

#[test]
fn components_are_independent_workspace_library_packages() {
    let metadata = workspace_metadata();
    let packages = workspace_packages_in_dir(&metadata, "components");
    let names = component_names(&packages);
    assert_eq!(names, name_set(&[PANEL, BUTTON, COUNTER_CARD]));

    let manifests: BTreeSet<_> = packages
        .iter()
        .map(|package| package.manifest_path.clone())
        .collect();
    assert_eq!(manifests.len(), packages.len());

    for package in packages {
        let lib_target = package
            .targets
            .iter()
            .find(|target| target.is_lib())
            .unwrap_or_else(|| panic!("component {} must have a lib target", package.name));
        assert!(
            lib_target.src_path.as_std_path().ends_with("src/lib.rs"),
            "component {} lib target must use src/lib.rs, got {}",
            package.name,
            lib_target.src_path
        );
    }
}

#[test]
fn leaf_components_only_depend_on_language_and_graphics_core() {
    let metadata = workspace_metadata();
    let packages = workspace_packages_in_dir(&metadata, "components");
    let expected_leaf = name_set(&["rgui-lang", "rgui-graphics-core"]);

    for name in [PANEL, BUTTON] {
        let package = package_by_name(&packages, name);
        let dependencies = normal_dependency_names(package);
        if let Some(dependency) = dependencies.difference(&expected_leaf).next() {
            panic!("component {name} illegally depends on {dependency}");
        }
        if let Some(dependency) = expected_leaf.difference(&dependencies).next() {
            panic!("component {name} is missing required dependency {dependency}");
        }
        assert_eq!(dependencies, expected_leaf);
    }

    let composite = package_by_name(&packages, COUNTER_CARD);
    let composite_dependencies = normal_dependency_names(composite);
    for required in [PANEL, BUTTON, "rgui-lang", "rgui-graphics-core"] {
        assert!(
            composite_dependencies.contains(required),
            "component {COUNTER_CARD} must depend on {required}"
        );
    }
}

#[test]
fn components_never_depend_on_render_backends_or_applications() {
    let metadata = workspace_metadata();
    let component_packages = workspace_packages_in_dir(&metadata, "components");
    let app_packages = workspace_packages_in_dir(&metadata, "apps");
    let mut forbidden = name_set(&[
        "rgui-runtime",
        "rgui-graphics-cpu",
        "rgui-graphics-gpu",
        "rgui-window",
        "rgui-platform-macos",
        "objc2",
        "objc2-app-kit",
        "objc2-foundation",
        "objc2-core-foundation",
        "winit",
        "tao",
    ]);
    forbidden.extend(app_packages.iter().map(|package| package.name.clone()));

    for package in &component_packages {
        let component = package.name.as_str();
        let direct_dependencies = normal_dependency_names(package);
        if let Some(dependency) = direct_dependencies.intersection(&forbidden).next() {
            panic!("component {component} illegally depends on {dependency}");
        }

        let closure = runtime_closure_without_proc_macro_children(&metadata, &[component]);
        if let Some(dependency) = closure.intersection(&forbidden).next() {
            panic!("component {component} illegally depends on {dependency}");
        }
        assert!(
            closure.contains("rgui-graphics-core"),
            "component {component} normal dependency closure must include rgui-graphics-core"
        );
    }
}

#[test]
fn workspace_internal_dependency_graph_is_acyclic() {
    let metadata = workspace_metadata();
    let packages: Vec<&Package> = metadata
        .packages
        .iter()
        .filter(|package| metadata.workspace_members.contains(&package.id))
        .collect();
    let names: BTreeSet<String> = packages
        .iter()
        .map(|package| package.name.clone())
        .collect();
    let graph = component_graph(&packages, &names);

    let mut visiting = BTreeSet::new();
    let mut visited = BTreeSet::new();
    for name in &names {
        assert_acyclic(name, &graph, &mut visiting, &mut visited);
    }

    assert_eq!(
        graph
            .get("rgui-runtime")
            .expect("rgui-runtime must be in workspace graph"),
        &name_set(&["rgui-lang", "rgui-graphics-core"])
    );
    assert!(
        graph
            .get("rgui-window")
            .expect("rgui-window must be in workspace graph")
            .is_empty(),
        "rgui-window must remain platform-neutral and dependency-free"
    );
    assert_eq!(
        graph
            .get("rgui-platform-macos")
            .expect("rgui-platform-macos must be in workspace graph"),
        &name_set(&["rgui-window"])
    );
    assert!(graph
        .get("rgui-vertical-slice")
        .expect("rgui-vertical-slice must be in workspace graph")
        .contains("rgui-runtime"));
    assert!(graph
        .get("rgui-vertical-slice")
        .expect("rgui-vertical-slice must be in workspace graph")
        .contains("rgui-platform-macos"));
    let runtime = workspace_package_by_name(&metadata, "rgui-runtime");
    let runtime_direct = normal_dependency_names(runtime);
    assert_eq!(
        runtime_direct,
        name_set(&["rgui-lang", "rgui-graphics-core"])
    );
}

#[test]
fn component_dependency_graph_is_acyclic_and_downward_layered() {
    let metadata = workspace_metadata();
    let packages = workspace_packages_in_dir(&metadata, "components");
    let names = component_names(&packages);
    let graph = component_graph(&packages, &names);

    let mut visiting = BTreeSet::new();
    let mut visited = BTreeSet::new();
    for name in &names {
        assert_acyclic(name, &graph, &mut visiting, &mut visited);
    }

    let mut levels = BTreeMap::new();
    for name in &names {
        component_level(name, &graph, &mut levels);
    }
    assert_eq!(levels.get(PANEL), Some(&0));
    assert_eq!(levels.get(BUTTON), Some(&0));
    assert_eq!(levels.get(COUNTER_CARD), Some(&1));

    for (component, dependencies) in &graph {
        let source_level = levels[component];
        for dependency in dependencies {
            let target_level = levels[dependency];
            assert!(
                target_level < source_level,
                "component {component} illegally depends on same-or-higher layer component {dependency}"
            );
        }
    }
    assert!(graph[PANEL].is_empty());
    assert!(graph[BUTTON].is_empty());
    assert_eq!(graph[COUNTER_CARD], name_set(&[PANEL, BUTTON]));
}

#[test]
fn component_sources_are_authored_with_language_macros() {
    let metadata = workspace_metadata();
    let packages = workspace_packages_in_dir(&metadata, "components");

    for package in &packages {
        let manifest_dir = package
            .manifest_path
            .parent()
            .unwrap_or_else(|| panic!("component {} has no manifest directory", package.name));
        let source_path = manifest_dir.join("src/lib.rs");
        let source = fs::read_to_string(source_path.as_std_path()).unwrap_or_else(|error| {
            panic!("failed to read component {} source: {error}", package.name)
        });
        assert!(
            source.contains("view!"),
            "component {} source must use view! macro",
            package.name
        );
        if package.name.as_str() == BUTTON {
            assert!(
                source.contains("script!"),
                "component {BUTTON} source must use script! macro"
            );
        }
    }
}
