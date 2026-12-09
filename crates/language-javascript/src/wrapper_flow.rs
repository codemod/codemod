//! Local wrappers over a library call: a parameter that reaches the call
//! inside the wrapper, and the argument at each call site of the wrapper.
//!
//! The shapes a repo's own crypto helper takes: a plain function, an arrow,
//! an export used from another file, an object method (`{ sign() {} }`,
//! `JWT.sign = function`), and a class static method.

use crate::accurate::AccurateAnalyzer;
use language_core::{
    ByteRange, CallEdgeKind, CallGraphDirection, CallGraphOptions, CallGraphResult, FlowDirection,
    FlowEdgeKind, FlowNodeKind, FlowOptions, FlowResult,
};
use std::fs;
use std::path::{Path, PathBuf};

struct Hop {
    file: String,
    text: String,
    kind: String,
    via: String,
    index: Option<u32>,
    crossing: Option<String>,
}

fn ident_ranges(source: &str, needle: &str) -> Vec<ByteRange> {
    let bytes = source.as_bytes();
    let mut out = Vec::new();
    let mut start = 0;
    while let Some(found) = source[start..].find(needle) {
        let at = start + found;
        let ident = |b: u8| b.is_ascii_alphanumeric() || b == b'_' || b == b'$';
        let before_ok = at == 0 || !ident(bytes[at - 1]);
        let after = at + needle.len();
        let after_ok = after >= source.len() || !ident(bytes[after]);
        if before_ok && after_ok {
            out.push(ByteRange::new(at as u32, after as u32));
        }
        start = after;
    }
    out
}

fn text_range(source: &str, needle: &str) -> ByteRange {
    let start = source
        .find(needle)
        .unwrap_or_else(|| panic!("{needle} not in source")) as u32;
    ByteRange::new(start, start + needle.len() as u32)
}

fn hops(result: &FlowResult) -> Vec<Hop> {
    let mut out = Vec::new();
    for file in &result.files {
        let name = file
            .file_path
            .file_name()
            .unwrap()
            .to_string_lossy()
            .to_string();
        for step in &file.steps {
            let text = file
                .content
                .get(step.range.start as usize..step.range.end as usize)
                .unwrap_or("?")
                .to_string();
            out.push(Hop {
                file: name.clone(),
                text,
                kind: step.kind.as_str().to_string(),
                via: step.via.as_str().to_string(),
                index: step.index,
                crossing: step.crossing.map(|c| format!("{c:?}").to_ascii_lowercase()),
            });
        }
    }
    out
}

fn describe(hops: &[Hop]) -> String {
    hops.iter()
        .map(|h| {
            format!(
                "{}:{} kind={} via={} idx={:?} cross={:?}",
                h.file, h.text, h.kind, h.via, h.index, h.crossing
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn flow(
    analyzer: &AccurateAnalyzer,
    path: &Path,
    content: &str,
    range: ByteRange,
    direction: FlowDirection,
    call_steps: bool,
) -> FlowResult {
    analyzer
        .data_flow(
            path,
            content,
            range,
            FlowOptions {
                direction,
                one_hop: true,
                across_calls: !call_steps,
                call_steps,
                ..FlowOptions::default()
            },
        )
        .unwrap_or_else(|e| panic!("data_flow: {e}"))
}

#[test]
fn caller_pruning_only_removes_steps_out_of_the_callee() {
    use language_core::Crossing;

    let dir = tempfile::tempdir().unwrap();
    let library = "export function pass(value) { return value; }\n";
    let client = "import { pass } from './library'; const a = pass('a'); const b = pass('b');";
    let library_path = dir.path().join("library.js");
    let client_path = dir.path().join("client.js");
    fs::write(&library_path, library).unwrap();
    fs::write(&client_path, client).unwrap();
    let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());

    for (path, source, range, direction, removed) in [
        (
            &library_path,
            library,
            ident_ranges(library, "value")[0],
            FlowDirection::Backward,
            2,
        ),
        (
            &library_path,
            library,
            ident_ranges(library, "value")[1],
            FlowDirection::Forward,
            2,
        ),
        (
            &client_path,
            client,
            text_range(client, "pass('a')"),
            FlowDirection::Backward,
            0,
        ),
    ] {
        let options = FlowOptions {
            direction,
            one_hop: true,
            call_steps: true,
            ..FlowOptions::default()
        };
        let mut expected = analyzer.data_flow(path, source, range, options).unwrap();
        let mut removed_steps = 0;
        for file in &mut expected.files {
            file.steps.retain(|step| {
                let keep = step.crossing != Some(Crossing::Out);
                removed_steps += usize::from(!keep);
                keep
            });
        }
        assert_eq!(removed_steps, removed);
        let origin = path.canonicalize().unwrap();
        expected
            .files
            .retain(|file| file.file_path == origin || !file.steps.is_empty());
        let pruned = analyzer
            .data_flow(
                path,
                source,
                range,
                FlowOptions {
                    skip_caller_steps: true,
                    ..options
                },
            )
            .unwrap();
        assert_eq!(pruned, expected);
    }
}

fn call_sites(result: &CallGraphResult) -> Vec<String> {
    let mut out = Vec::new();
    for file in &result.files {
        for entry in &file.entries {
            let Some((path, range)) = &entry.call_site else {
                continue;
            };
            let Some(content) = result
                .files
                .iter()
                .find(|f| &f.file_path == path)
                .map(|f| f.content.as_str())
            else {
                continue;
            };
            let text = content
                .get(range.start as usize..range.end as usize)
                .unwrap_or("");
            out.push(format!(
                "{}:{text}",
                path.file_name().unwrap().to_string_lossy()
            ));
        }
    }
    out.sort();
    out
}

#[test]
fn calls_through_local_registries_follow_the_reaching_store() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("registry.js");
    let src = r#"function handler(x) { return x; }
function replacement(x) { return x; }
const handlers = new Map();
handlers.set("k", handler);
const selected = handlers.get("k");
selected(1);
handler(1);
handlers.get("k")(2);
const wrong = handlers.get("other");
wrong(3);
const unknown = handlers.get(key);
unknown(4);
handlers.set("k", replacement);
const replaced = handlers.get("k");
replaced(5);
handlers.set("k", 0);
const disabled = handlers.get("k");
disabled(6);
handlers.set(9, handler);
handlers.get("9")(7);
handlers.get(9)(8);
const ambiguous = new Map();
ambiguous.set("k", handler);
ambiguous.set(key, replacement);
ambiguous.get("k")(9);

const table = { k: handler };
const fromTable = table.k;
fromTable(10);
table["other"] = replacement;
const missing = table["missing"];
missing(11);
table["k"] = 0;
const noLongerCallable = table.k;
noLongerCallable(12);
table.k(18);
table.k = replacement;
table["k"](13);

function changed(condition) {
    const map = new Map();
    map.set("k", handler);
    if (condition) map.set("k", replacement);
    map.get("k")(14);
}
function cleared() {
    const map = new Map();
    map.set("k", handler);
    map.get("k")(19);
    map.clear();
    map.get("k")(15);
}
function uninitialized() {
    const map = new Map();
    map.get("k")(16);
    map.set("k", handler);
}
function alias() {
    const map = new Map();
    map.set("k", handler);
    opaque(map);
    map.get("k")(17);
}
"#;
    fs::write(&path, src).unwrap();
    let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());

    for (site, target) in [
        ("selected(1)", Some(("handler", CallEdgeKind::Direct))),
        ("handler(1)", Some(("handler", CallEdgeKind::Direct))),
        (
            "handlers.get(\"k\")(2)",
            Some(("handler", CallEdgeKind::Direct)),
        ),
        ("wrong(3)", None),
        ("unknown(4)", None),
        ("replaced(5)", Some(("replacement", CallEdgeKind::Direct))),
        ("disabled(6)", None),
        ("handlers.get(\"9\")(7)", None),
        (
            "handlers.get(9)(8)",
            Some(("handler", CallEdgeKind::Direct)),
        ),
        ("ambiguous.get(\"k\")(9)", None),
        ("fromTable(10)", Some(("handler", CallEdgeKind::Direct))),
        ("missing(11)", None),
        ("noLongerCallable(12)", None),
        ("table.k(18)", None),
        (
            "table[\"k\"](13)",
            Some(("replacement", CallEdgeKind::Method)),
        ),
        ("map.get(\"k\")(14)", None),
        (
            "map.get(\"k\")(19)",
            Some(("handler", CallEdgeKind::Direct)),
        ),
        ("map.get(\"k\")(15)", None),
        ("map.get(\"k\")(16)", None),
        ("map.get(\"k\")(17)", None),
    ] {
        let graph = analyzer
            .call_graph(
                &path,
                src,
                text_range(src, site),
                CallGraphOptions::default(),
            )
            .unwrap();
        let targets: Vec<_> = graph
            .files
            .iter()
            .flat_map(|file| &file.entries)
            .filter(|entry| entry.resolved)
            .map(|entry| (entry.name.as_deref().unwrap(), entry.via))
            .collect();
        assert_eq!(targets, target.into_iter().collect::<Vec<_>>(), "{site}");
    }

    let callers = analyzer
        .call_graph(
            &path,
            src,
            text_range(src, "handler"),
            CallGraphOptions {
                direction: CallGraphDirection::Callers,
                ..Default::default()
            },
        )
        .unwrap();
    let sites = call_sites(&callers);
    assert!(sites.iter().any(|s| s == "registry.js:selected(1)"));
    assert!(!sites.iter().any(|s| s == "registry.js:replaced(5)"));
}

#[test]
fn calls_through_a_registry_keep_bound_arguments() {
    let dir = tempfile::tempdir().unwrap();
    let lib = dir.path().join("lib.ts");
    let app = dir.path().join("app.ts");
    let def = "export function target(first: number, second: number) { return second; }";
    let src = r#"import { target } from "./lib";
const handlers = new Map<string, (value: number) => number>();
handlers.set("k", target.bind(undefined, 101));
const ready = handlers.get("k")!;
ready(202);
"#;
    fs::write(&lib, def).unwrap();
    fs::write(&app, src).unwrap();
    let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
    let callers = analyzer
        .call_graph(
            &lib,
            def,
            text_range(def, "target"),
            CallGraphOptions {
                direction: CallGraphDirection::Callers,
                ..Default::default()
            },
        )
        .unwrap();
    assert!(call_sites(&callers)
        .iter()
        .any(|s| s == "app.ts:ready(202)"));
    let returns = hops(&flow(
        &analyzer,
        &app,
        src,
        text_range(src, "ready(202)"),
        FlowDirection::Backward,
        true,
    ));
    assert!(
        returns.iter().any(|h| h.file == "lib.ts"
            && h.text == "second"
            && h.crossing.as_deref() == Some("into")),
        "{}",
        describe(&returns)
    );
    for (arg, parameter, position) in [("101", "first", 0), ("202", "second", 1)] {
        let actual = hops(&flow(
            &analyzer,
            &app,
            src,
            text_range(src, arg),
            FlowDirection::Forward,
            true,
        ));
        assert!(
            actual.iter().any(|h| h.text == parameter
                && h.index == Some(position)
                && h.crossing.as_deref() == Some("into")),
            "{}",
            describe(&actual)
        );
    }
}

#[test]
fn bound_arguments_keep_their_positions_across_files() {
    let dir = tempfile::tempdir().unwrap();
    let lib = dir.path().join("lib.ts");
    let app = dir.path().join("app.ts");
    let def =
        "export function target(first: number, second: number, third: number) { return third; }";
    let src = r#"import { target } from "./lib";
const partially = target.bind({ ignored: 0 }, 101);
const ready = partially.bind(null, 202);
export function run() { return ready(303); }
const unknown = target.bind(null, ...dynamic);
export function spread() { return unknown(404); }
"#;
    fs::write(&lib, def).unwrap();
    fs::write(&app, src).unwrap();
    let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
    let callers = analyzer
        .call_graph(
            &lib,
            def,
            text_range(def, "target"),
            CallGraphOptions {
                direction: CallGraphDirection::Callers,
                ..Default::default()
            },
        )
        .unwrap();
    assert_eq!(
        call_sites(&callers),
        ["app.ts:ready(303)", "app.ts:unknown(404)"]
    );
    for (parameter, arg, position) in [
        ("first", "101", 0),
        ("second", "202", 1),
        ("third", "303", 2),
    ] {
        let backward = hops(&flow(
            &analyzer,
            &lib,
            def,
            text_range(def, parameter),
            FlowDirection::Backward,
            true,
        ));
        let arguments: Vec<_> = backward
            .iter()
            .filter(|h| h.crossing.as_deref() == Some("out"))
            .map(|h| h.text.as_str())
            .collect();
        assert_eq!(arguments, [arg], "{}", describe(&backward));
        let forward = hops(&flow(
            &analyzer,
            &app,
            src,
            text_range(src, arg),
            FlowDirection::Forward,
            true,
        ));
        assert!(
            forward.iter().any(|h| h.text == parameter
                && h.index == Some(position)
                && h.crossing.as_deref() == Some("into")),
            "{}",
            describe(&forward)
        );
        let legacy = hops(
            &analyzer
                .data_flow(
                    &app,
                    src,
                    text_range(src, arg),
                    FlowOptions {
                        interprocedural: true,
                        direction: FlowDirection::Forward,
                        ..Default::default()
                    },
                )
                .unwrap(),
        );
        assert!(
            legacy
                .iter()
                .any(|h| h.text == parameter && h.index == Some(position)),
            "{}",
            describe(&legacy)
        );
    }
    for arg in ["{ ignored: 0 }", "404"] {
        let forward = hops(&flow(
            &analyzer,
            &app,
            src,
            text_range(src, arg),
            FlowDirection::Forward,
            true,
        ));
        assert!(forward.is_empty(), "{}", describe(&forward));
    }
}

#[test]
fn calls_through_a_closed_local_entry_map_preserve_the_key_and_argument_positions() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("app.js");
    let src = r#"
function review(owner, input) { return input; }
function decoy() {}
const actions = { review, spare: decoy };
const mapped = Object.fromEntries(Object.entries(actions).map(([k, f]) => [k, f.bind(null, 41)]));
function handle(prefix, actions, input) { const { review: invoke } = actions; return invoke(input); }
const run = handle.bind(null, 99, mapped);
run("request");
function literal({ review: cb }) { return cb(); }
literal({ review: decoy });
function unknown({ review: other }) { return other(); }
unknown(Object.fromEntries(Object.entries({review, ...opaque}).map(([k, f]) => [k, f.bind(null, 42)])));
function changed({ review: mutated }) { return mutated(); }
const writable = { review };
writable.review = decoy;
changed(Object.fromEntries(Object.entries(writable).map(([k, f]) => [k, f.bind(null, 43)])));
function rekeyed({ review: renamed }) { return renamed(); }
rekeyed(Object.fromEntries(Object.entries({review}).map(([k, f]) => ["alias", f.bind(null, 44)])));
"#;
    fs::write(&path, src).unwrap();
    let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
    let callers = |name| {
        call_sites(
            &analyzer
                .call_graph(
                    &path,
                    src,
                    text_range(src, name),
                    CallGraphOptions {
                        direction: CallGraphDirection::Callers,
                        ..Default::default()
                    },
                )
                .unwrap(),
        )
    };
    assert_eq!(callers("review"), ["app.js:invoke(input)"]);
    assert_eq!(callers("decoy"), ["app.js:cb()"]);
    let owner = hops(&flow(
        &analyzer,
        &path,
        src,
        text_range(src, "owner"),
        FlowDirection::Backward,
        true,
    ));
    assert_eq!(
        owner
            .iter()
            .filter_map(|h| h.index.map(|i| (i, h.text.as_str())))
            .collect::<Vec<_>>(),
        [(0, "41")]
    );
    let input = hops(&flow(
        &analyzer,
        &path,
        src,
        text_range(src, "input"),
        FlowDirection::Backward,
        true,
    ));
    assert_eq!(
        input
            .iter()
            .filter_map(|h| h.index.map(|i| (i, h.text.as_str())))
            .collect::<Vec<_>>(),
        [(1, "input")]
    );
    let forwarded = hops(&flow(
        &analyzer,
        &path,
        src,
        text_range(src, r#""request""#),
        FlowDirection::Forward,
        true,
    ));
    assert_eq!(
        forwarded
            .iter()
            .filter_map(|h| h.index.map(|i| (i, h.text.as_str())))
            .collect::<Vec<_>>(),
        [(2, "input")]
    );
}

#[test]
fn bound_helpers_follow_handlers_projected_from_namespace_values() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let path = root.join("use.js");
    let src = r#"
import * as modules from "./barrel.js";
import * as helpers from "./helpers.js";
const mapped = Object.fromEntries(Object.entries(helpers).map(([k, fn]) => [k, fn.bind(null, 41)]));
for (const { handler } of Object.values(modules)) register(handler.bind(null, mapped));
for (const { wrong } of Object.values(opaque)) register(wrong.bind(null, mapped));
"#;
    let handler = r#"
export function handler(helpers, input) {
    const { review } = helpers;
    return review(input);
}
export function notRegistered(helpers, input) {
    const { review } = helpers;
    return review("decoy");
}
"#;
    let helper = "export function review(owner, input) { return input; }";
    for (file, text) in [
        ("use.js", src),
        ("handler.js", handler),
        ("barrel.js", r#"export * as selected from "./handler.js";"#),
        ("helpers.js", helper),
        ("other.js", "export function review() {}"),
    ] {
        fs::write(root.join(file), text).unwrap();
    }
    let analyzer = AccurateAnalyzer::new(root.to_path_buf());
    let helper_path = root.join("helpers.js");
    let graph = analyzer
        .call_graph(
            &helper_path,
            helper,
            text_range(helper, "review"),
            CallGraphOptions {
                direction: CallGraphDirection::Callers,
                ..Default::default()
            },
        )
        .unwrap();
    assert_eq!(call_sites(&graph), ["handler.js:review(input)"]);
    let owner = hops(&flow(
        &analyzer,
        &helper_path,
        helper,
        text_range(helper, "owner"),
        FlowDirection::Backward,
        true,
    ));
    assert_eq!(
        owner
            .iter()
            .filter_map(|hop| hop.index.map(|index| (index, hop.text.as_str())))
            .collect::<Vec<_>>(),
        [(0, "41")]
    );
    // Binding the handler in the loop doesn't execute it.
    let graph = analyzer
        .call_graph(
            &path,
            src,
            text_range(src, "handler.bind(null, mapped)"),
            CallGraphOptions::default(),
        )
        .unwrap();
    assert!(graph
        .files
        .iter()
        .flat_map(|file| &file.entries)
        .all(|entry| !entry.resolved));
}

#[test]
fn instance_receiver_reads_the_store_that_precedes_an_overwrite() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("receiver.js");
    let src = r#"
class Job { issue(input) { return input; } }
class Decoy { issue(input) { return input; } }
function build(enabled) {
    const response = {};
    response.job = new Job();
    if (enabled && "job" in response) {
        response.job = response.job.issue("original");
    }
    response.job.issue("ambiguous");
    return response;
}
function similar() {
    const response = {};
    response.job = new Decoy();
    response.job.issue("decoy");
    return response;
}
function unknown(response) { response.job.issue("unknown"); }
function loop(enabled) {
    const response = {};
    response.job = new Job();
    while (enabled) response.job = response.job.issue("repeated");
}
"#;
    fs::write(&path, src).unwrap();
    let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
    let issues = ident_ranges(src, "issue");
    for (i, declaration) in [
        (2, Some(issues[0])),
        (3, None),
        (4, Some(issues[1])),
        (5, None),
        (6, None),
    ] {
        let def = analyzer
            .get_definition(&path, src, issues[i], Default::default())
            .unwrap()
            .map(|result| result.location.range);
        assert_eq!(def, declaration, "call {i}");
    }
    for (id, caller) in [
        (issues[0], r#"receiver.js:response.job.issue("original")"#),
        (issues[1], r#"receiver.js:response.job.issue("decoy")"#),
    ] {
        let graph = analyzer
            .call_graph(
                &path,
                src,
                id,
                CallGraphOptions {
                    direction: CallGraphDirection::Callers,
                    ..Default::default()
                },
            )
            .unwrap();
        assert_eq!(call_sites(&graph), [caller]);
    }
    let read = src.find(r#"response.job.issue("original")"#).unwrap() as u32;
    let result = flow(
        &analyzer,
        &path,
        src,
        ByteRange::new(read, read + "response.job".len() as u32),
        FlowDirection::Backward,
        true,
    );
    let store = src.find("response.job = new Job()").unwrap() as u32;
    assert_eq!(
        result
            .files
            .iter()
            .flat_map(|file| &file.steps)
            .filter(|hop| hop.via == language_core::FlowEdgeKind::Store)
            .map(|hop| hop.range.start)
            .collect::<Vec<_>>(),
        [store]
    );
}

#[test]
fn bound_this_projects_the_original_receiver_without_invoking_registration() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("app.js");
    let src = r#"
function make() { return class Job { constructor() {} issue() {} static validate() {} }; }
class Service { #job; get Job() { this.#job ||= make(); return this.#job; } }
class Decoy { issue() {} }
const service = new Service(), decoy = { Job: Decoy };
function fromContext(ctx) {
    const task = new ctx.service.Job();
    task.issue();
    ctx.service.Job.validate();
}
fromContext({service});
function opaqueContext(ctx) { new ctx.service.Job().issue(); }
function render() { const { Job } = this; return new Job().issue("bound"); }
const once = render.bind(service);
const twice = once.bind(decoy);
twice.call(decoy);
function explicit() { const { Job } = this; return new Job().issue("explicit"); }
explicit.call(decoy);
function register() { const { Job } = this; return new Job().issue("registered"); }
const held = register.bind(service);
function construction() { const { Job } = this; return new Job().issue("constructed"); }
const construct = construction.bind(service);
new construct();
"#;
    fs::write(&path, src).unwrap();
    let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
    let callers = |name: ByteRange| {
        call_sites(
            &analyzer
                .call_graph(
                    &path,
                    src,
                    name,
                    CallGraphOptions {
                        direction: CallGraphDirection::Callers,
                        ..Default::default()
                    },
                )
                .unwrap(),
        )
    };
    assert_eq!(
        callers(ident_ranges(src, "issue")[0]),
        [r#"app.js:new Job().issue("bound")"#, "app.js:task.issue()"]
    );
    assert_eq!(
        callers(ident_ranges(src, "issue")[1]),
        [r#"app.js:new Job().issue("explicit")"#]
    );
    assert_eq!(
        callers(text_range(src, "validate")),
        ["app.js:ctx.service.Job.validate()"]
    );
    assert_eq!(callers(text_range(src, "register")), Vec::<String>::new());
    let render = src.find("function render").unwrap();
    let receiver = text_range(&src[render..], "this");
    let backward = hops(&flow(
        &analyzer,
        &path,
        src,
        ByteRange::new(render as u32 + receiver.start, render as u32 + receiver.end),
        FlowDirection::Backward,
        true,
    ));
    assert_eq!(
        backward
            .iter()
            .filter(|h| h.via == "receiver")
            .map(|h| h.text.as_str())
            .collect::<Vec<_>>(),
        ["service"]
    );
}

#[test]
fn projects_only_the_selected_object_or_namespace_entry() {
    let dir = tempfile::tempdir().unwrap();
    let lib = dir.path().join("lib.js");
    let grant = dir.path().join("grant.js");
    let app = dir.path().join("app.js");
    let def =
        "export function chosen(ctx, message) { return message; }\nexport function spare() {}\n";
    let grants = r#"export function grant(prefix, { chosen: invoke, spare }) { return invoke("mapped"); }
export const literal = ({ inner: { chosen: useChosen } }) => useChosen("literal");
export function namespace(bag) { return bag.chosen(null, "namespace"); }
export function unmanaged({ chosen }) { return chosen("unbounded"); }
export function shadowed({ chosen }) { return chosen("shadowed"); }
export function rekeyed({ chosen }) { return chosen("rekeyed"); }
export function open({ chosen }) { return chosen("open"); }
"#;
    let src = r#"import * as ns from "./lib.js";
import { grant, literal, namespace, unmanaged, shadowed, rekeyed, open } from "./grant.js";
const bag = Object.fromEntries(Object.entries(ns).map(([k, v]) => [k, v.bind(undefined, 42)]));
const handler = grant.bind(undefined, "ignored", bag);
// Registration is not a call of grant.
registry.handler = handler;
literal({ inner: { chosen: ns.chosen.bind(null, 43), spare: ns.spare } });
namespace(ns);
unmanaged(Object.fromEntries(Object.entries(unknown).map(([k, v]) => [k, v.bind(null, 44)])));
function install(Object) {
  shadowed(Object.fromEntries(Object.entries(ns).map(([k, v]) => [k, v.bind(null, 45)])));
}
rekeyed(Object.fromEntries(Object.entries(ns).map(([k, v]) => ["chosen", v.bind(null, 46)])));
open({ chosen: ns.chosen, ...unknown });
const unrelated = { chosen: ns.spare };
unrelated.chosen();
"#;
    for (path, content) in [(&lib, def), (&grant, grants), (&app, src)] {
        fs::write(path, content).unwrap();
    }
    let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
    let callers = |name| {
        let result = analyzer
            .call_graph(
                &lib,
                def,
                text_range(def, name),
                CallGraphOptions {
                    direction: CallGraphDirection::Callers,
                    ..Default::default()
                },
            )
            .unwrap();
        call_sites(&result)
    };
    assert_eq!(
        callers("chosen"),
        [
            r#"grant.js:bag.chosen(null, "namespace")"#,
            r#"grant.js:invoke("mapped")"#,
            r#"grant.js:useChosen("literal")"#,
        ]
    );
    assert_eq!(callers("spare"), ["app.js:unrelated.chosen()"]);
    let backward = hops(&flow(
        &analyzer,
        &grant,
        grants,
        text_range(grants, "useChosen"),
        FlowDirection::Backward,
        true,
    ));
    assert_eq!(
        backward
            .iter()
            .filter(|h| h.crossing.is_some())
            .map(|h| h.text.as_str())
            .collect::<Vec<_>>(),
        ["ns.chosen.bind(null, 43)"],
        "{}",
        describe(&backward)
    );
    let positional = hops(&flow(
        &analyzer,
        &lib,
        def,
        text_range(def, "message"),
        FlowDirection::Backward,
        true,
    ));
    assert!(
        positional
            .iter()
            .any(|h| h.text == r#""mapped""# && h.crossing.is_some()),
        "{}",
        describe(&positional)
    );
    let callees = analyzer
        .call_graph(
            &grant,
            grants,
            text_range(grants, r#"invoke("mapped")"#),
            CallGraphOptions::default(),
        )
        .unwrap();
    assert!(
        callees
            .files
            .iter()
            .flat_map(|f| &f.entries)
            .any(|e| e.resolved && e.name.as_deref() == Some("chosen")),
        "{callees:?}"
    );
    let read = hops(&flow(
        &analyzer,
        &grant,
        grants,
        text_range(grants, "bag.chosen"),
        FlowDirection::Backward,
        true,
    ));
    assert!(
        read.iter()
            .any(|h| h.file == "lib.js" && h.text == "chosen" && h.via == "property"),
        "{}",
        describe(&read)
    );
    let entry = hops(&flow(
        &analyzer,
        &app,
        src,
        text_range(src, "ns.chosen.bind(null, 43)"),
        FlowDirection::Forward,
        true,
    ));
    assert!(
        entry
            .iter()
            .any(|h| h.text == "useChosen" && h.via == "property")
            && !entry
                .iter()
                .any(|h| h.text == "spare" || h.text == "bag.chosen"),
        "{}",
        describe(&entry)
    );
}

/// Forward uses, a few hops, staying inside the function. True when a step's
/// text contains `needle` (the library call the wrapper's parameter reaches).
fn reaches_in_function(
    analyzer: &AccurateAnalyzer,
    path: &Path,
    content: &str,
    start: ByteRange,
    needle: &str,
) -> bool {
    let mut queue = vec![start];
    let mut seen = Vec::new();
    for _ in 0..6 {
        let mut next = Vec::new();
        for range in queue {
            if seen.contains(&(range.start, range.end)) {
                continue;
            }
            seen.push((range.start, range.end));
            let result = flow(
                analyzer,
                path,
                content,
                range,
                FlowDirection::Forward,
                false,
            );
            for file in &result.files {
                for step in &file.steps {
                    if step.crossing.is_some() {
                        continue;
                    }
                    let text = file
                        .content
                        .get(step.range.start as usize..step.range.end as usize)
                        .unwrap_or("");
                    if text.contains(needle) {
                        return true;
                    }
                    next.push(step.range);
                }
            }
        }
        queue = next;
        if queue.is_empty() {
            break;
        }
    }
    false
}

struct Case {
    /// File the wrapper is written in.
    def_file: &'static str,
    /// Identifier of the wrapper function (its declaration name).
    fn_name: &'static str,
    /// Parameter that should reach the library call. Second occurrence is the use.
    param: &'static str,
    /// Argument position of `param`.
    index: u32,
    /// Call-site arguments that should flow to `param` (and back).
    call_keys: &'static [&'static str],
    /// Text of the library call the parameter reaches.
    sink: &'static str,
}

fn check(analyzer: &AccurateAnalyzer, root: &Path, case: &Case, failures: &mut Vec<String>) {
    let def_path = root.join(case.def_file);
    let def = fs::read_to_string(&def_path).unwrap();
    let label = format!("{}:{}", case.def_file, case.fn_name);

    let fn_ranges = ident_ranges(&def, case.fn_name);
    assert!(!fn_ranges.is_empty(), "{label}: no {}", case.fn_name);
    // The name can be a property key before it is the function (`prop: function prop`).
    // Ask each occurrence until one is the function.
    let mut callers = None;
    let mut last_err = String::new();
    for range in fn_ranges {
        match analyzer.call_graph(
            &def_path,
            &def,
            range,
            CallGraphOptions {
                direction: CallGraphDirection::Callers,
                ..CallGraphOptions::default()
            },
        ) {
            Ok(result) => {
                callers = Some(result);
                break;
            }
            Err(e) => last_err = e.to_string(),
        }
    }
    let callers = callers.unwrap_or_else(|| panic!("{label} callers: {last_err}"));
    let sites = call_sites(&callers);
    for key in case.call_keys {
        if !sites.iter().any(|s| s.contains(key)) {
            failures.push(format!(
                "{label}: callers missing {key}\n sites: {sites:#?}"
            ));
        }
    }

    let param_ranges = ident_ranges(&def, case.param);
    if param_ranges.len() < 2 {
        failures.push(format!(
            "{label}: expected param and a use of {}, found {}",
            case.param,
            param_ranges.len()
        ));
        return;
    }
    let param = param_ranges[0];
    let use_in_sink = param_ranges[1];

    let back = hops(&flow(
        analyzer,
        &def_path,
        &def,
        use_in_sink,
        FlowDirection::Backward,
        false,
    ));
    if !back.iter().any(|h| {
        h.kind == FlowNodeKind::Parameter.as_str()
            && h.text == case.param
            && h.index == Some(case.index)
    }) {
        failures.push(format!(
            "{label}: sink use does not come from parameter {} (index {})\n{}",
            case.param,
            case.index,
            describe(&back)
        ));
    }

    let to_callers = hops(&flow(
        analyzer,
        &def_path,
        &def,
        param,
        FlowDirection::Backward,
        true,
    ));
    for key in case.call_keys {
        if !to_callers.iter().any(|h| {
            h.text == *key
                && h.via == FlowEdgeKind::Parameter.as_str()
                && h.crossing.as_deref() == Some("out")
                && h.index == Some(case.index)
        }) {
            failures.push(format!(
                "{label}: parameter does not reach call-site argument {key}\n{}",
                describe(&to_callers)
            ));
        }
    }

    if !reaches_in_function(analyzer, &def_path, &def, param, case.sink) {
        failures.push(format!(
            "{label}: parameter {} does not reach {}",
            case.param, case.sink
        ));
    }

    for key in case.call_keys {
        let (call_path, call_src) = file_with(root, key);
        let arg = ident_ranges(&call_src, key)
            .into_iter()
            .next()
            .unwrap_or_else(|| panic!("{label}: no {key}"));
        let into = hops(&flow(
            analyzer,
            &call_path,
            &call_src,
            arg,
            FlowDirection::Forward,
            true,
        ));
        if !into.iter().any(|h| {
            h.text == case.param
                && h.kind == FlowNodeKind::Parameter.as_str()
                && h.via == FlowEdgeKind::Parameter.as_str()
                && h.crossing.as_deref() == Some("into")
                && h.index == Some(case.index)
                && h.file == case.def_file
        }) {
            failures.push(format!(
                "{label}: call-site argument {key} does not enter parameter {}\n{}",
                case.param,
                describe(&into)
            ));
        }
        // A value from one call does not come out at another call's argument.
        for other in case.call_keys {
            if other != key && into.iter().any(|h| h.text == *other) {
                failures.push(format!("{label}: forward from {key} also reached {other}"));
            }
        }
    }
}

fn file_with(root: &Path, needle: &str) -> (PathBuf, String) {
    for entry in fs::read_dir(root).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            continue;
        }
        let text = fs::read_to_string(&path).unwrap();
        if text.contains(needle) {
            return (path, text);
        }
    }
    panic!("{needle} not in any fixture");
}

#[test]
fn wrapper_params_reach_call_sites_and_the_sink() {
    let dir = tempfile::TempDir::new().unwrap();
    let root = dir.path();
    let write = |name: &str, text: &str| fs::write(root.join(name), text).unwrap();

    // Same file: plain function, arrow, object method, property assignment,
    // class static, and the jose chain (key and alg both flow).
    write(
        "local.js",
        r#"
function plainSign(payload, plainParam, plainAlgParam) {
  return lib.sign(payload, plainParam, { algorithm: plainAlgParam });
}
plainSign(plainPayload, plainCallKey, plainCallAlg);
plainSign(plainPayload2, plainCallKey2, plainCallAlg2);

const arrowSign = (payload, arrowParam, alg) => lib.sign(payload, arrowParam, { algorithm: alg });
arrowSign(arrowPayload, arrowCallKey, "HS256");

const ObjectJWT = {
  objectSign(payload, objectParam, alg) {
    return lib.sign(payload, objectParam, { algorithm: alg });
  },
  propSign: function propSign(payload, propParam, alg) {
    return lib.sign(payload, propParam, { algorithm: alg });
  },
};
ObjectJWT.objectSign(objectPayload, objectCallKey, "HS256");
ObjectJWT.propSign(propPayload, propCallKey, "HS256");

const shorthandSign = function shorthandSign(payload, shortParam, alg) {
  return lib.sign(payload, shortParam, { algorithm: alg });
};
const ShorthandJWT = { shorthandSign };
ShorthandJWT.shorthandSign(shortPayload, shortCallKey, "HS256");

const AssignedJWT = {};
AssignedJWT.sign = function assignedSign(payload, assignedParam, alg) {
  return lib.sign(payload, assignedParam, { algorithm: alg });
};
AssignedJWT.sign(assignedPayload, assignedCallKey, "HS256");
AssignedJWT["sign"](assignedPayloadB, assignedCallKeyB, "HS256");

let LateJWT;
LateJWT.sign = function lateSign(payload, lateParam, alg) {
  return lib.sign(payload, lateParam, { algorithm: alg });
};
LateJWT.sign(latePayload, lateCallKey, "HS256");

class StaticJWT {
  static staticSign(payload, staticParam, alg) {
    return lib.sign(payload, staticParam, { algorithm: alg });
  }
  static fieldSign = function fieldSign(payload, fieldParam, alg) {
    return lib.sign(payload, fieldParam, { algorithm: alg });
  };
}
StaticJWT.staticSign(staticPayload, staticCallKey, "ES256");
StaticJWT.fieldSign(fieldPayload, fieldCallKey, "ES256");

function joseSign(payload, joseParam, joseAlgParam) {
  return new SignJWT(payload).setProtectedHeader({ alg: joseAlgParam }).sign(joseParam);
}
joseSign(josePayload, joseCallKey, joseCallAlg);
"#,
    );

    write(
        "export-fn.js",
        r#"
export function exportSign(payload, exportParam, alg) {
  return lib.sign(payload, exportParam, { algorithm: alg });
}
"#,
    );
    write(
        "export-obj.js",
        r#"
export const ExportObject = {
  objectSign(payload, exportObjParam, alg) {
    return lib.sign(payload, exportObjParam, { algorithm: alg });
  },
};
"#,
    );
    write(
        "export-assign.js",
        r#"
export const ExportAssigned = {};
ExportAssigned.sign = function exportAssignedSign(payload, exportAsgParam, alg) {
  return lib.sign(payload, exportAsgParam, { algorithm: alg });
};
"#,
    );
    write(
        "export-class.js",
        r#"
export class ExportClass {
  static sign(payload, exportClsParam, alg) {
    return lib.sign(payload, exportClsParam, { algorithm: alg });
  }
}
"#,
    );
    write(
        "app.js",
        r#"
import { exportSign } from "./export-fn.js";
import { ExportObject } from "./export-obj.js";
import { ExportAssigned } from "./export-assign.js";
import { ExportClass } from "./export-class.js";
exportSign(exportPayload, exportCallKey, "HS256");
exportSign(exportPayload2, exportCallKey2, "HS256");
ExportObject.objectSign(exportObjPayload, exportObjCallKey, "HS256");
ExportAssigned.sign(exportAsgPayload, exportAsgCallKey, "HS256");
ExportClass.sign(exportClsPayload, exportClsCallKey, "ES256");
"#,
    );

    // CommonJS, the node-oidc-provider shape: a helper object, required elsewhere.
    write(
        "cjs-exports.js",
        r#"
function cjsExportSign(payload, cjsExportParam, alg) {
  return lib.sign(payload, cjsExportParam, { algorithm: alg });
}
exports.sign = cjsExportSign;
"#,
    );
    write(
        "cjs-object.js",
        r#"
module.exports = {
  sign(payload, cjsObjParam, alg) {
    return lib.sign(payload, cjsObjParam, { algorithm: alg });
  },
};
"#,
    );
    write(
        "cjs-assign.js",
        r#"
const JWT = {};
JWT.sign = function cjsAssignSign(payload, cjsAsgParam, alg) {
  return lib.sign(payload, cjsAsgParam, { algorithm: alg });
};
module.exports = JWT;
"#,
    );
    write(
        "cjs-app.js",
        r#"
const Exported = require("./cjs-exports.js");
const AsObject = require("./cjs-object.js");
const Assigned = require("./cjs-assign.js");
Exported.sign(cjsExportPayload, cjsExportCallKey, "HS256");
AsObject.sign(cjsObjPayload, cjsObjCallKey, "HS256");
Assigned.sign(cjsAsgPayload, cjsAsgCallKey, "HS256");
"#,
    );

    // TypeScript: typed export, class static, arrow, property assignment.
    write(
        "ts-jwt.ts",
        r#"
export function tsSign(payload: string, tsParam: string, alg: string) {
  return lib.sign(payload, tsParam, { algorithm: alg });
}
export const tsArrow = (payload: string, tsArrowParam: string, alg: string) =>
  lib.sign(payload, tsArrowParam, { algorithm: alg });
export class TsJWT {
  static tsStaticSign(payload: string, tsClsParam: string, alg: string) {
    return lib.sign(payload, tsClsParam, { algorithm: alg });
  }
}
export const TsAssigned: Record<string, unknown> = {};
TsAssigned.sign = function tsAssignedSign(payload: string, tsAsgParam: string, alg: string) {
  return lib.sign(payload, tsAsgParam, { algorithm: alg });
};
"#,
    );
    write(
        "ts-app.ts",
        r#"
import { tsSign, tsArrow, TsJWT, TsAssigned } from "./ts-jwt";
tsSign(tsPayload, tsCallKey, "HS256");
tsArrow(tsArrowPayload, tsArrowCallKey, "HS256");
TsJWT.tsStaticSign(tsClsPayload, tsClsCallKey, "ES256");
TsAssigned.sign(tsAsgPayload, tsAsgCallKey, "HS256");
"#,
    );

    let analyzer = AccurateAnalyzer::new(root.to_path_buf());
    let cases = [
        Case {
            def_file: "local.js",
            fn_name: "plainSign",
            param: "plainParam",
            index: 1,
            call_keys: &["plainCallKey", "plainCallKey2"],
            sink: "lib.sign",
        },
        Case {
            def_file: "local.js",
            fn_name: "arrowSign",
            param: "arrowParam",
            index: 1,
            call_keys: &["arrowCallKey"],
            sink: "lib.sign",
        },
        Case {
            def_file: "local.js",
            fn_name: "objectSign",
            param: "objectParam",
            index: 1,
            call_keys: &["objectCallKey"],
            sink: "lib.sign",
        },
        Case {
            def_file: "local.js",
            fn_name: "propSign",
            param: "propParam",
            index: 1,
            call_keys: &["propCallKey"],
            sink: "lib.sign",
        },
        Case {
            def_file: "local.js",
            fn_name: "shorthandSign",
            param: "shortParam",
            index: 1,
            call_keys: &["shortCallKey"],
            sink: "lib.sign",
        },
        Case {
            def_file: "local.js",
            fn_name: "assignedSign",
            param: "assignedParam",
            index: 1,
            call_keys: &["assignedCallKey", "assignedCallKeyB"],
            sink: "lib.sign",
        },
        Case {
            def_file: "local.js",
            fn_name: "lateSign",
            param: "lateParam",
            index: 1,
            call_keys: &["lateCallKey"],
            sink: "lib.sign",
        },
        Case {
            def_file: "local.js",
            fn_name: "staticSign",
            param: "staticParam",
            index: 1,
            call_keys: &["staticCallKey"],
            sink: "lib.sign",
        },
        Case {
            def_file: "local.js",
            fn_name: "fieldSign",
            param: "fieldParam",
            index: 1,
            call_keys: &["fieldCallKey"],
            sink: "lib.sign",
        },
        Case {
            def_file: "local.js",
            fn_name: "joseSign",
            param: "joseParam",
            index: 1,
            call_keys: &["joseCallKey"],
            sink: ".sign(joseParam)",
        },
        Case {
            def_file: "export-fn.js",
            fn_name: "exportSign",
            param: "exportParam",
            index: 1,
            call_keys: &["exportCallKey", "exportCallKey2"],
            sink: "lib.sign",
        },
        Case {
            def_file: "export-obj.js",
            fn_name: "objectSign",
            param: "exportObjParam",
            index: 1,
            call_keys: &["exportObjCallKey"],
            sink: "lib.sign",
        },
        Case {
            def_file: "export-assign.js",
            fn_name: "exportAssignedSign",
            param: "exportAsgParam",
            index: 1,
            call_keys: &["exportAsgCallKey"],
            sink: "lib.sign",
        },
        Case {
            def_file: "export-class.js",
            fn_name: "sign",
            param: "exportClsParam",
            index: 1,
            call_keys: &["exportClsCallKey"],
            sink: "lib.sign",
        },
        Case {
            def_file: "cjs-exports.js",
            fn_name: "cjsExportSign",
            param: "cjsExportParam",
            index: 1,
            call_keys: &["cjsExportCallKey"],
            sink: "lib.sign",
        },
        Case {
            def_file: "cjs-object.js",
            fn_name: "sign",
            param: "cjsObjParam",
            index: 1,
            call_keys: &["cjsObjCallKey"],
            sink: "lib.sign",
        },
        Case {
            def_file: "cjs-assign.js",
            fn_name: "cjsAssignSign",
            param: "cjsAsgParam",
            index: 1,
            call_keys: &["cjsAsgCallKey"],
            sink: "lib.sign",
        },
        Case {
            def_file: "ts-jwt.ts",
            fn_name: "tsSign",
            param: "tsParam",
            index: 1,
            call_keys: &["tsCallKey"],
            sink: "lib.sign",
        },
        Case {
            def_file: "ts-jwt.ts",
            fn_name: "tsArrow",
            param: "tsArrowParam",
            index: 1,
            call_keys: &["tsArrowCallKey"],
            sink: "lib.sign",
        },
        Case {
            def_file: "ts-jwt.ts",
            fn_name: "tsStaticSign",
            param: "tsClsParam",
            index: 1,
            call_keys: &["tsClsCallKey"],
            sink: "lib.sign",
        },
        Case {
            def_file: "ts-jwt.ts",
            fn_name: "tsAssignedSign",
            param: "tsAsgParam",
            index: 1,
            call_keys: &["tsAsgCallKey"],
            sink: "lib.sign",
        },
    ];

    let mut failures = Vec::new();
    for case in &cases {
        check(&analyzer, root, case, &mut failures);
    }

    // alg flows through the options object, not only as a direct argument.
    let local = root.join("local.js");
    let local_src = fs::read_to_string(&local).unwrap();
    let alg = ident_ranges(&local_src, "plainAlgParam")[0];
    let alg_callers = hops(&flow(
        &analyzer,
        &local,
        &local_src,
        alg,
        FlowDirection::Backward,
        true,
    ));
    for key in ["plainCallAlg", "plainCallAlg2"] {
        if !alg_callers
            .iter()
            .any(|h| h.text == key && h.index == Some(2))
        {
            failures.push(format!(
                "plainAlgParam does not reach {key}\n{}",
                describe(&alg_callers)
            ));
        }
    }
    if !reaches_in_function(&analyzer, &local, &local_src, alg, "plainAlgParam") {
        // The use is the same name; the sink object should contain it.
        failures.push("plainAlgParam does not reach its use in the options object".into());
    }

    // A returned library call comes back only through the call that was entered.
    let call = text_range(
        &local_src,
        "plainSign(plainPayload, plainCallKey, plainCallAlg)",
    );
    let returned = hops(&flow(
        &analyzer,
        &local,
        &local_src,
        call,
        FlowDirection::Backward,
        true,
    ));
    if !returned.iter().any(|h| {
        h.text.contains("lib.sign") && h.via == "return" && h.crossing.as_deref() == Some("into")
    }) {
        failures.push(format!(
            "plainSign's result does not come from its return\n{}",
            describe(&returned)
        ));
    }

    assert!(failures.is_empty(), "{}", failures.join("\n\n"));
}
