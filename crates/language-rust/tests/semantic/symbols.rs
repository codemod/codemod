//! symbols(rust) and types(rust): where a name is declared, every place
//! it is used, and what type rust-analyzer infers for a value.

use crate::support::{has, Project};

#[test]
fn references_point_to_the_template_token_not_each_macro_invocation() {
    use language_core::SemanticProvider;

    let file = "src/lib.rs";
    let source = r#"fn helper() {}
macro_rules! invoke { () => { helper() }; }
fn direct() { helper(); }
fn generated() { invoke!(); invoke!(); }
"#;
    let project = Project::new(&[(file, source)]);
    let ranges = |provider: &language_rust::RaSemanticProvider| {
        provider
            .find_references(&project.path(file), project.range(file, "helper"))
            .unwrap()
            .files
            .into_iter()
            .flat_map(|f| f.locations)
            .map(|location| location.range)
            .collect::<Vec<_>>()
    };
    assert_eq!(
        ranges(project.provider()),
        [
            project.range(file, "helper#2"),
            project.range(file, "helper#3"),
        ]
    );
    let compat = language_rust::RaSemanticProvider::workspace_scope(project.path(""))
        .with_2_1_resolution(true);
    assert_eq!(ranges(&compat), [project.range(file, "helper#3")]);
}

#[test]
fn a_name_imported_with_use_is_declared_in_its_module() {
    let shop = Project::new(&[
        (
            "src/lib.rs",
            "mod tax;\nuse tax::vat;\npub fn total(net: u32) -> u32 { net + vat(net) }\n",
        ),
        ("src/tax.rs", "pub fn vat(net: u32) -> u32 { net / 5 }\n"),
    ]);
    assert_eq!(
        shop.definition("src/lib.rs", "vat(net)").as_deref(),
        Some("src/tax.rs:vat")
    );
}

#[test]
fn a_method_call_is_declared_in_its_impl() {
    let shop = Project::new(&[(
        "src/lib.rs",
        "pub struct Cart;\nimpl Cart { pub fn sum(&self) -> u32 { 0 } }\npub fn f(c: Cart) -> u32 { c.sum() }\n",
    )]);
    let declared = shop.definition("src/lib.rs", "sum()").unwrap();
    assert_eq!(declared, "src/lib.rs:sum");
    assert_eq!(
        shop.range("src/lib.rs", "sum"),
        shop.range("src/lib.rs", "sum#1")
    );
}

#[test]
fn a_local_is_declared_at_its_let() {
    let shop = Project::new(&[(
        "src/lib.rs",
        "pub fn f() -> u32 { let total = 1; total + 1 }\n",
    )]);
    assert_eq!(
        shop.definition("src/lib.rs", "total#2").as_deref(),
        Some("src/lib.rs:total")
    );
}

#[test]
fn references_follow_use_as_aliases() {
    let shop = Project::new(&[
        (
            "src/lib.rs",
            "mod util;\nmod other;\npub use util::helper as exported;\nuse util::helper as h;\npub fn a() -> u32 { h() + exported() }\n",
        ),
        ("src/util.rs", "pub fn helper() -> u32 { 1 }\n"),
        (
            "src/other.rs",
            "use crate::exported as again;\npub fn b() -> u32 { again() + crate::exported() }\n",
        ),
    ]);
    let expected = [
        "src/lib.rs:helper",
        "src/lib.rs:exported",
        "src/lib.rs:helper",
        "src/lib.rs:h",
        "src/lib.rs:h",
        "src/lib.rs:exported",
        "src/other.rs:exported",
        "src/other.rs:again",
        "src/other.rs:again",
        "src/other.rs:exported",
    ];
    assert_eq!(shop.references("src/util.rs", "helper"), expected);
    // Asked at a use of the alias, the answer is the same.
    assert_eq!(shop.references("src/lib.rs", "h()"), expected);
}

/// Each module imports the function under its own name: none of them is a
/// chain, so how many there are must not end the search.
#[test]
fn references_follow_every_one_of_many_shallow_aliases() {
    const MODULES: usize = 40;
    let mut lib = "mod util;\n".to_string();
    for i in 0..MODULES {
        lib.push_str(&format!(
            "mod m{i} {{ use crate::util::helper as alias_{i}; pub fn f() -> u32 {{ alias_{i}() }} }}\n"
        ));
    }
    let shop = Project::new(&[
        ("src/lib.rs", &lib),
        ("src/util.rs", "pub fn helper() -> u32 { 1 }\n"),
    ]);
    let found = shop.references("src/util.rs", "helper");
    let missing: Vec<usize> = (0..MODULES)
        .filter(|i| {
            let alias = format!("src/lib.rs:alias_{i}");
            found.iter().filter(|name| **name == alias).count() != 2
        })
        .collect();
    assert!(
        missing.is_empty(),
        "aliases without their uses: {missing:?}"
    );
    assert_eq!(found.len(), 3 * MODULES);
}

/// Aliases of aliases, however long the chain.
#[test]
fn references_follow_long_alias_chains() {
    const LINKS: usize = 40;
    let mut lib = "mod util;\nmod c0 { pub use crate::util::helper as n0; }\n".to_string();
    for i in 1..LINKS {
        lib.push_str(&format!(
            "mod c{i} {{ pub use crate::c{0}::n{0} as n{i}; }}\n",
            i - 1
        ));
    }
    lib.push_str(&format!("fn last() -> u32 {{ c{0}::n{0}() }}\n", LINKS - 1));
    let shop = Project::new(&[
        ("src/lib.rs", &lib),
        ("src/util.rs", "pub fn helper() -> u32 { 1 }\n"),
    ]);
    let found = shop.references("src/util.rs", "helper");
    // `helper`, then each name where it is made and where it is used.
    assert_eq!(found.len(), 1 + 2 * LINKS, "{found:?}");
}

/// Names that come back around (`x`, `y`, `x`), and imports that only name
/// each other: every use is found once, and the search ends.
#[test]
fn references_end_on_alias_cycles() {
    let shop = Project::new(&[
        (
            "src/lib.rs",
            "mod util;\nmod a { pub use crate::util::helper as x; }\nmod b { pub use crate::a::x as y; }\nmod c { pub use crate::b::y as x; }\nmod d { pub use crate::e::x as y; }\nmod e { pub use crate::d::y as x; }\npub fn f() -> u32 { c::x() + b::y() }\n",
        ),
        ("src/util.rs", "pub fn helper() -> u32 { 1 }\n"),
    ]);
    assert_eq!(
        shop.references("src/util.rs", "helper"),
        ["helper", "x", "x", "y", "y", "x", "x", "y"].map(|name| format!("src/lib.rs:{name}"))
    );
}

#[test]
fn references_cover_every_file_of_the_crate() {
    let shop = Project::new(&[
        (
            "src/lib.rs",
            "mod tax;\nmod order;\npub fn report() -> u32 { tax::vat(1) }\n",
        ),
        ("src/tax.rs", "pub fn vat(net: u32) -> u32 { net / 5 }\n"),
        (
            "src/order.rs",
            "use crate::tax::vat;\npub fn total() -> u32 { vat(2) }\n",
        ),
    ]);
    assert_eq!(
        shop.references("src/tax.rs", "vat"),
        ["src/lib.rs:vat", "src/order.rs:vat", "src/order.rs:vat"]
    );
}

#[test]
fn a_let_without_a_type_has_its_inferred_type() {
    let shop = Project::new(&[(
        "src/lib.rs",
        "pub fn names() -> usize { let all = vec![String::new()]; all.len() }\n",
    )]);
    assert_eq!(
        shop.type_of("src/lib.rs", "all").as_deref(),
        Some("Vec<String>")
    );
}

#[test]
fn a_method_call_has_the_type_it_returns() {
    let shop = Project::new(&[(
        "src/lib.rs",
        "pub fn first(xs: &[u32]) -> u32 { let x = xs.first(); x.copied().unwrap_or(0) }\n",
    )]);
    assert_eq!(
        shop.type_of("src/lib.rs", "xs.first()").as_deref(),
        Some("Option<&u32>")
    );
}

#[test]
fn a_type_alias_reports_the_type_on_its_right_hand_side() {
    let shop = Project::new(&[(
        "src/lib.rs",
        "pub struct TripleDh;\n pub type Ke = TripleDh;\n",
    )]);
    assert_eq!(
        shop.type_of("src/lib.rs", "type Ke = TripleDh").as_deref(),
        Some("TripleDh")
    );
}

#[test]
fn a_trait_call_span_selects_the_method_not_the_receiver() {
    let shop = Project::new(&[(
        "src/lib.rs",
        "mod signing { pub trait Signer { fn sign(&self, msg: u8) -> u8; } }\n\
         pub fn seal(key: &impl signing::Signer, msg: u8) -> u8 { key.sign(msg) }\n",
    )]);
    for query in ["key.sign(msg)", "key.sign", "sign(msg)"] {
        assert_eq!(
            shop.definition("src/lib.rs", query).as_deref(),
            Some("src/lib.rs:sign"),
            "{query}"
        );
    }
    assert_eq!(
        shop.definition("src/lib.rs", "key#2").as_deref(),
        Some("src/lib.rs:key")
    );
    assert!(has(
        &shop.references("src/lib.rs", "key.sign(msg)"),
        ":sign"
    ));
}

#[test]
fn a_function_has_its_signature_as_type() {
    let shop = Project::new(&[("src/lib.rs", "pub fn vat(net: u32) -> u32 { net / 5 }\n")]);
    assert_eq!(
        shop.type_of("src/lib.rs", "vat").as_deref(),
        Some("pub fn vat(net: u32) -> u32")
    );
}
