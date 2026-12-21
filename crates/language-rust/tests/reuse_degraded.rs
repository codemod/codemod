//! A workspace loaded without its dependencies (offline, nothing
//! downloaded) is reused like any other, until a download could complete
//! it: then it loads again. Its own binary: it points `CARGO_HOME` at an
//! empty folder for the whole process.

#[path = "semantic/support/mod.rs"]
mod support;
use language_rust::{clear_workspace_cache, workspace_loads};
use support::Project;

#[test]
fn a_degraded_load_is_reused_offline_and_loaded_again_after_a_download() {
    let cargo_home = tempfile::tempdir().unwrap();
    std::env::set_var("CARGO_HOME", cargo_home.path());
    clear_workspace_cache();

    // `itoa` isn't downloaded: `cargo metadata --offline` fails, and the
    // crate graph comes from the manifest alone.
    let mut shop = Project::fresh(&[
        (
            "Cargo.toml",
            "[package]\nname = \"shop\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\nitoa = \"1\"\n",
        ),
        ("src/lib.rs", "pub fn vat(net: u32) -> u32 { net / 5 }\npub fn total(net: u32) -> u32 { vat(net) }\n"),
    ]);
    let loads = workspace_loads();
    assert_eq!(shop.references("src/lib.rs", "vat").len(), 1);
    assert_eq!(workspace_loads(), loads + 1);

    // Fully offline, nothing changes: the next steps reuse it.
    for _ in 0..2 {
        shop.next_step();
        assert_eq!(shop.references("src/lib.rs", "vat").len(), 1);
    }
    assert_eq!(
        workspace_loads(),
        loads + 1,
        "an offline workspace was loaded again"
    );

    // `cargo fetch` adds to the registry: the next step loads again.
    std::fs::create_dir_all(cargo_home.path().join("registry/cache/index.crates.io-0")).unwrap();
    shop.next_step();
    assert_eq!(shop.references("src/lib.rs", "vat").len(), 1);
    assert_eq!(workspace_loads(), loads + 2);

    // A full load (no dependencies to miss) doesn't watch the registry.
    let mut plain = Project::fresh(&[(
        "src/lib.rs",
        "pub fn vat(net: u32) -> u32 { net / 5 }\npub fn total(net: u32) -> u32 { vat(net) }\n",
    )]);
    plain.references("src/lib.rs", "vat");
    plain.next_step();
    plain.references("src/lib.rs", "vat");
    let loads = workspace_loads();
    std::fs::create_dir_all(cargo_home.path().join("registry/cache/index.crates.io-1")).unwrap();
    plain.next_step();
    plain.references("src/lib.rs", "vat");
    assert_eq!(workspace_loads(), loads, "a full load was loaded again");
}
