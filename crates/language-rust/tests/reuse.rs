//! A workflow makes a provider per step; the loaded workspace is kept for
//! the next provider of the same root, with the texts earlier steps wrote.
//! The kept workspace and the load count are per process, so the tests
//! take turns.

#[path = "semantic/support/mod.rs"]
mod support;
use language_core::SemanticProvider;
use language_rust::{clear_workspace_cache, workspace_loads};
use std::sync::{Mutex, MutexGuard};
use support::Project;

static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

fn turn() -> MutexGuard<'static, ()> {
    let turn = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    clear_workspace_cache();
    turn
}

#[test]
fn a_later_step_reuses_the_workspace_and_sees_earlier_edits() {
    let _turn = turn();
    let mut shop = Project::fresh(&[
        (
            "src/lib.rs",
            "mod tax;\nuse tax::vat;\npub fn total(net: u32) -> u32 { net + vat(net) }\n",
        ),
        ("src/tax.rs", "pub fn vat(net: u32) -> u32 { net / 5 }\n"),
    ]);
    let loads = workspace_loads();
    assert_eq!(
        shop.references("src/tax.rs", "vat"),
        ["src/lib.rs:vat", "src/lib.rs:vat"]
    );
    assert_eq!(workspace_loads(), loads + 1);

    // Step 1 renames `vat` to `levy` on disk; step 2 asks about `levy`.
    shop.write("src/tax.rs", "pub fn levy(net: u32) -> u32 { net / 5 }\n");
    shop.write(
        "src/lib.rs",
        "mod tax;\nuse tax::levy;\npub fn total(net: u32) -> u32 { net + levy(net) }\n",
    );
    shop.next_step();
    assert_eq!(
        shop.references("src/tax.rs", "levy"),
        ["src/lib.rs:levy", "src/lib.rs:levy"]
    );
    assert_eq!(
        shop.definition("src/lib.rs", "levy(net)").as_deref(),
        Some("src/tax.rs:levy")
    );
    assert_eq!(
        workspace_loads(),
        loads + 1,
        "the workspace was loaded again"
    );

    // A dry-run step pins texts that aren't on disk; the next step sees the
    // disk again, not those.
    let lib = shop.path("src/lib.rs");
    shop.provider()
        .notify_file_processed(
            &lib,
            "mod tax;\npub fn total(net: u32) -> u32 { tax::levy(net) + tax::levy(1) + tax::levy(2) }\n",
        )
        .unwrap();
    assert_eq!(shop.references("src/tax.rs", "levy").len(), 3);
    shop.next_step();
    assert_eq!(
        shop.references("src/tax.rs", "levy"),
        ["src/lib.rs:levy", "src/lib.rs:levy"]
    );
    assert_eq!(workspace_loads(), loads + 1);

    // A new file changes what the workspace holds: it loads again.
    shop.write(
        "src/extra.rs",
        "pub fn more() -> u32 { crate::tax::levy(2) }\n",
    );
    shop.write(
        "src/lib.rs",
        "mod tax;\nmod extra;\nuse tax::levy;\npub fn total(net: u32) -> u32 { net + levy(net) }\n",
    );
    shop.next_step();
    assert_eq!(
        shop.references("src/tax.rs", "levy"),
        ["src/extra.rs:levy", "src/lib.rs:levy", "src/lib.rs:levy"]
    );
    assert_eq!(workspace_loads(), loads + 2);

    // So does a changed manifest.
    shop.write(
        "Cargo.toml",
        "[package]\nname = \"shop\"\nversion = \"0.2.0\"\nedition = \"2021\"\n",
    );
    shop.next_step();
    assert_eq!(shop.references("src/tax.rs", "levy").len(), 3);
    assert_eq!(workspace_loads(), loads + 3);

    // And a Cargo config, in a hidden folder.
    shop.write(".cargo/config.toml", "[build]\nrustflags = []\n");
    shop.next_step();
    assert_eq!(shop.references("src/tax.rs", "levy").len(), 3);
    assert_eq!(workspace_loads(), loads + 4);
}

#[test]
fn a_workspace_loaded_before_a_clear_is_not_kept() {
    let _turn = turn();
    let mut shop = Project::fresh(&[("src/lib.rs", "pub fn vat(net: u32) -> u32 { net / 5 }\n")]);
    shop.references("src/lib.rs", "vat");
    // A host ends its run while this step's provider is still alive.
    clear_workspace_cache();
    shop.next_step();
    assert_eq!(language_rust::kept_workspaces(), 0);
    let loads = workspace_loads();
    shop.references("src/lib.rs", "vat");
    assert_eq!(workspace_loads(), loads + 1);
    // Kept as usual after that.
    shop.next_step();
    assert_eq!(language_rust::kept_workspaces(), 1);
}

const LIB_MANIFEST: &str = "[package]\nname = \"lib\"\nversion = \"0.1.0\"\nedition = \"2021\"\n";
const APP_MANIFEST: &str = "[package]\nname = \"app\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\nlib = { path = \"../lib\" }\n";

/// Ask, then ask again in a new step (the first load writes `Cargo.lock`).
fn settle(project: &mut Project, ask: impl Fn(&Project)) {
    ask(project);
    project.next_step();
    ask(project);
}

/// The same question on a freshly loaded workspace.
fn fresh(project: &mut Project, ask: impl Fn(&Project) -> Option<String>) -> Option<String> {
    project.next_step();
    clear_workspace_cache();
    ask(project)
}

#[test]
fn an_edit_to_a_path_dependency_outside_the_root_is_seen_by_the_next_step() {
    let _turn = turn();
    let mut app = Project::with_root(
        "app",
        &[
            ("lib/Cargo.toml", LIB_MANIFEST),
            (
                "lib/src/lib.rs",
                "pub fn vat(net: u32) -> u32 { net / 5 }\n",
            ),
            ("app/Cargo.toml", APP_MANIFEST),
            (
                "app/src/lib.rs",
                "pub fn total(net: u32) -> u32 { net + lib::vat(net) }\n",
            ),
        ],
    );
    settle(&mut app, |p| {
        assert!(p.definition("src/lib.rs", "vat(net)").is_some());
    });

    // A shell step renames `vat` in the dependency and its use in the app.
    app.write(
        "../lib/src/lib.rs",
        "pub fn levy(net: u32) -> u32 { net / 5 }\n",
    );
    app.write(
        "src/lib.rs",
        "pub fn total(net: u32) -> u32 { net + lib::levy(net) }\n",
    );
    let loads = workspace_loads();
    app.next_step();
    let ask = |p: &Project| p.definition("src/lib.rs", "levy(net)");
    let found = ask(&app);
    assert_eq!(workspace_loads(), loads, "the workspace was loaded again");
    assert!(found.is_some());
    assert_eq!(found, fresh(&mut app, ask));
}

#[test]
fn a_new_module_in_a_sibling_workspace_member_is_seen_by_the_next_step() {
    let _turn = turn();
    let mut app = Project::with_root(
        "app",
        &[
            (
                "Cargo.toml",
                "[workspace]\nmembers = [\"app\", \"lib\"]\nresolver = \"2\"\n",
            ),
            ("lib/Cargo.toml", LIB_MANIFEST),
            (
                "lib/src/lib.rs",
                "pub fn vat(net: u32) -> u32 { net / 5 }\n",
            ),
            ("app/Cargo.toml", APP_MANIFEST),
            (
                "app/src/lib.rs",
                "pub fn total(net: u32) -> u32 { net + lib::vat(net) }\n",
            ),
        ],
    );
    settle(&mut app, |p| {
        assert!(p.definition("src/lib.rs", "vat(net)").is_some());
    });

    // A step adds a module to the sibling crate and calls it from the app.
    app.write("../lib/src/extra.rs", "pub fn more() -> u32 { 2 }\n");
    app.write(
        "../lib/src/lib.rs",
        "pub mod extra;\npub fn vat(net: u32) -> u32 { net / 5 }\n",
    );
    app.write(
        "src/lib.rs",
        "pub fn total(net: u32) -> u32 { net + lib::vat(net) + lib::extra::more() }\n",
    );
    app.next_step();
    let ask = |p: &Project| p.definition("src/lib.rs", "more()");
    let found = ask(&app);
    assert!(found.is_some());
    assert_eq!(found, fresh(&mut app, ask));
}
