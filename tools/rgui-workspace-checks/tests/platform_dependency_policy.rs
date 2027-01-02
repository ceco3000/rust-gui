use std::collections::{BTreeMap, BTreeSet};
use std::fs;

use cargo_metadata::semver::Version;
use cargo_metadata::{DependencyKind, Metadata, MetadataCommand, Package, PackageId};
use rgui_workspace_checks::{
    normal_dependency_closure_package_ids, normal_dependency_names,
    unconditional_normal_dependency_names,
};

const MACOS_ADAPTER: &str = "rgui-platform-macos";
const WINDOW_CORE: &str = "rgui-window";
const MACOS_TARGET: &str = "cfg(target_os = \"macos\")";
const WINDOW_LIBRARIES: &[&str] = &[
    "objc2",
    "objc2-app-kit",
    "objc2-foundation",
    "objc2-core-foundation",
    "winit",
    "tao",
    "cocoa",
    "objc",
    "core-graphics",
    "raw-window-handle",
];
const ALLOWED_LICENSES: &[&str] = &["MIT", "Apache-2.0", "Zlib"];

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

fn workspace_package<'a>(metadata: &'a Metadata, name: &str) -> &'a Package {
    metadata
        .packages
        .iter()
        .find(|package| {
            metadata.workspace_members.contains(&package.id) && package.name.as_str() == name
        })
        .unwrap_or_else(|| panic!("missing workspace package: {name}"))
}

fn closure_names(metadata: &Metadata, roots: &[&str]) -> BTreeSet<String> {
    let packages: BTreeMap<PackageId, &Package> = metadata
        .packages
        .iter()
        .map(|package| (package.id.clone(), package))
        .collect();
    normal_dependency_closure_package_ids(metadata, roots)
        .into_iter()
        .filter_map(|package_id| packages.get(&package_id))
        .map(|package| package.name.clone())
        .collect()
}

fn is_window_library(name: &str) -> bool {
    name.starts_with("objc2") || WINDOW_LIBRARIES.contains(&name)
}

fn is_window_runtime_for_protected_closure(name: &str) -> bool {
    name.starts_with("objc2") || matches!(name, "winit" | "tao" | "cocoa")
}

fn license_expression_is_allowed(expression: &str) -> bool {
    let tokens: Vec<_> = expression
        .split(|character: char| character.is_whitespace() || matches!(character, '/' | '(' | ')'))
        .filter(|token| !token.is_empty() && !matches!(*token, "OR" | "AND" | "WITH"))
        .collect();
    !tokens.is_empty() && tokens.iter().all(|token| ALLOWED_LICENSES.contains(token))
}

#[test]
fn only_macos_adapter_declares_window_library_dependencies_on_macos_target() {
    let metadata = workspace_metadata();
    let mut declarations = BTreeSet::new();

    for package in metadata
        .packages
        .iter()
        .filter(|package| metadata.workspace_members.contains(&package.id))
    {
        for dependency in package
            .dependencies
            .iter()
            .filter(|dependency| is_window_library(&dependency.name))
        {
            assert_eq!(
                package.name.as_str(),
                MACOS_ADAPTER,
                "window library {} may only be declared by {MACOS_ADAPTER}",
                dependency.name
            );
            assert_eq!(
                dependency.kind,
                DependencyKind::Normal,
                "window library {} must be a normal dependency",
                dependency.name
            );
            assert_eq!(
                dependency
                    .target
                    .as_ref()
                    .map(ToString::to_string)
                    .as_deref(),
                Some(MACOS_TARGET),
                "window library {} must be gated to macOS",
                dependency.name
            );
            declarations.insert(dependency.name.clone());
        }
    }

    assert_eq!(
        declarations,
        name_set(&["objc2", "objc2-app-kit", "objc2-foundation"]),
        "selected macOS window bindings must stay pinned to the reviewed surface"
    );
}

#[test]
fn window_core_has_no_direct_dependencies() {
    let metadata = workspace_metadata();
    let window = workspace_package(&metadata, WINDOW_CORE);
    assert!(normal_dependency_names(window).is_empty());
    assert!(unconditional_normal_dependency_names(window).is_empty());
    assert!(
        window.dependencies.is_empty(),
        "rgui-window must not add build, dev, or normal dependencies"
    );
}

#[test]
fn runtime_unconditional_dependencies_are_exactly_language_and_graphics_core() {
    let metadata = workspace_metadata();
    let runtime = workspace_package(&metadata, "rgui-runtime");
    let expected = name_set(&["rgui-lang", "rgui-graphics-core"]);
    assert_eq!(unconditional_normal_dependency_names(runtime), expected);
    assert_eq!(normal_dependency_names(runtime), expected);
}

#[test]
fn window_core_and_protected_layers_exclude_platform_and_window_libraries() {
    let metadata = workspace_metadata();
    let protected_roots = [
        WINDOW_CORE,
        "rgui-runtime",
        "rgui-lang",
        "rgui-graphics-core",
        "rgui-graphics-cpu",
        "rgui-graphics-gpu",
        "rgui-component-panel",
        "rgui-component-button",
        "rgui-component-counter-card",
    ];

    for root in protected_roots {
        let closure = closure_names(&metadata, &[root]);
        assert!(
            !closure.contains(MACOS_ADAPTER),
            "{root} must not depend on {MACOS_ADAPTER}"
        );
        if let Some(library) = closure
            .iter()
            .find(|name| is_window_runtime_for_protected_closure(name))
        {
            panic!("{root} must not depend on window library {library}");
        }
    }

    assert_eq!(
        closure_names(&metadata, &[WINDOW_CORE]),
        name_set(&[WINDOW_CORE])
    );
    assert_eq!(
        closure_names(&metadata, &[MACOS_ADAPTER]),
        name_set(&[
            MACOS_ADAPTER,
            WINDOW_CORE,
            "objc2",
            "objc2-app-kit",
            "objc2-core-foundation",
            "objc2-encode",
            "objc2-foundation",
            "bitflags",
            "dispatch2",
            "serde_core",
            "serde_derive",
        ])
    );
}

#[test]
fn macos_adapter_versions_match_pinned_requirements_lockfile_and_adr() {
    let metadata = workspace_metadata();
    let adapter = workspace_package(&metadata, MACOS_ADAPTER);
    let declared: BTreeMap<String, (String, Option<String>)> = adapter
        .dependencies
        .iter()
        .filter(|dependency| dependency.kind == DependencyKind::Normal)
        .map(|dependency| {
            (
                dependency.name.clone(),
                (
                    dependency.req.to_string(),
                    dependency.target.as_ref().map(ToString::to_string),
                ),
            )
        })
        .collect();
    let expected_declared = BTreeMap::from([
        (
            "objc2".to_owned(),
            ("=0.6.5".to_owned(), Some(MACOS_TARGET.to_owned())),
        ),
        (
            "objc2-app-kit".to_owned(),
            ("=0.3.2".to_owned(), Some(MACOS_TARGET.to_owned())),
        ),
        (
            "objc2-foundation".to_owned(),
            ("=0.3.2".to_owned(), Some(MACOS_TARGET.to_owned())),
        ),
        (WINDOW_CORE.to_owned(), ("^0.1.0".to_owned(), None)),
    ]);
    assert_eq!(declared, expected_declared);

    let packages: BTreeMap<PackageId, &Package> = metadata
        .packages
        .iter()
        .map(|package| (package.id.clone(), package))
        .collect();
    let mut resolved: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for package_id in normal_dependency_closure_package_ids(&metadata, &[MACOS_ADAPTER]) {
        let package = packages[&package_id];
        resolved
            .entry(package.name.clone())
            .or_default()
            .push(package.version.to_string());
    }
    let expected_resolved = BTreeMap::from([
        ("bitflags".to_owned(), vec!["2.13.2".to_owned()]),
        ("dispatch2".to_owned(), vec!["0.3.1".to_owned()]),
        ("objc2".to_owned(), vec!["0.6.5".to_owned()]),
        ("objc2-app-kit".to_owned(), vec!["0.3.2".to_owned()]),
        ("objc2-core-foundation".to_owned(), vec!["0.3.2".to_owned()]),
        ("objc2-encode".to_owned(), vec!["4.1.0".to_owned()]),
        ("objc2-foundation".to_owned(), vec!["0.3.2".to_owned()]),
        (MACOS_ADAPTER.to_owned(), vec!["0.1.0".to_owned()]),
        (WINDOW_CORE.to_owned(), vec!["0.1.0".to_owned()]),
        ("serde_core".to_owned(), vec!["1.0.230".to_owned()]),
        ("serde_derive".to_owned(), vec!["1.0.230".to_owned()]),
    ]);
    assert_eq!(resolved, expected_resolved);

    let adr_path = metadata
        .workspace_root
        .as_std_path()
        .join("docs/adr/0001-macos-window-event-loop-library.md");
    let adr = fs::read_to_string(&adr_path).expect("window ADR must exist");
    for expected in [
        "objc2 = \"=0.6.5\"",
        "objc2-app-kit = \"=0.3.2\"",
        "objc2-foundation = \"=0.3.2\"",
        "objc2-core-foundation = \"=0.3.2\"",
    ] {
        assert!(
            adr.contains(expected),
            "ADR must record pinned dependency {expected}"
        );
    }
}

#[test]
fn window_dependency_closure_stays_within_workspace_msrv() {
    let metadata = workspace_metadata();
    let packages: BTreeMap<PackageId, &Package> = metadata
        .packages
        .iter()
        .map(|package| (package.id.clone(), package))
        .collect();
    let workspace_msrv = Version::new(1, 85, 0);

    for package_id in normal_dependency_closure_package_ids(&metadata, &[MACOS_ADAPTER]) {
        let package = packages[&package_id];
        let rust_version = package.rust_version.as_ref().unwrap_or_else(|| {
            panic!(
                "{} {} must declare rust-version so MSRV compatibility is auditable",
                package.name, package.version
            )
        });
        assert!(
            rust_version <= &workspace_msrv,
            "{} {} requires Rust {rust_version}, above workspace MSRV {workspace_msrv}",
            package.name,
            package.version
        );
    }
}

#[test]
fn window_dependency_licenses_are_permissive_and_in_allowlist() {
    let metadata = workspace_metadata();
    let packages: BTreeMap<PackageId, &Package> = metadata
        .packages
        .iter()
        .map(|package| (package.id.clone(), package))
        .collect();

    for package_id in normal_dependency_closure_package_ids(&metadata, &[MACOS_ADAPTER]) {
        let package = packages[&package_id];
        if metadata.workspace_members.contains(&package.id) {
            assert!(
                package
                    .license
                    .as_deref()
                    .is_none_or(license_expression_is_allowed),
                "workspace package {} declares an unexpected license",
                package.name
            );
            continue;
        }
        let license = package.license.as_deref().unwrap_or_else(|| {
            panic!(
                "{} {} must declare a license for dependency review",
                package.name, package.version
            )
        });
        assert!(
            license_expression_is_allowed(license),
            "{} {} license {license} is outside the reviewed permissive allowlist",
            package.name,
            package.version
        );
    }
}
