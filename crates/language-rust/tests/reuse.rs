//! A workflow makes a provider per step; the loaded workspace is kept for
//! the next provider of the same root, with the texts earlier steps wrote.
//! One test in its own binary: the kept workspace and the load count are
//! per process.

mod support;
use language_core::SemanticProvider;
use language_rust::workspace_loads;
use support::Project;

#[test]
fn a_later_step_reuses_the_workspace_and_sees_earlier_edits() {
    let mut shop = Project::new(&[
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
    shop.provider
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
}
