//! symbols(rust) module functions: a module path to its file, a file back
//! to the path that reaches it, and who brings a module in.

use crate::support::Project;

#[test]
fn an_excluded_nested_workspace_can_use_a_parent_workspace_path_dependency_offline() {
    let project = Project::new(&[
        (
            "Cargo.toml",
            "[workspace]\nmembers = [\"core\"]\nexclude = [\"fuzz\"]\nresolver = \"2\"\n\
             [workspace.package]\nedition = \"2021\"\n",
        ),
        (
            "core/Cargo.toml",
            "[package]\nname = \"core-lib\"\nversion = \"0.1.0\"\nedition.workspace = true\n",
        ),
        ("core/src/lib.rs", "pub fn work() {}\n"),
        (
            "fuzz/Cargo.toml",
            "[workspace]\nresolver = \"2\"\n[package]\nname = \"runner\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\
             [dependencies]\ncore-lib = { path = \"../core\" }\ncodemod-offline-fixture-unavailable = \"1\"\n",
        ),
        ("fuzz/src/main.rs", "fn main() { core_lib::work(); }\n"),
    ]);
    assert_eq!(
        project.definition("fuzz/src/main.rs", "work").as_deref(),
        Some("core/src/lib.rs:work")
    );
    assert!(crate::support::has(
        &project.callers("core/src/lib.rs", "work"),
        "fuzz/src/main.rs:fn main()"
    ));
}

#[test]
fn default_feature_modules_resolve_when_registry_dependencies_are_missing() {
    let project = Project::new(&[
        (
            "Cargo.toml",
            "[package]\nname = \"shop\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\
             [features]\ndefault = [\"umbrella\"]\numbrella = [\"gated\"]\ngated = []\nunused = []\n\
             [dependencies]\ncodemod-offline-fixture-unavailable = \"1\"\n",
        ),
        (
            "src/lib.rs",
            "#[cfg(feature = \"gated\")]\nmod gated;\n#[cfg(feature = \"unused\")]\nmod unused;\n",
        ),
        ("src/gated.rs", "fn helper() {}\nfn run() { helper(); }\n"),
        ("src/unused.rs", "fn helper() {}\nfn run() { helper(); }\n"),
    ]);
    assert_eq!(
        project.definition("src/gated.rs", "helper#2").as_deref(),
        Some("src/gated.rs:helper")
    );
    assert_eq!(project.definition("src/unused.rs", "helper#2"), None);
}

#[test]
fn a_local_dev_dependency_resolves_from_an_example_in_the_manifest_fallback() {
    let project = Project::new(&[
        (
            "Cargo.toml",
            "[workspace]\nmembers = [\"helper\"]\nresolver = \"2\"\n\
            [workspace.dependencies]\nhelper = { path = \"helper\" }\n\
            [package]\nname = \"outer\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\
            [dependencies]\ncodemod-offline-fixture-unavailable = \"1\"\n\
            [dev-dependencies]\nhelper.workspace = true\n\
            [[example]]\nname = \"demo\"\ntest = true\n",
        ),
        ("src/lib.rs", "pub fn not_an_example() { helper::work(); }"),
        ("examples/demo.rs", "fn main() { helper::work(); }"),
        (
            "helper/Cargo.toml",
            "[package]\nname = \"helper\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
        ),
        ("helper/src/lib.rs", "pub fn work() {}"),
    ]);
    assert_eq!(
        project.definition("examples/demo.rs", "work").as_deref(),
        Some("helper/src/lib.rs:work")
    );
    assert_eq!(project.definition("src/lib.rs", "work"), None);
}

#[test]
fn a_nested_cargo_workspace_has_definitions_and_callers() {
    let project = Project::new(&[
        (
            "Cargo.toml",
            "[workspace]\n[package]\nname = \"outer\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
        ),
        ("src/lib.rs", "pub fn outer() {}\n"),
        (
            "examples/Cargo.toml",
            "[workspace]\nmembers = [\"hello\"]\nresolver = \"2\"\n",
        ),
        (
            "examples/hello/Cargo.toml",
            "[package]\nname = \"hello\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
        ),
        (
            "examples/hello/src/main.rs",
            "fn handler() {}\nfn main() { handler(); }\n",
        ),
    ]);
    let file = "examples/hello/src/main.rs";
    assert_eq!(
        project.definition(file, "handler#2").as_deref(),
        Some("examples/hello/src/main.rs:handler")
    );
    assert!(crate::support::has(
        &project.callers(file, "handler"),
        "fn main()"
    ));
    assert!(crate::support::has(&project.entry_points(), "outer::outer"));
    assert!(crate::support::has(
        &project.entry_points(),
        "main hello main"
    ));

    use language_core::SemanticProvider;
    let legacy = language_rust::RaSemanticProvider::workspace_scope(project.path(""))
        .with_2_1_resolution(true);
    assert!(legacy
        .get_definition(
            &project.path(file),
            project.range(file, "handler#2"),
            Default::default(),
        )
        .unwrap()
        .is_none());
}

/// A package a nested workspace `exclude`s belongs to the workspace above
/// that lists it (hickory-dns: `conformance/Cargo.toml` excludes
/// `test-server`, a member of the root workspace). Analyzed in the nested
/// workspace's database, its files had no definitions or callers.
#[test]
fn a_package_a_nested_workspace_excludes_is_analyzed_in_the_workspace_that_has_it() {
    let project = Project::new(&[
        (
            "Cargo.toml",
            "[workspace]\nmembers = [\"conformance/server\"]\nresolver = \"2\"\n",
        ),
        (
            "conformance/Cargo.toml",
            "[workspace]\nmembers = [\"suite\"]\nexclude = [\"server\"]\nresolver = \"2\"\n",
        ),
        (
            "conformance/suite/Cargo.toml",
            "[package]\nname = \"suite\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
        ),
        ("conformance/suite/src/lib.rs", "pub fn case() {}\n"),
        (
            "conformance/server/Cargo.toml",
            "[package]\nname = \"server\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
        ),
        (
            "conformance/server/src/main.rs",
            "fn handler() {}\nfn main() { handler(); }\n",
        ),
    ]);
    let file = "conformance/server/src/main.rs";
    assert_eq!(
        project.definition(file, "handler#2").as_deref(),
        Some("conformance/server/src/main.rs:handler")
    );
    assert!(crate::support::has(
        &project.callers(file, "handler"),
        "fn main()"
    ));
    // The nested workspace's own members still load in it.
    assert!(crate::support::has(&project.entry_points(), "suite::case"));
}

fn shop() -> Project {
    Project::new(&[
        ("src/lib.rs", "pub mod billing;\nmod report;\n"),
        ("src/billing/mod.rs", "pub mod invoice;\n"),
        ("src/billing/invoice.rs", "pub fn issue() {}\n"),
        (
            "src/report.rs",
            "use crate::billing::invoice;\npub fn run() { invoice::issue() }\n",
        ),
    ])
}

#[test]
fn a_module_file_outside_the_shared_slots_is_written() {
    let shop = Project::new(&[
        (
            "src/lib.rs",
            "mod ledger;\npub fn run() { ledger::post() }\n",
        ),
        ("src/ledger.rs", "pub fn post() {}\n"),
    ]);
    assert_eq!(
        shop.definition("src/lib.rs", "post"),
        Some("src/ledger.rs:post".to_string())
    );
}

#[test]
fn a_crate_path_resolves_to_the_module_file() {
    let shop = shop();
    use language_core::SemanticProvider;
    let found = shop
        .provider()
        .resolve_module(&shop.path("src/report.rs"), "crate::billing::invoice")
        .unwrap();
    assert_eq!(found, Some(shop.path("src/billing/invoice.rs")));
}

#[test]
fn a_super_path_resolves_from_the_file_s_module() {
    let shop = shop();
    use language_core::SemanticProvider;
    let found = shop
        .provider()
        .resolve_module(&shop.path("src/billing/invoice.rs"), "super")
        .unwrap();
    assert_eq!(found, Some(shop.path("src/billing/mod.rs")));
}

#[test]
fn a_file_is_reached_by_its_crate_path() {
    let shop = shop();
    use language_core::SemanticProvider;
    let found = shop
        .provider()
        .specifier_for(
            &shop.path("src/report.rs"),
            &shop.path("src/billing/invoice.rs"),
            &Default::default(),
        )
        .unwrap();
    assert_eq!(found.as_deref(), Some("crate::billing::invoice"));
}

#[test]
fn importers_are_the_mod_declaration_and_the_use_items() {
    let shop = shop();
    use language_core::SemanticProvider;
    let found = shop
        .provider()
        .importers(&shop.path("src/billing/invoice.rs"))
        .unwrap();
    let mut importers: Vec<String> = found
        .files
        .iter()
        .flat_map(|f| {
            let file = f
                .file_path
                .strip_prefix(shop.path(""))
                .unwrap()
                .display()
                .to_string();
            f.importers
                .iter()
                .map(move |i| format!("{file}: {}", i.specifier))
        })
        .collect();
    importers.sort();
    assert_eq!(
        importers,
        [
            "src/billing/mod.rs: mod invoice",
            "src/report.rs: crate::billing::invoice"
        ]
    );
}
