//! callGraph(rust): which functions a function calls, and who calls it.
//! rust-analyzer resolves each call, so paths, methods and trait dispatch
//! all land on the function that runs.

mod support;

#[test]
fn dynamic_dispatch_includes_an_impl_declared_in_another_function() {
    let shop = support::Project::new(&[(
        "src/lib.rs",
        "pub trait Render { fn render(&self); }\n\
         pub fn execute(renderer: &dyn Render) { renderer.render(); }\n\
         pub fn build() {\n\
             struct Custom;\n\
             impl Render for Custom { fn render(&self) {} }\n\
             execute(&Custom);\n\
         }\n",
    )]);
    let callees = shop.callees("src/lib.rs", "execute");
    assert!(
        support::has(&callees, "src/lib.rs:fn render(&self) (type)"),
        "{callees:?}"
    );
}
use support::{has, Project};

#[test]
fn explicit_rustc_supplies_sysroot_without_cargo_or_proxies() {
    const CHILD: &str = "CODEMOD_TEST_RUSTC_WITHOUT_PROXIES";
    if std::env::var_os(CHILD).is_none() {
        use std::process::Command;

        let compiler = std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
        let output = Command::new(compiler)
            .args(["--print", "sysroot"])
            .output()
            .unwrap();
        assert!(output.status.success());
        let sysroot = std::path::Path::new(std::str::from_utf8(&output.stdout).unwrap().trim());
        let rustc = sysroot
            .join("bin")
            .join(format!("rustc{}", std::env::consts::EXE_SUFFIX));
        let empty = tempfile::tempdir().unwrap();
        // Isolate the environment from all of the other parallel tests.
        let status = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "explicit_rustc_supplies_sysroot_without_cargo_or_proxies",
            ])
            .env(CHILD, "1")
            .env("PATH", empty.path())
            .env("CARGO_HOME", empty.path())
            .env("CARGO", empty.path().join("missing-cargo"))
            .env("RUSTC", rustc)
            .status()
            .unwrap();
        assert!(status.success());
        return;
    }

    let project = Project::new(&[
        (
            "Cargo.toml",
            "[package]\nname = \"source-only\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
        ),
        (
            "src/lib.rs",
            r#"
use std::sync::Arc;
struct Runner;
impl Runner { fn execute(&self) {} }
struct Decoy;
impl Decoy { pub fn execute(&self) { let _ = 1; } }
struct Owner { runner: Arc<Runner> }
impl Owner {
    fn get(&self) -> Result<&Arc<Runner>, ()> { Ok(&self.runner) }
    fn entry(&self) -> Result<(), ()> {
        self.get()?.execute();
        self.runner.execute();
        Ok(())
    }
}
fn control(other: Arc<Decoy>) { other.execute(); }
fn opaque(value: missing::Type) { value.execute(); }
"#,
        ),
    ]);
    let source = "src/lib.rs";
    let declaration = "src/lib.rs:fn execute(&self) (method)";
    for call in ["self.get()?.execute()", "self.runner.execute()"] {
        assert_eq!(project.callees(source, call), [declaration], "{call}");
    }
    assert_eq!(
        project.callers(source, "execute(&self)"),
        ["src/lib.rs:fn entry(&self) -> Result<(), ()> (method)"; 2],
    );
    assert_eq!(
        project.callees(source, "other.execute()"),
        ["src/lib.rs:pub fn execute(&self) (method)"]
    );
    let opaque = project.callees(source, "value.execute()");
    assert!(
        opaque.iter().all(|target| target.ends_with("(unresolved)")),
        "{opaque:?}"
    );
}

#[test]
fn fallible_calls_keep_their_targets_with_manifest_only_loading() {
    let project = Project::new(&[
        (
            "rust-toolchain.toml",
            "[toolchain]\nchannel = \"codemod-fixture-missing-toolchain\"\n",
        ),
        (
            "Cargo.toml",
            "cargo-features = [\"unknown-codemod-feature\"]\n\
             [package]\nname = \"fallible-test\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
        ),
        ("src/lib.rs", "mod client;\nmod helper;"),
        (
            "src/client.rs",
            r#"
use crate::helper::{self, Builder};

pub fn direct() -> Result<(), ()> { helper::check()?; Ok(()) }
pub async fn awaited(b: Builder) -> Result<(), ()> { b.connect().await?; Ok(()) }
pub fn built() -> Result<(), ()> { Builder::new()?.build(); Ok(()) }
pub async fn chained(b: Builder) -> Result<(), ()> { (b.connect().await?).build(); Ok(()) }
pub fn optional() -> Option<()> { helper::maybe()?.build(); Some(()) }
pub fn unknown(b: unknown::Result<Builder, ()>) -> Result<(), ()> { b?.build(); Ok(()) }
"#,
        ),
        (
            "src/helper.rs",
            r#"
pub struct Builder;
type Fallible<T> = Result<T, ()>;
pub fn check() -> Fallible<()> { Ok(()) }
pub fn maybe() -> Option<Builder> { Some(Builder) }
impl Builder {
    pub fn new() -> Fallible<Self> { Ok(Self) }
    pub async fn connect(self) -> Fallible<Self> { Ok(self) }
    pub fn build(self) {}
}
"#,
        ),
    ]);
    let client = "src/client.rs";
    let helper = "src/helper.rs";
    assert_eq!(
        project.callees(client, "helper::check()?"),
        ["src/helper.rs:pub fn check() -> Fallible<()> (direct)"],
    );
    assert_eq!(
        project.callees(client, "b.connect().await?"),
        ["src/helper.rs:pub async fn connect(self) -> Fallible<Self> (method)"],
    );
    for call in [
        "Builder::new()?.build()",
        "(b.connect().await?).build()",
        "helper::maybe()?.build()",
    ] {
        assert_eq!(
            project.callees(client, call),
            ["src/helper.rs:pub fn build(self) (method)"],
            "{call}",
        );
    }
    assert_eq!(
        project.callers(helper, "build(self)"),
        [
            "src/client.rs:pub async fn chained(b: Builder) -> Result<(), ()> (method)",
            "src/client.rs:pub fn built() -> Result<(), ()> (method)",
            "src/client.rs:pub fn optional() -> Option<()> (method)",
        ],
    );
}

#[test]
fn conditional_call_candidates_include_inactive_modules_and_impls() {
    for prefix in ["", "cargo-features = [\"unknown-codemod-feature\"]\n"] {
        let manifest = format!(
            "{prefix}[package]\nname = \"cfg-test\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\
             [features]\nbackend = []\ncaller = []\n"
        );
        let project = Project::new(&[
            ("Cargo.toml", &manifest),
            (
                "src/lib.rs",
                r#"
pub trait Environment { type Key: Signer; }
pub trait Signer { fn sign(&self); }
pub trait Unrelated { type Key: Signer; }
type Projected<E> = <E as Environment>::Key;
#[cfg(feature = "backend")]
mod backend;
#[cfg(feature = "caller")]
mod caller;
pub struct Common;
impl Signer for Common { fn sign(&self) {} }
pub struct Unbound;
impl Signer for Unbound { fn sign(&self) {} }
#[cfg(feature = "backend")]
impl Unrelated for Common { type Key = Unbound; }
pub fn common<E: Environment>(key: &Projected<E>) { key.sign() }
"#,
            ),
            (
                "src/backend.rs",
                r#"
pub struct Backend;
impl crate::Signer for Backend { fn sign(&self) {} }
#[cfg(feature = "backend")]
impl crate::Environment for Backend { type Key = Backend; }
"#,
            ),
            (
                "src/caller.rs",
                r#"
use crate::{Environment, Projected, Signer};
pub fn gated<E: Environment>(key: &Projected<E>) { key.sign() }
"#,
            ),
        ]);
        let expected = ["src/backend.rs:fn sign(&self) (type)"];
        assert_eq!(project.callees("src/lib.rs", "key.sign()"), expected);
        assert_eq!(project.callees("src/caller.rs", "key.sign()"), expected);
        assert_eq!(
            project.callers("src/backend.rs", "sign"),
            [
                "src/caller.rs:pub fn gated<E: Environment>(key: &Projected<E>) (type)",
                "src/lib.rs:pub fn common<E: Environment>(key: &Projected<E>) (type)",
            ],
        );
    }
}

#[test]
fn conditional_aliases_keep_both_backends_at_shared_call_sites() {
    let project = Project::new(&[
        (
            "Cargo.toml",
            "[package]\nname = \"cfg-test\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\
             [features]\nbackend = []\n",
        ),
        (
            "src/lib.rs",
            r#"
mod a;
mod b;
#[cfg(feature = "backend")]
type Key = a::Key;
#[cfg(not(feature = "backend"))]
type Key = b::Key;
pub fn call() { Key::new().run(); }
"#,
        ),
        (
            "src/a.rs",
            "pub struct Key; impl Key { pub fn new() -> Self { Self } pub fn run(&self) {} }",
        ),
        (
            "src/b.rs",
            "pub struct Key; impl Key { pub fn new() -> Self { Self } pub fn run(&self) {} }",
        ),
    ]);
    assert_eq!(
        project.callees("src/lib.rs", "Key::new()"),
        [
            "src/a.rs:pub fn new() -> Self (direct)",
            "src/b.rs:pub fn new() -> Self (direct)",
        ],
    );
    assert_eq!(
        project.callees("src/lib.rs", "Key::new().run()"),
        [
            "src/a.rs:pub fn run(&self) (method)",
            "src/b.rs:pub fn run(&self) (method)",
        ],
    );
}

#[test]
fn projected_alias_dispatch_uses_only_associated_type_bindings() {
    let project = Project::new(&[
        (
            "src/lib.rs",
            r#"
mod api;
mod first;
mod second;
mod unrelated;
use api::{Environment, Family, Provider, Signer};

type Projected<E> = <<<E as Environment>::Provider as Provider>::Family as Family>::Key;
type Key<E> = Projected<E>;
type Spare<E> = <<<E as Environment>::Provider as Provider>::Family as Family>::Spare;
type Plain = unrelated::Plain;

pub fn make<E: Environment>() -> Key<E> { Key::<E>::new() }
pub fn typed<E: Environment>(key: &Key<E>) -> u32 { key.sign() }
pub fn inferred<E: Environment>() -> u32 {
    let key = Key::<E>::new();
    key.sign()
}
pub fn plain(key: &Plain) -> u32 { key.sign() }
pub fn spare<E: Environment>(other: &Spare<E>) -> u32 { other.sign() }
pub fn specific(key: &Key<first::Environment>) -> u32 { key.sign() }
pub fn inherent() -> Plain { Plain::new() }
"#,
        ),
        (
            "src/api.rs",
            r#"
pub trait Environment { type Provider: Provider; }
pub trait Provider { type Family: Family; }
pub trait Family { type Key: Signer; type Spare: Signer; }
pub trait Signer: Sized {
    fn new() -> Self;
    fn sign(&self) -> u32;
}
"#,
        ),
        (
            "src/first.rs",
            r#"
pub struct Key;
impl crate::api::Signer for Key {
    fn new() -> Self { Self }
    fn sign(&self) -> u32 { 1 }
}
pub struct Family;
impl crate::api::Family for Family {
    type Key = Key;
    type Spare = crate::unrelated::Unbound;
}
pub struct Provider;
impl crate::api::Provider for Provider { type Family = Family; }
pub struct Environment;
impl crate::api::Environment for Environment { type Provider = Provider; }
"#,
        ),
        (
            "src/second.rs",
            r#"
pub struct Key;
impl crate::api::Signer for Key {
    fn new() -> Self { Self }
    fn sign(&self) -> u32 { 2 }
}
pub struct Family;
type LocalAlias = Key;
impl crate::api::Family for Family {
    type Key = LocalAlias;
    type Spare = crate::unrelated::Unbound;
}
"#,
        ),
        (
            "src/unrelated.rs",
            r#"
pub struct Unbound;
impl crate::api::Signer for Unbound {
    fn new() -> Self { Self }
    fn sign(&self) -> u32 { 3 }
}
pub struct Plain;
impl Plain {
    pub fn new() -> Self { Self }
    pub fn sign(&self) -> u32 { 4 }
}
"#,
        ),
    ]);

    let file = "src/lib.rs";
    assert_eq!(
        project.callees(file, "Key::<E>::new()"),
        [
            "src/first.rs:fn new() -> Self (type)",
            "src/second.rs:fn new() -> Self (type)",
        ],
    );
    for call in ["key.sign()", "key.sign()#2"] {
        assert_eq!(
            project.callees(file, call),
            [
                "src/first.rs:fn sign(&self) -> u32 (type)",
                "src/second.rs:fn sign(&self) -> u32 (type)",
            ],
        );
        assert_eq!(
            project.definition(file, call).as_deref(),
            Some("src/api.rs:sign")
        );
    }
    assert_eq!(
        project.definition(file, "Key::<E>::new()").as_deref(),
        Some("src/api.rs:new"),
    );
    assert_eq!(
        project.callees(file, "key.sign()#3"),
        ["src/unrelated.rs:pub fn sign(&self) -> u32 (method)"],
    );
    assert_eq!(
        project.callees(file, "other.sign()"),
        ["src/unrelated.rs:fn sign(&self) -> u32 (type)"],
    );
    assert_eq!(
        project.callees(file, "key.sign()#4"),
        ["src/first.rs:fn sign(&self) -> u32 (method)"],
    );
    assert_eq!(
        project.callees(file, "Plain::new()"),
        ["src/unrelated.rs:pub fn new() -> Self (direct)"],
    );
    assert!(has(
        &project.references("src/api.rs", "sign"),
        "src/lib.rs:sign"
    ));
}

#[test]
fn a_checkout_under_node_modules_keeps_its_rust_callers() {
    let project = Project::with_root(
        "node_modules/checkout",
        &[
            (
                "node_modules/checkout/src/lib.rs",
                "mod client;\nmod helper;",
            ),
            (
                "node_modules/checkout/src/client.rs",
                "pub async fn connect() { crate::helper::configure().await; }",
            ),
            (
                "node_modules/checkout/src/helper.rs",
                "pub async fn configure() {}",
            ),
        ],
    );
    assert_eq!(
        project.callers("src/helper.rs", "configure"),
        ["src/client.rs:pub async fn connect() (direct)"]
    );
}

#[test]
fn local_crate_edges_survive_incomplete_cargo_metadata() {
    for cargo_features in ["", "cargo-features = [\"unknown-codemod-feature\"]\n"] {
        let manifest = format!(
            "{cargo_features}[workspace]\nmembers = [\"crates/*\"]\nresolver = \"2\"\n\
             [workspace.package]\nedition = \"2024\"\n\
             [workspace.dependencies]\nshared = {{ path = \"crates/helper\", package = \"local-helper\" }}\n"
        );
        let project = Project::new(&[
            ("Cargo.toml", &manifest),
            (
                "crates/client/Cargo.toml",
                "[package]\nname = \"client\"\nversion = \"0.1.0\"\nedition.workspace = true\n\
                 [dependencies]\nshared.workspace = true\n\
                 codemod-offline-fixture-unavailable = \"1\"\n",
            ),
            (
                "crates/client/src/lib.rs",
                "mod connection;\npub use connection::connect;",
            ),
            (
                "crates/client/src/connection.rs",
                "use shared::{Mode, configure};\n\
                 pub async fn connect() { let _ = Box::new(configure(Mode).await); }\n",
            ),
            (
                "crates/helper/Cargo.toml",
                "[package]\nname = \"local-helper\"\nversion = \"0.1.0\"\nedition.workspace = true\n\
                 [lib]\nname = \"direct_helper\"\n",
            ),
            (
                "crates/helper/src/lib.rs",
                "mod tls;\npub use crate::tls::{Mode, configure};",
            ),
            (
                "crates/helper/src/tls/mod.rs",
                "mod config;\npub use self::config::configure;\npub struct Mode;",
            ),
            (
                "crates/helper/src/tls/config.rs",
                "pub async fn configure(_: super::Mode) {}",
            ),
            (
                "crates/direct/Cargo.toml",
                "[package]\nname = \"direct\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\
                 [dependencies]\nlocal-helper = { path = \"../helper\" }\n",
            ),
            (
                "crates/direct/src/lib.rs",
                "pub async fn direct() { direct_helper::configure(direct_helper::Mode).await; }",
            ),
            (
                "crates/unrelated/Cargo.toml",
                "[package]\nname = \"unrelated\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\
                 [dependencies]\nshared = \"1\"\n",
            ),
            (
                "crates/unrelated/src/lib.rs",
                "pub async fn configure() {}\n\
                 pub async fn local() { configure().await; }\n\
                 pub async fn external() { shared::configure().await; }",
            ),
        ]);
        let helper = "crates/helper/src/tls/config.rs";
        let client = "crates/client/src/connection.rs";
        let unrelated = "crates/unrelated/src/lib.rs";
        assert_eq!(
            project.definition(client, "configure#2"),
            Some(format!("{helper}:configure"))
        );
        assert!(has(
            &project.references(helper, "configure"),
            &format!("{client}:configure")
        ));
        assert_eq!(
            project.callers(helper, "configure"),
            [
                format!("{client}:pub async fn connect() (direct)"),
                "crates/direct/src/lib.rs:pub async fn direct() (direct)".to_string(),
            ]
        );
        assert_eq!(
            project.callers(unrelated, "configure"),
            [format!("{unrelated}:pub async fn local() (direct)")]
        );
        assert_eq!(project.definition(unrelated, "configure#3"), None);
    }
}

#[test]
fn an_external_trait_call_keeps_its_declaration_without_a_callee_edge() {
    use language_core::SemanticProvider;
    let shop = Project::with_root(
        "app",
        &[
            (
                "app/Cargo.toml",
                "[package]\nname = \"shop\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\
             [dependencies]\nsignature = { path = \"../signature\" }\n",
            ),
            (
                "signature/Cargo.toml",
                "[package]\nname = \"signature\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
            ),
            (
                "signature/src/lib.rs",
                "pub trait Signer { fn sign(&self, msg: u32) -> u32; }\n\
             pub struct Key;\n\
             impl Signer for Key { fn sign(&self, msg: u32) -> u32 { msg } }\n",
            ),
            (
                "app/src/lib.rs",
                "use signature::{Key, Signer};\n\
             pub fn generic(key: &impl Signer) -> u32 { key.sign(42) }\n\
             pub fn concrete(key: &Key) -> u32 { key.sign(43) }\n",
            ),
        ],
    );
    for (name, expression, declaration_text) in [
        (
            "generic",
            "key.sign(42)",
            "fn sign(&self, msg: u32) -> u32;",
        ),
        (
            "concrete",
            "key.sign(43)",
            "fn sign(&self, msg: u32) -> u32 { msg }",
        ),
    ] {
        let graph = shop
            .provider
            .get_call_graph(
                &shop.path("src/lib.rs"),
                shop.range("src/lib.rs", name),
                Default::default(),
            )
            .unwrap();
        let entries = &graph.files[0].entries;
        assert_eq!(entries.len(), 1);
        assert!(!entries[0].resolved);
        let declaration = entries[0].declaration.as_ref().unwrap();
        let dependency = "../signature/src/lib.rs";
        assert_eq!(
            declaration.file_path,
            shop.path(dependency).canonicalize().unwrap()
        );
        assert_eq!(declaration.range, shop.range(dependency, declaration_text));
        assert_eq!(
            shop.definition("src/lib.rs", expression),
            Some(format!("{}:sign", declaration.file_path.display()))
        );
    }
}

#[test]
fn a_call_through_use_lands_in_the_other_file() {
    let shop = Project::new(&[
        (
            "src/lib.rs",
            "mod tax;\nuse tax::vat;\npub fn total(net: u32) -> u32 { net + vat(net) }\n",
        ),
        ("src/tax.rs", "pub fn vat(net: u32) -> u32 { net / 5 }\n"),
    ]);
    assert_eq!(
        shop.callees("src/lib.rs", "total"),
        ["src/tax.rs:pub fn vat(net: u32) -> u32 (direct)"]
    );
}

#[test]
fn calls_inside_macro_arguments_are_calls() {
    let shop = Project::new(&[(
        "src/lib.rs",
        r#"pub struct Cart;
impl Cart {
    pub fn sum(&self) -> u32 { 1 }
}
macro_rules! twice { ($e:expr) => { $e + $e }; }
pub fn foo() -> u32 { 1 }
pub fn bar() -> u32 { 2 }
pub fn baz() -> u32 { 3 }
pub fn qux() -> u32 { 4 }
pub fn report(cart: &Cart) {
    println!("{} {}", foo(), cart.sum());
    let v = vec![bar()];
    assert_eq!(crate::baz(), 3);
    let _ = (v, twice!(qux()));
}
"#,
    )]);
    assert_eq!(
        shop.callees("src/lib.rs", "report"),
        [
            "src/lib.rs:pub fn bar() -> u32 (direct)",
            "src/lib.rs:pub fn baz() -> u32 (direct)",
            "src/lib.rs:pub fn foo() -> u32 (direct)",
            "src/lib.rs:pub fn qux() -> u32 (direct)",
            "src/lib.rs:pub fn sum(&self) -> u32 (method)",
        ]
    );
    assert_eq!(
        shop.callers("src/lib.rs", "foo"),
        ["src/lib.rs:pub fn report(cart: &Cart) (direct)"]
    );
}

#[test]
fn calls_in_macro_bodies_are_attributed_to_the_invocation() {
    let source = "src/lib.rs";
    let shop = Project::new(&[(
        source,
        r#"fn helper() {}
struct Cart;
impl Cart { fn run(&self) {} }
macro_rules! inner { ($cart:expr) => {{ helper(); $cart.run(); }}; }
macro_rules! outer { ($cart:expr) => { inner!($cart) }; }
fn via_macro(cart: Cart) { outer!(cart); }
fn direct() { helper(); }
"#,
    )]);
    assert_eq!(
        shop.callers(source, "helper"),
        [
            "src/lib.rs:fn direct() (direct)",
            "src/lib.rs:fn via_macro(cart: Cart) (direct)",
        ]
    );
    assert_eq!(
        shop.callees(source, "via_macro"),
        [
            "src/lib.rs:fn helper() (direct)",
            "src/lib.rs:fn run(&self) (method)",
        ]
    );

    use language_core::{CallGraphDirection, CallGraphOptions, SemanticProvider};
    let compat =
        language_rust::RaSemanticProvider::workspace_scope(shop.path("")).with_2_1_resolution(true);
    let callers = compat
        .get_call_graph(
            &shop.path(source),
            shop.range(source, "helper"),
            CallGraphOptions {
                direction: CallGraphDirection::Callers,
                ..Default::default()
            },
        )
        .unwrap();
    assert_eq!(
        callers.files.iter().map(|f| f.entries.len()).sum::<usize>(),
        1
    );
}

#[test]
fn a_method_call_lands_on_the_impl_method() {
    let shop = Project::new(&[(
        "src/lib.rs",
        "pub struct Cart { items: Vec<u32> }\n\
         impl Cart {\n    pub fn sum(&self) -> u32 { self.items.iter().sum() }\n}\n\
         pub fn checkout(cart: &Cart) -> u32 { cart.sum() }\n",
    )]);
    assert_eq!(
        shop.callees("src/lib.rs", "checkout"),
        ["src/lib.rs:pub fn sum(&self) -> u32 (method)"]
    );
}

#[test]
fn a_trait_method_on_dyn_reaches_every_impl_in_the_workspace() {
    let shop = Project::new(&[
        (
            "src/lib.rs",
            "mod card;\nmod cash;\n\
             pub trait Pay { fn pay(&self) -> u32; }\n\
             pub fn settle(method: &dyn Pay) -> u32 { method.pay() }\n",
        ),
        (
            "src/card.rs",
            "pub struct Card;\nimpl crate::Pay for Card { fn pay(&self) -> u32 { 1 } }\n",
        ),
        (
            "src/cash.rs",
            "pub struct Cash;\nimpl crate::Pay for Cash { fn pay(&self) -> u32 { 2 } }\n",
        ),
    ]);
    assert_eq!(
        shop.callees("src/lib.rs", "settle"),
        [
            "src/card.rs:fn pay(&self) -> u32 (type)",
            "src/cash.rs:fn pay(&self) -> u32 (type)"
        ]
    );
}

#[test]
fn a_call_into_std_is_unresolved() {
    let shop = Project::new(&[(
        "src/lib.rs",
        "pub fn size(name: &str) -> usize { name.len() }\n",
    )]);
    assert_eq!(
        shop.callees("src/lib.rs", "size"),
        ["src/lib.rs:name.len() (unresolved)"]
    );
}

#[test]
fn callers_come_from_every_file_of_the_crate() {
    let shop = Project::new(&[
        ("src/lib.rs", "mod tax;\nmod order;\n"),
        ("src/tax.rs", "pub fn vat(net: u32) -> u32 { net / 5 }\n"),
        (
            "src/order.rs",
            "use crate::tax;\npub fn total(net: u32) -> u32 { net + tax::vat(net) }\n",
        ),
    ]);
    assert_eq!(
        shop.callers("src/tax.rs", "vat"),
        ["src/order.rs:pub fn total(net: u32) -> u32 (direct)"]
    );
}

#[test]
fn a_function_passed_as_a_value_is_called_through_it() {
    let shop = Project::new(&[(
        "src/lib.rs",
        "fn double(x: u32) -> u32 { x * 2 }\n\
         pub fn run() -> u32 { let f = double; f(21) }\n",
    )]);
    assert!(has(
        &shop.callees("src/lib.rs", "run"),
        "fn double(x: u32) -> u32"
    ));
}

#[test]
fn a_constructor_is_not_a_call() {
    let shop = Project::new(&[(
        "src/lib.rs",
        "pub struct Id(u32);\npub fn make() -> Option<Id> { Some(Id(1)) }\n",
    )]);
    assert!(shop.callees("src/lib.rs", "make").is_empty());
}

#[test]
fn a_generic_trait_call_reaches_the_impl_and_the_impl_lists_the_call() {
    let shop = Project::new(&[
        (
            "src/lib.rs",
            "mod soft;\n\
             pub trait Signer { fn sign(&self, msg: &[u8]) -> u32; }\n\
             pub fn seal<T: Signer>(k: &T, msg: &[u8]) -> u32 { k.sign(msg) }\n",
        ),
        (
            "src/soft.rs",
            "pub struct Soft;\nimpl crate::Signer for Soft { fn sign(&self, msg: &[u8]) -> u32 { msg.len() as u32 } }\n",
        ),
    ]);
    assert_eq!(
        shop.callees("src/lib.rs", "seal"),
        ["src/soft.rs:fn sign(&self, msg: &[u8]) -> u32 (type)"]
    );
    assert_eq!(
        shop.callers("src/soft.rs", "fn sign"),
        ["src/lib.rs:pub fn seal<T: Signer>(k: &T, msg: &[u8]) -> u32 (type)"]
    );
    // The method name is the trait item, not the impl.
    assert_eq!(
        shop.definition("src/lib.rs", "sign(msg)").as_deref(),
        Some("src/lib.rs:sign")
    );
}

#[test]
fn a_required_trait_method_lists_callers_of_its_implementations() {
    let shop = Project::new(&[
        (
            "src/lib.rs",
            "pub trait Signer { fn sign(&self); }\nmod callers;",
        ),
        (
            "src/callers.rs",
            r#"
use crate::Signer;
struct First;
struct Second;
struct Decoy;
impl Signer for First { fn sign(&self) {} }
impl Signer for Second { fn sign(&self) {} }
impl Decoy { fn sign(&self) {} }
fn first(key: &First) { key.sign(); }
fn second(key: &Second) { <Second as Signer>::sign(key); }
fn generic<T: Signer>(key: &T) { key.sign(); }
fn unrelated(key: &Decoy) { key.sign(); }
"#,
        ),
    ]);
    assert_eq!(
        shop.callers("src/lib.rs", "fn sign(&self);"),
        [
            "src/callers.rs:fn first(key: &First) (type)",
            "src/callers.rs:fn generic<T: Signer>(key: &T) (type)",
            "src/callers.rs:fn second(key: &Second) (type)",
        ],
    );
    assert_eq!(
        shop.callees("src/callers.rs", "second"),
        ["src/callers.rs:fn sign(&self) (method)"],
    );
    assert_eq!(
        shop.callers("src/callers.rs", "fn sign(&self)#2"),
        [
            "src/callers.rs:fn generic<T: Signer>(key: &T) (type)",
            "src/callers.rs:fn second(key: &Second) (method)",
        ],
    );
}

#[test]
fn a_generic_trait_function_call_reaches_the_impl() {
    let shop = Project::new(&[
        (
            "src/lib.rs",
            "mod soft;\n\
             pub trait Signer { fn random(rng: &mut u8) -> Self; }\n\
             pub fn make<T: Signer>(rng: &mut u8) -> T { T::random(rng) }\n",
        ),
        (
            "src/soft.rs",
            "pub struct Soft;\nimpl crate::Signer for Soft { fn random(_rng: &mut u8) -> Self { Soft } }\n",
        ),
    ]);
    assert_eq!(
        shop.callees("src/lib.rs", "make"),
        ["src/soft.rs:fn random(_rng: &mut u8) -> Self (type)"]
    );
    assert_eq!(
        shop.callers("src/soft.rs", "fn random"),
        ["src/lib.rs:pub fn make<T: Signer>(rng: &mut u8) -> T (type)"]
    );
    assert_eq!(
        shop.definition("src/lib.rs", "T::random(rng)").as_deref(),
        Some("src/lib.rs:random")
    );
}

#[test]
fn a_concrete_qualified_trait_call_does_not_reach_other_impls() {
    let shop = Project::new(&[
        (
            "src/lib.rs",
            "mod one; mod two;\n\
             pub trait Signer { fn sign(&self, msg: u32) -> u32; }\n\
             pub fn seal(key: &one::Key) -> u32 { <one::Key as Signer>::sign(key, 0) }\n",
        ),
        (
            "src/one.rs",
            "pub struct Key; impl crate::Signer for Key { fn sign(&self, msg: u32) -> u32 { msg } }",
        ),
        (
            "src/two.rs",
            "pub struct Key; impl crate::Signer for Key { fn sign(&self, msg: u32) -> u32 { msg } }",
        ),
    ]);
    assert_eq!(
        shop.callees("src/lib.rs", "seal"),
        ["src/one.rs:fn sign(&self, msg: u32) -> u32 (method)"]
    );
    assert_eq!(
        shop.definition("src/lib.rs", "<one::Key as Signer>::sign(key, 0)")
            .as_deref(),
        Some("src/one.rs:sign")
    );
}

#[test]
fn a_call_on_an_associated_type_reaches_the_impl_named_by_that_alias() {
    let shop = Project::new(&[
        (
            "src/lib.rs",
            "mod soft;\n\
             pub trait Signer { fn sign(&self, msg: &[u8]) -> u32; fn random(rng: &mut u8) -> Self; }\n\
             pub trait Env { type Sk: Signer; }\n\
             pub type Sk<E> = <E as Env>::Sk;\n\
             pub fn seal<E: Env>(k: &Sk<E>, msg: &[u8]) -> u32 { k.sign(msg) }\n\
             pub fn make<E: Env>(rng: &mut u8) -> Sk<E> { Sk::<E>::random(rng) }\n",
        ),
        (
            "src/soft.rs",
            "pub struct Soft;\n\
             impl crate::Signer for Soft {\n\
                 fn sign(&self, msg: &[u8]) -> u32 { msg.len() as u32 }\n\
                 fn random(_rng: &mut u8) -> Self { Soft }\n\
             }\n\
             pub struct Hw;\n\
             impl crate::Env for Hw { type Sk = Soft; }\n",
        ),
    ]);
    assert_eq!(
        shop.callees("src/lib.rs", "seal"),
        ["src/soft.rs:fn sign(&self, msg: &[u8]) -> u32 (type)"]
    );
    assert_eq!(
        shop.callees("src/lib.rs", "make"),
        ["src/soft.rs:fn random(_rng: &mut u8) -> Self (type)"]
    );
}

#[test]
fn a_trait_impl_in_another_crate_of_the_workspace_is_a_callee() {
    let shop = Project::new(&[
        (
            "Cargo.toml",
            "[workspace]\nmembers = [\"caller\", \"impls\"]\nresolver = \"2\"\n",
        ),
        (
            "caller/Cargo.toml",
            "[package]\nname = \"caller\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
        ),
        (
            "caller/src/lib.rs",
            "pub trait Signer { fn sign(&self, msg: &[u8]) -> u32; }\n\
             pub fn seal<T: Signer>(k: &T, msg: &[u8]) -> u32 { k.sign(msg) }\n",
        ),
        (
            "impls/Cargo.toml",
            "[package]\nname = \"impls\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\ncaller = { path = \"../caller\" }\n",
        ),
        (
            "impls/src/lib.rs",
            "pub struct Hw;\nimpl caller::Signer for Hw { fn sign(&self, msg: &[u8]) -> u32 { msg.len() as u32 } }\n",
        ),
    ]);
    assert_eq!(
        shop.callees("caller/src/lib.rs", "seal"),
        ["impls/src/lib.rs:fn sign(&self, msg: &[u8]) -> u32 (type)"]
    );
}
