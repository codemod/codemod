//! `throughCalls: "values"`: a value goes through calls that pass it on
//! (string methods, `String()`, `Array.from`, local wrappers) and into the
//! array a method adds it to, but not through `new` or an unknown call.

use crate::accurate::AccurateAnalyzer;
use language_core::{
    ByteRange, FlowDirection, FlowEdgeKind, FlowOptions, FlowResult, ThroughCalls,
};
use std::collections::{HashSet, VecDeque};
use std::fs;
use std::path::PathBuf;
use tempfile::TempDir;

const APP: &str = r#"import { Order } from "orm";

function clean(x: string) {
  return x.trim();
}

class CustomerProfile {
  constructor(public address: string) {}
}

export function checkout(profile, user, first, raw, dirty, addr, payload, client, query, num, items) {
  const order = Order.create({ shippingAddress: profile.shippingAddress });
  const total = order.total;
  const email = user.email.toLowerCase();
  const joined = [first, "x"].join(", ");
  const text = `${raw}!`;
  const cleaned = clean(dirty);
  const built = new CustomerProfile(addr);
  const q = (payload.get("query") ?? "").trim();
  const promptMessages = [];
  promptMessages.push({ role: "user", content: query });
  const answer = client.chat(promptMessages);
  const label = String(num);
  const copied = Array.from(items);
  return [total, email, joined, text, cleaned, built, q, answer, label, copied];
}
"#;

struct Fixture {
    _dir: TempDir,
    path: PathBuf,
    analyzer: AccurateAnalyzer,
}

fn fixture() -> Fixture {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("app.ts");
    fs::write(&path, APP).unwrap();
    let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
    Fixture {
        _dir: dir,
        path,
        analyzer,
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

fn query(f: &Fixture, range: ByteRange, options: FlowOptions) -> FlowResult {
    f.analyzer.data_flow(&f.path, APP, range, options).unwrap()
}

/// Every node reached from `range` by the whole walk (and the
/// interprocedural one, which must agree).
fn walk(
    f: &Fixture,
    range: ByteRange,
    mode: ThroughCalls,
    direction: FlowDirection,
) -> Vec<String> {
    let mut found = Vec::new();
    for interprocedural in [false, true] {
        let options = FlowOptions {
            direction,
            through_calls: mode,
            interprocedural,
            ..Default::default()
        };
        found.push(
            steps(&query(f, range, options))
                .into_iter()
                .map(|(r, _, _)| text(r))
                .collect::<Vec<_>>(),
        );
    }
    found.concat()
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
        let options = FlowOptions {
            direction,
            through_calls: mode,
            one_hop: true,
            across_calls: true,
            ..Default::default()
        };
        for (r, _, stop) in steps(&query(f, current, options)) {
            found.push(text(r));
            if !stop && seen.insert(r) {
                queue.push_back(r);
            }
        }
    }
    found
}

/// Whether `target` is reached; the walk and the crawl must agree (and in
/// values mode the interprocedural walk too: by default it carries a `new`
/// argument into the constructor, not on to the instance).
fn reaches(
    f: &Fixture,
    from: ByteRange,
    target: &str,
    mode: ThroughCalls,
    direction: FlowDirection,
) -> bool {
    let crawled = crawl(f, from, mode, direction).iter().any(|t| t == target);
    let walks: &[bool] = if mode == Values {
        &[false, true]
    } else {
        &[false]
    };
    for &interprocedural in walks {
        let options = FlowOptions {
            direction,
            through_calls: mode,
            interprocedural,
            ..Default::default()
        };
        let walked = steps(&query(f, from, options))
            .into_iter()
            .any(|(r, _, _)| text(r) == target);
        assert_eq!(
            walked,
            crawled,
            "interprocedural: {interprocedural}: walk {:?} and crawl disagree on `{target}`",
            walk(f, from, mode, direction)
        );
    }
    crawled
}

use FlowDirection::{Backward, Forward};
use ThroughCalls::{All, None as NoCalls, Values};

#[test]
fn new_or_an_unknown_call_does_not_pass_the_value_on() {
    let f = fixture();
    let from = at(
        "shippingAddress: profile.shippingAddress",
        "profile.shippingAddress",
    );
    assert!(reaches(&f, from, "order.total", All, Forward));
    assert!(!reaches(&f, from, "order.total", Values, Forward));
    let addr = at("CustomerProfile(addr)", "addr");
    assert!(reaches(&f, addr, "built", All, Forward));
    assert!(!reaches(&f, addr, "built", Values, Forward));
}

#[test]
fn string_methods_and_builtins_pass_the_value_on() {
    let f = fixture();
    let email = at("user.email.toLowerCase()", "user.email");
    assert!(reaches(&f, email, "email", Values, Forward));
    assert!(!reaches(&f, email, "email", NoCalls, Forward));
    assert!(reaches(
        &f,
        at("[first, ", "first"),
        "joined",
        Values,
        Forward
    ));
    assert!(reaches(&f, at("${raw}", "raw"), "text", Values, Forward));
    assert!(reaches(
        &f,
        at("String(num)", "num"),
        "label",
        Values,
        Forward
    ));
    assert!(reaches(
        &f,
        at("Array.from(items)", "items"),
        "copied",
        Values,
        Forward
    ));
    assert!(reaches(
        &f,
        at("const joined", "joined"),
        "first",
        Values,
        Backward
    ));
}

#[test]
fn a_local_wrapper_passes_the_value_on() {
    let f = fixture();
    assert!(reaches(
        &f,
        at("clean(dirty)", "dirty"),
        "cleaned",
        Values,
        Forward
    ));
    assert!(reaches(
        &f,
        at("const cleaned", "cleaned"),
        "dirty",
        Values,
        Backward
    ));
}

#[test]
fn a_map_get_then_trim_continues_from_the_call() {
    let f = fixture();
    let payload = at("payload.get(", "payload");
    assert!(reaches(&f, payload, "q", Values, Forward));
    assert!(!reaches(&f, payload, "q", NoCalls, Forward));
}

#[test]
fn a_value_pushed_to_an_array_reaches_where_the_array_goes() {
    let f = fixture();
    let value = at("content: query", "query");
    let chat = "client.chat(promptMessages)";
    assert!(reaches(&f, value, chat, Values, Forward));
    assert!(!reaches(&f, value, chat, All, Forward));
    assert!(!reaches(&f, value, chat, NoCalls, Forward));
    let options = FlowOptions {
        direction: Forward,
        through_calls: Values,
        ..Default::default()
    };
    assert!(steps(&query(&f, value, options))
        .iter()
        .any(|(r, via, _)| *via == FlowEdgeKind::Mutate && text(*r) == "promptMessages"));
    let argument = at("chat(promptMessages)", "promptMessages");
    assert!(reaches(&f, argument, "query", Values, Backward));
    assert!(!reaches(&f, argument, "query", All, Backward));
}
