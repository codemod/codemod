//! `throughCalls: "values"`: a value goes through calls that pass it on
//! (string methods, formatting, `str()`, local wrappers) and into the list
//! a method adds it to, but not through a constructor or an unknown call.

use language_core::{
    ByteRange, FlowDirection, FlowEdgeKind, FlowOptions, FlowResult, ThroughCalls,
};
use language_python::PyFlow;
use std::collections::{HashSet, VecDeque};
use std::path::PathBuf;
use tempfile::TempDir;

const APP: &str = r#"from orders.models import Order


def clean(x):
    return x.strip()


class CustomerProfile:
    def __init__(self, address):
        self.address = address


def checkout(profile, user, names, raw, dirty, addr, payload, client, query, num):
    order = Order.objects.create(shipping_address=profile.shipping_address)
    total = order.total
    email = user.email.lower()
    joined = ", ".join(names)
    text = "{}".format(raw)
    cleaned = clean(dirty)
    built = CustomerProfile(addr)
    q = payload.get("query", "").strip()
    prompt_messages = []
    prompt_messages.append({"role": "user", "content": query})
    answer = client.chat(prompt_messages)
    label = str(num)
    return total, email, joined, text, cleaned, built, q, answer, label
"#;

struct Fixture {
    _dir: TempDir,
    path: PathBuf,
    flow: PyFlow,
}

fn fixture() -> Fixture {
    let dir = TempDir::new().unwrap();
    let root = dir.path().canonicalize().unwrap();
    let path = root.join("app.py");
    std::fs::write(&path, APP).unwrap();
    Fixture {
        _dir: dir,
        path,
        flow: PyFlow::new(Some(root)),
    }
}

/// The range of `name` inside the one occurrence of `needle`.
fn at(needle: &str, name: &str) -> ByteRange {
    assert_eq!(
        APP.matches(needle).count(),
        1,
        "`{needle}` should occur once"
    );
    let start = APP.find(needle).unwrap() + needle.find(name).unwrap();
    ByteRange::new(start as u32, (start + name.len()) as u32)
}

fn text(range: ByteRange) -> String {
    APP[range.start as usize..range.end as usize].to_string()
}

fn steps(result: &FlowResult) -> Vec<(ByteRange, FlowEdgeKind, bool)> {
    result
        .files
        .iter()
        .flat_map(|f| f.steps.iter().map(|s| (s.range, s.via, s.stop)))
        .collect()
}

/// Every node reached from `range`: the whole walk.
fn walk(
    f: &Fixture,
    range: ByteRange,
    mode: ThroughCalls,
    direction: FlowDirection,
) -> Vec<String> {
    let result = f
        .flow
        .data_flow(
            &f.path,
            APP,
            range,
            FlowOptions {
                direction,
                through_calls: mode,
                ..Default::default()
            },
        )
        .unwrap();
    steps(&result)
        .into_iter()
        .map(|(r, _, _)| text(r))
        .collect()
}

/// Every node reached from `range` one hop at a time, as
/// `crawl(dataflow(lang, { throughCalls }).uses, node)` does.
fn crawl(
    f: &Fixture,
    range: ByteRange,
    mode: ThroughCalls,
    direction: FlowDirection,
) -> Vec<String> {
    let mut seen = HashSet::from([range]);
    let mut queue = VecDeque::from([range]);
    let mut found = Vec::new();
    while let Some(current) = queue.pop_front() {
        let result = f
            .flow
            .data_flow(
                &f.path,
                APP,
                current,
                FlowOptions {
                    direction,
                    through_calls: mode,
                    one_hop: true,
                    across_calls: true,
                    ..Default::default()
                },
            )
            .unwrap();
        for (r, _, stop) in steps(&result) {
            found.push(text(r));
            if !stop && seen.insert(r) {
                queue.push_back(r);
            }
        }
    }
    found
}

/// Both ways of following the value agree on whether `target` is reached.
fn reaches(
    f: &Fixture,
    from: ByteRange,
    target: &str,
    mode: ThroughCalls,
    direction: FlowDirection,
) -> bool {
    let walked = walk(f, from, mode, direction);
    let crawled = crawl(f, from, mode, direction);
    let (a, b) = (
        walked.iter().any(|t| t == target),
        crawled.iter().any(|t| t == target),
    );
    assert_eq!(
        a, b,
        "walk {walked:?} and crawl {crawled:?} disagree on `{target}`"
    );
    a
}

use FlowDirection::{Backward, Forward};
use ThroughCalls::{All, None as NoCalls, Values};

#[test]
fn a_constructor_or_unknown_call_does_not_pass_the_value_on() {
    let f = fixture();
    let from = at(
        "shipping_address=profile.shipping_address",
        "profile.shipping_address",
    );
    assert!(reaches(&f, from, "order.total", All, Forward));
    assert!(!reaches(&f, from, "order.total", Values, Forward));
    // The call is still reported: the value reaches it as an argument.
    assert!(walk(&f, from, Values, Forward)
        .iter()
        .any(|t| t.starts_with("Order.objects.create(")));

    let addr = at("CustomerProfile(addr)", "addr");
    assert!(reaches(&f, addr, "built", All, Forward));
    assert!(!reaches(&f, addr, "built", Values, Forward));
}

#[test]
fn string_methods_and_formatting_pass_the_value_on() {
    let f = fixture();
    let email = at("user.email.lower()", "user.email");
    assert!(reaches(&f, email, "email", Values, Forward));
    assert!(!reaches(&f, email, "email", NoCalls, Forward));
    assert!(reaches(
        &f,
        at(".join(names)", "names"),
        "joined",
        Values,
        Forward
    ));
    assert!(reaches(
        &f,
        at(".format(raw)", "raw"),
        "text",
        Values,
        Forward
    ));
    assert!(reaches(&f, at("str(num)", "num"), "label", Values, Forward));
    // Backward too: the joined string comes from `names`.
    assert!(reaches(
        &f,
        at("joined = ", "joined"),
        "names",
        Values,
        Backward
    ));
}

#[test]
fn a_local_wrapper_passes_the_value_on() {
    let f = fixture();
    let dirty = at("clean(dirty)", "dirty");
    assert!(reaches(&f, dirty, "cleaned", Values, Forward));
    assert!(reaches(
        &f,
        at("cleaned = ", "cleaned"),
        "dirty",
        Values,
        Backward
    ));
}

#[test]
fn a_dict_get_then_strip_continues_from_the_call() {
    let f = fixture();
    let payload = at("payload.get(", "payload");
    assert!(reaches(&f, payload, "q", Values, Forward));
    assert!(!reaches(&f, payload, "q", NoCalls, Forward));
    assert!(reaches(&f, at("q = ", "q"), "payload", Values, Backward));
}

#[test]
fn a_value_appended_to_a_list_reaches_where_the_list_goes() {
    let f = fixture();
    let query = at("\"content\": query", "query");
    let chat = "client.chat(prompt_messages)";
    assert!(reaches(&f, query, chat, Values, Forward));
    assert!(reaches(&f, query, "prompt_messages", Values, Forward));
    // Neither `true` nor `false` follows a value into the list it is added to.
    assert!(!reaches(&f, query, chat, All, Forward));
    assert!(!reaches(&f, query, chat, NoCalls, Forward));
    // The step into the list is `mutate`.
    let result = f
        .flow
        .data_flow(
            &f.path,
            APP,
            query,
            FlowOptions {
                direction: Forward,
                through_calls: Values,
                ..Default::default()
            },
        )
        .unwrap();
    assert!(steps(&result)
        .iter()
        .any(|(r, via, _)| *via == FlowEdgeKind::Mutate && text(*r) == "prompt_messages"));
    // Backward from the argument of `chat`: the appended value.
    let argument = at("chat(prompt_messages)", "prompt_messages");
    assert!(reaches(&f, argument, "query", Values, Backward));
    assert!(!reaches(&f, argument, "query", All, Backward));
}
