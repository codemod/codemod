//! dataflow(rust): where a value comes from (sources) and where it goes
//! (uses), through `let`s, patterns, fields, calls and macros.

mod support;
use language_core::FlowDirection;
use support::{has, Project};

#[test]
fn a_let_comes_from_its_initializer() {
    let shop = Project::new(&[(
        "src/lib.rs",
        "pub fn f(price: u32) -> u32 { let net = price * 2; net }\n",
    )]);
    assert!(has(
        &shop.sources("src/lib.rs", "net#2"),
        "src/lib.rs:price"
    ));
}

#[test]
fn a_parameter_comes_from_the_argument_in_another_file() {
    let shop = Project::new(&[
        (
            "src/lib.rs",
            "mod tax;\npub fn total() -> u32 { let base = 100; tax::vat(base) }\n",
        ),
        ("src/tax.rs", "pub fn vat(net: u32) -> u32 { net / 5 }\n"),
    ]);
    assert!(has(&shop.sources("src/tax.rs", "net /"), "src/lib.rs:100"));
}

#[test]
fn a_returned_value_flows_to_the_caller() {
    let shop = Project::new(&[(
        "src/lib.rs",
        "fn secret() -> String { String::from(\"pw\") }\npub fn f() -> usize { let s = secret(); s.len() }\n",
    )]);
    assert!(has(
        &shop.uses("src/lib.rs", "String::from(\"pw\")"),
        "src/lib.rs:s.len"
    ));
}

#[test]
fn a_struct_field_comes_from_the_struct_literal() {
    let shop = Project::new(&[(
        "src/lib.rs",
        "pub struct User { pub email: String }\n\
         pub fn f(input: String) -> String { let u = User { email: input }; u.email }\n",
    )]);
    assert!(has(
        &shop.sources("src/lib.rs", "u.email"),
        "src/lib.rs:input"
    ));
}

#[test]
fn a_destructured_tuple_part_comes_from_the_tuple() {
    // The shared walk does not track positions: y's sources include a as
    // well as b.
    let shop = Project::new(&[(
        "src/lib.rs",
        "pub fn f(a: u32, b: u32) -> u32 { let (x, y) = (a, b); y }\n",
    )]);
    assert!(has(&shop.sources("src/lib.rs", "y#2"), "src/lib.rs:b"));
}

#[test]
fn an_if_let_binding_comes_from_the_matched_value() {
    let shop = Project::new(&[(
        "src/lib.rs",
        "pub fn f(found: Option<u32>) -> u32 { if let Some(v) = found { v } else { 0 } }\n",
    )]);
    assert!(has(&shop.sources("src/lib.rs", "v }"), "src/lib.rs:found"));
}

#[test]
fn a_local_named_in_format_flows_into_it() {
    let shop = Project::new(&[(
        "src/lib.rs",
        "pub fn f(token: String) -> String { let line = format!(\"t={}\", token); line }\n",
    )]);
    let uses = shop.uses("src/lib.rs", "token");
    assert!(has(&uses, "src/lib.rs:line"), "{uses:?}");
}

#[test]
fn a_closure_parameter_comes_from_what_the_closure_is_called_with() {
    let shop = Project::new(&[(
        "src/lib.rs",
        "pub fn f(seed: u32) -> u32 { let add = |n: u32| n + 1; add(seed) }\n",
    )]);
    assert!(has(&shop.sources("src/lib.rs", "n + 1"), "src/lib.rs:seed"));
}

#[test]
fn a_field_stored_in_one_function_is_read_in_another() {
    let shop = Project::new(&[(
        "src/lib.rs",
        "pub struct Vault { pub secret: String }\n\
         pub fn put(slot: &mut Vault, incoming: String) { slot.secret = incoming; }\n\
         pub fn get(held: &Vault) -> &str { &held.secret }\n\
         impl Vault {\n\
             pub fn stash(&mut self, secret: String) { self.secret = secret; }\n\
         }\n",
    )]);
    // The value written (`incoming` on the right), and the member it is
    // written to, both reach the read.
    let from_value = shop.hops("src/lib.rs", "incoming#2", FlowDirection::Forward);
    assert!(
        has(&from_value, "src/lib.rs:held.secret via property"),
        "{from_value:?}"
    );
    let from_slot = shop.hops("src/lib.rs", "slot.secret", FlowDirection::Forward);
    assert!(
        has(&from_slot, "src/lib.rs:held.secret via property"),
        "{from_slot:?}"
    );
    let from_self = shop.hops("src/lib.rs", "self.secret", FlowDirection::Forward);
    assert!(
        has(&from_self, "src/lib.rs:held.secret via property"),
        "{from_self:?}"
    );
    let back = shop.hops("src/lib.rs", "held.secret", FlowDirection::Backward);
    assert!(has(&back, "src/lib.rs:slot.secret via store"), "{back:?}");
    assert!(has(&back, "src/lib.rs:self.secret via store"), "{back:?}");
}

#[test]
fn a_struct_literal_field_is_read_in_another_file() {
    let shop = Project::new(&[
        (
            "src/lib.rs",
            "mod vault;\npub fn show(v: &vault::Vault) -> &str { &v.secret }\n",
        ),
        (
            "src/vault.rs",
            "pub struct Vault { pub secret: String }\n\
             pub fn load(secret: String) -> Vault { Vault { secret } }\n\
             pub fn make(input: String) -> Vault { Vault { secret: input } }\n",
        ),
    ]);
    for value in ["secret#3", "input#2"] {
        let forward = shop.hops("src/vault.rs", value, FlowDirection::Forward);
        assert!(
            has(&forward, "src/lib.rs:v.secret via property"),
            "{forward:?}"
        );
    }
    let sources = shop.sources("src/vault.rs", "secret#3");
    assert!(has(&sources, "src/vault.rs:secret"), "{sources:?}");
    let back = shop.hops("src/lib.rs", "v.secret", FlowDirection::Backward);
    assert!(has(&back, "src/vault.rs:secret via store"), "{back:?}");
    assert!(has(&back, "src/vault.rs:input via store"), "{back:?}");
}

#[test]
fn a_field_read_inside_a_closure_comes_from_the_store() {
    let shop = Project::new(&[(
        "src/lib.rs",
        "pub struct Vault { pub secret: String }\n\
         pub fn put(slot: &mut Vault, secret: String) { slot.secret = secret; }\n\
         pub fn later(held: &Vault) -> String {\n\
             let read = || held.secret.clone();\n\
             read()\n\
         }\n",
    )]);
    let back = shop.hops("src/lib.rs", "held.secret", FlowDirection::Backward);
    assert!(has(&back, "src/lib.rs:slot.secret via store"), "{back:?}");
    let uses = shop.uses("src/lib.rs", "held.secret");
    assert!(has(&uses, "src/lib.rs:held.secret.clone"), "{uses:?}");
    let sources = shop.sources("src/lib.rs", "held.secret.clone()");
    assert!(has(&sources, "src/lib.rs:held.secret"), "{sources:?}");
}

#[test]
fn the_same_field_name_on_another_struct_is_not_linked() {
    let shop = Project::new(&[
        (
            "src/lib.rs",
            "mod other;\npub struct Vault { pub secret: String }\n\
             pub fn put(slot: &mut Vault, secret: String) { slot.secret = secret; }\n\
             pub fn typo(slot: &Vault) -> i32 { slot.missing }\n",
        ),
        (
            "src/other.rs",
            "pub struct Drawer { pub secret: String }\n\
             pub fn get(held: &Drawer) -> &str { &held.secret }\n",
        ),
    ]);
    let back = shop.hops("src/other.rs", "held.secret", FlowDirection::Backward);
    assert!(!has(&back, "slot.secret"), "{back:?}");
    let missing = shop.hops("src/lib.rs", "slot.missing", FlowDirection::Backward);
    assert!(missing.is_empty(), "{missing:?}");
}

#[test]
fn trait_dispatch_carries_the_receiver_and_explicit_argument_into_the_impl() {
    use language_core::{Crossing, FlowOptions, SemanticProvider};
    let shop = Project::new(&[
        (
            "src/lib.rs",
            "mod key;\n\
             pub trait Signer { fn sign(&self, msg: u32) -> u32; }\n\
             pub fn seal(key: &dyn Signer) -> u32 { key.sign(42) }\n",
        ),
        (
            "src/key.rs",
            "pub struct Key(u32);\n\
             impl crate::Signer for Key { fn sign(&self, msg: u32) -> u32 { self.0 + msg } }\n",
        ),
    ]);
    let inputs = shop.sources("src/key.rs", "self.0 + msg");
    assert!(has(&inputs, "src/lib.rs:key"), "{inputs:?}");
    assert!(has(&inputs, "src/lib.rs:42"), "{inputs:?}");
    let uses = shop.uses("src/lib.rs", "42");
    assert!(has(&uses, "src/key.rs:msg"), "{uses:?}");
    let result = shop.sources("src/lib.rs", "key.sign(42)");
    assert!(has(&result, "src/key.rs:self.0 + msg"), "{result:?}");

    // The one-hop lookup used by dataflow("rust").calls maps both positions.
    for (value, parameter, index) in [("key#3", "&self", 0), ("42", "msg", 1)] {
        let flow = shop
            .provider
            .get_data_flow(
                &shop.path("src/lib.rs"),
                shop.range("src/lib.rs", value),
                FlowOptions {
                    direction: FlowDirection::Forward,
                    one_hop: true,
                    call_steps: true,
                    ..Default::default()
                },
            )
            .unwrap();
        assert!(
            flow.files.iter().any(|file| {
                file.file_path == shop.path("src/key.rs")
                    && file.steps.iter().any(|step| {
                        step.range == shop.range("src/key.rs", parameter)
                            && step.index == Some(index)
                            && step.crossing == Some(Crossing::Into)
                    })
            }),
            "{value}: {flow:?}"
        );
    }
}

#[test]
fn a_call_to_a_mut_self_method_mutates_the_receiver() {
    use language_core::SemanticProvider;
    let shop = Project::new(&[(
        "src/lib.rs",
        "pub fn f() -> Vec<u32> { let mut seen = Vec::new(); seen.push(1); seen }\n",
    )]);
    let found = shop
        .provider
        .get_mutations(
            &shop.path("src/lib.rs"),
            shop.range("src/lib.rs", "seen"),
            Default::default(),
        )
        .unwrap();
    let kinds: Vec<String> = found
        .mutations
        .iter()
        .map(|m| format!("{} {}", m.kind.as_str(), m.confidence.as_str()))
        .collect();
    assert_eq!(kinds, ["method-call likely"]);
}
