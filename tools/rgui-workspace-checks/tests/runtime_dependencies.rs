use std::collections::BTreeSet;

use cargo_metadata::MetadataCommand;
use rgui_workspace_checks::runtime_closure_without_proc_macro_children;

fn workspace_metadata() -> cargo_metadata::Metadata {
    let mut command = MetadataCommand::new();
    let mut options = vec!["--offline".to_owned()];
    if let Ok(config) = std::env::var("RGUI_CARGO_METADATA_CONFIG") {
        options.extend(["--config".to_owned(), config]);
    }
    command.other_options(options);
    command.exec().unwrap()
}

#[test]
fn runtime_graph_bans_dynamic_engines_jit_gc_and_macro_parser_dependencies() {
    let metadata = workspace_metadata();
    let runtime_roots = [
        "rgui-lang",
        "rgui-runtime",
        "rgui-component-panel",
        "rgui-component-button",
        "rgui-component-counter-card",
        "rgui-vertical-slice",
    ];
    let forbidden = [
        "quick-js",
        "quickjs",
        "rquickjs",
        "boa_engine",
        "boa_parser",
        "boa_gc",
        "rhai",
        "deno_core",
        "v8",
        "rusty_v8",
        "mozjs",
        "javascriptcore",
        "mlua",
        "rlua",
        "wasmtime",
        "wasmer",
        "wasmi",
        "wasm3",
        "cranelift",
        "cranelift-codegen",
        "dynasmrt",
        "gc",
        "gc-arena",
        "html5ever",
        "cssparser",
        "swc_ecma_parser",
        "oxc_parser",
        "syn",
        "quote",
        "proc-macro2",
    ];
    let graph = runtime_closure_without_proc_macro_children(&metadata, &runtime_roots);
    for name in forbidden {
        assert!(
            !graph.contains(name),
            "forbidden runtime dependency: {name}"
        );
    }
    assert!(
        !graph.contains("trybuild"),
        "dev-dependencies must be ignored"
    );

    let workspace_members: BTreeSet<_> = metadata.workspace_members.iter().cloned().collect();
    let parser_manifests: Vec<_> = metadata
        .packages
        .iter()
        .filter(|package| workspace_members.contains(&package.id))
        .filter(|package| {
            package.dependencies.iter().any(|dep| {
                dep.kind == cargo_metadata::DependencyKind::Normal
                    && matches!(dep.name.as_ref(), "syn" | "quote" | "proc-macro2")
            })
        })
        .map(|package| package.manifest_path.clone())
        .collect();
    assert_eq!(
        parser_manifests.len(),
        1,
        "rgui-macros/Cargo.toml 必须是唯一声明编译期解析依赖的 manifest"
    );
    assert!(parser_manifests[0].ends_with("rgui-macros/Cargo.toml"));

    let macros = metadata
        .packages
        .iter()
        .find(|package| package.name.as_str() == "rgui-macros")
        .unwrap();
    let macro_deps: BTreeSet<_> = macros
        .dependencies
        .iter()
        .map(|dep| dep.name.as_str())
        .collect();
    assert!(macro_deps.contains("syn"));
    assert!(macro_deps.contains("quote"));
    assert!(macro_deps.contains("proc-macro2"));
}

#[test]
fn runtime_depends_only_on_language_and_graphics_core_closure() {
    let metadata = workspace_metadata();
    let runtime_closure = runtime_closure_without_proc_macro_children(&metadata, &["rgui-runtime"]);

    assert!(runtime_closure.contains("rgui-lang"));
    assert!(runtime_closure.contains("rgui-graphics-core"));
    for forbidden in [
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
        "cocoa",
        "core-graphics",
        "raw-window-handle",
        "rgui-component-panel",
        "rgui-component-button",
        "rgui-component-counter-card",
        "rgui-vertical-slice",
        "rgui-workspace-checks",
    ] {
        assert!(
            !runtime_closure.contains(forbidden),
            "rgui-runtime must not depend on {forbidden}"
        );
    }

    let runtime = metadata
        .packages
        .iter()
        .find(|package| package.name.as_str() == "rgui-runtime")
        .expect("rgui-runtime package must exist");
    let direct = rgui_workspace_checks::normal_dependency_names(runtime);
    let expected: BTreeSet<String> = ["rgui-lang", "rgui-graphics-core"]
        .into_iter()
        .map(str::to_owned)
        .collect();
    assert_eq!(direct, expected);
}
