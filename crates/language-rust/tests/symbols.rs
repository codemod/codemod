//! symbols(rust) and types(rust): where a name is declared, every place
//! it is used, and what type rust-analyzer infers for a value.

mod support;
use support::{has, Project};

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
        ranges(&project.provider),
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
