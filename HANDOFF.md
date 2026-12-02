# Handoff: Rust semantic support for JSSG

Status on Dec 2, 2026: finished and tested on its branch, not merged, no PR. Two decisions wait on Dev (below).

## Goal

Make JSSG's semantic analyses work on Rust code the way they already work on JavaScript/TypeScript and Python:

```ts
import { callGraph, dataflow, symbols, types, entryPoints, join, crawl } from "codemod/ast-grep";

const { callers, callees } = callGraph("rust");
const { sources, uses } = dataflow("rust");
const { definition, references, resolveModule, specifierFor } = symbols("rust");
const { typeOf } = types("rust");
const outside = entryPoints("rust");          // Lookup: fn -> [{ kind, label }]
const linked = join({ language: "rust", from: {...}, to: {...} }); // default: resolve via definition, fall back to text
```

Backed by rust-analyzer's library crates (`ra_ap_*`), shaped like `language-python` and `language-flow`.

## What's done

- **Repo:** `codemod/codemod`
- **Branch:** `dev/rust-semantic` (https://github.com/codemod/codemod/tree/dev/rust-semantic)
- **Base:** `9be710c` on `dev/semantic-queries` (the "lookups replace node methods" API).
- **Commits:** all authored by Dev Agrawal, with no Claude attribution.
  - `9cb5cf7` feat(language-rust): Rust semantics on rust-analyzer. Adds the new crate `crates/language-rust`, and a `resolve_call` hook on `FlowHost` in `crates/language-flow/src/query.rs`.
  - `3974ce7` feat(semantic): Rust in callGraph, dataflow, symbols, types, entryPoints and join. Covers the factory, sandbox and sg_node wiring, the workflow spec and the docs.
  - The HANDOFF.md commit on top of those (this file).
- **PR:** none.

### What each piece does

- `crates/language-rust/src/`
  - `workspace.rs`: loads the crate with `cargo metadata --offline`. If that fails, it tries `--no-deps`, and then loads the `.rs` files as standalone (detached) files.
  - `provider.rs`: `RaSemanticProvider`. Workspace scope loads the whole Cargo workspace. File scope loads each file on its own.
  - `symbols.rs`: definition, references and typeOf, through `hir::Semantics`.
  - `modules.rs`: `resolveModule("crate::tax")` gives `src/tax.rs`, and `specifierFor` goes back the other way. Importers are here too.
  - `facts.rs`: turns Rust syntax into `language_flow::FileFlow`, the same flow facts JS/TS uses. A binding's node is the name alone (`sum` in `let mut sum`), so that a crawl works.
  - `host.rs`: `RsFlow`. rust-analyzer resolves each call, including trait calls, which come back `via: "type"`.
  - `entry.rs`: entry points. The kinds are main, test, bench, ffi (`extern`/`no_mangle`), trait-impl and export (public API), with path labels like `shop::tax::vat`.
- `crates/semantic-factory`: maps `"rust" | "rs"` to `RaSemanticProvider` in both scopes. Rust needs the real filesystem, so it is off when `fs_root` is set.
- `crates/codemod-sandbox`: `Family::Rust` in `analysis.rs`, and the gate in `sg_node.rs` allows Rust.
- **Docs:**
  - `docs/community/jssg/semantic-analysis.mdx`: a Rust row and a Rust paragraph.
  - `docs/community/jssg/dataflow.mdx`: a new `## Rust` section, with the dead-code demo below.
  - `docs/community/workflows/changelog.mdx`: an "experimental" bullet.

### Demo (from dataflow.mdx)

```ts
const reached = await crawl(callGraph("rust").callees, entryPoints("rust").keys());
const live = new Set([...reached.keys()].map((node) => node.key()));
const dead = root.findAll({ rule: { kind: "function_item" } })
  .filter((fn) => !live.has(fn.key()))
  .map((fn) => fn.field("name").text());   // ["unused"]
```

### Tests (all passed on Nov 26)

- **Crate specs:** `crates/language-rust/tests/`, 36 tests:
  - call_graph 7
  - dataflow 9
  - entry_points 8
  - file_scope 1
  - modules 4
  - symbols 7

  Each test builds a throwaway Cargo project through `tests/support` and checks one rule.
- **Workflow spec:** `crates/workflow/tests/semantic_rust.rs`. This uses Dev's chosen layout: one run on a small `shop` crate (a trait `Item`, `Book`/`Pen` impls, `tax::vat`, a dead `unused()`), with 12 named `test(...)` cases. Each case is its own Rust `#[test]`, and `every_case_is_reported` catches a case that runs but is never reported. 13 tests pass in 52s.
- **Other suites, all green:**
  - every workflow test binary
  - workflow lib 80
  - semantic-factory 17+3
  - sandbox lib 117
  - sandbox integration 74 (the unsupported-language error case now uses Go, since Rust is supported)
- **Checks:** `cargo fmt` and clippy are clean on language-rust, semantic-factory and codemod-sandbox.

## What's not done

1. **Rebase onto the current `dev/semantic-queries`** (`316acbc`, 20 commits past `9be710c`). A trial merge conflicts in 3 files:
   - `crates/codemod-sandbox/src/ast_grep/analysis.rs`: Family::Rust next to the new Python/imports work. Keep both.
   - `crates/codemod-sandbox/tests/integration/semantic/fixtures/codemods/js_dataflow_errors.js`: deleted upstream by `b095ff7` (one test per fixture). Move the "unsupported language is Go" case into wherever upstream's error cases now live.
   - `docs/community/workflows/changelog.mdx`: keep both bullets.

   Upstream also added `symbols(lang).imports` / `.importers` lookups (`59badb1`). Rust has `importers` in the provider but no `imports` lookup yet.
2. **No PR.** The plan is that the semantic work goes in as ONE PR into `engine/code-first`, so Rust most likely folds into the semantic-queries PR rather than getting its own.
3. **Not measured:** the size of the release CLI binary with rust-analyzer linked in.
4. **Not built:** `imports` lookup for Rust, proc-macro expansion, build scripts.

## Decisions waiting on Dev

1. **Is Rust analysis open source or enterprise-only?** The docs listed Rust as enterprise-only, and the branch removes it from that list.
   - Options: open source (like JS/TS and Python), or enterprise-only (restore the list entry, and gate `"rust"` in the factory behind the enterprise feature).
   - My pick: open source. It sits on the same shared engine as Python, and Rust codemod authors are a devrel story.
2. **Ship rust-analyzer, or something lighter?**
   - Cost: 193 crates (32 `ra_ap_*`) against about 5 for a syn-only approach. A release build of the rust-analyzer crates takes about 2.5 min on 4 cores, a debug test binary is about 1.5 GB, and a workspace load takes about 2s per step.
   - syn alone can't resolve calls, definitions or types, so most of the API would be text matches.
   - My pick: keep rust-analyzer, marked experimental as the changelog says. If binary size matters, put it behind a cargo feature.

## How to resume

```bash
git clone https://github.com/codemod/codemod && cd codemod
git fetch origin dev/rust-semantic dev/semantic-queries
git checkout -b rust-semantic origin/dev/rust-semantic

# rebase onto the latest semantic work (3 conflicts, see above)
git rebase origin/dev/semantic-queries

# build: the toolchain must be >= 1.97 (ra_ap 0.0.349). Save disk:
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0

cargo test -p language-rust                                # 36 crate specs
cargo test -p codemod-workflow --test semantic_rust        # 13 workflow tests
cargo test -p semantic-factory
cargo test -p codemod-sandbox --lib
cargo test -p codemod-sandbox --test integration_tests
cargo clippy -p language-rust -p semantic-factory -p codemod-sandbox --all-targets
```

Disk: each workflow test binary is about 1.5 GB in debug, so the full workspace test run needs about 30 GB. On a small disk, run one test binary at a time and delete `target/debug/deps/<name>-*` after each.

Before the PR, drop `HANDOFF.md` from the branch, or move it out of the repo root.

## Known issues and gaps

- **Version pins:** `ra_ap_* =0.0.349`, because 0.0.350 and later need Rust 1.98. rust-analyzer 0.0.349 needs salsa exactly 0.28.2, so `language-rust/Cargo.toml` pins `ra-salsa` and `ra-salsa-macro-rules` as renamed deps. Python's `ty` keeps its own salsa from git, and the two never meet. Bumping rust-analyzer means bumping that pin too.
- **Not loaded:** build scripts aren't run, and proc macros (derives, attribute macros) aren't expanded. Code those generate is invisible.
- **Missing call edges:** calls into std or dependencies have no callee edge. Function values passed as arguments show up as `callback` edges.
- **Dataflow:** tuple positions aren't tracked, and `&mut self` mutations are reported as "method-call likely".
- **File scope:** each file is loaded alone, so a cross-file definition needs `semanticAnalysis: "workspace"`. One workflow test pins this behaviour.
- **Loading fallback:** `load_detached` uses only the first workspace it finds.
- **Workflow test cases:** cases match on `root.getRoot().filename()`. A case keyed on the `file` object never ran ("TypeError: not a function").

## Where everything lives

- **Code:** `codemod/codemod` branch `dev/rust-semantic`.
- **Bundles (backup, base `9be710c`):** `/mnt/project-files/semantic-queries/codemod-rust.bundle`, and the base API bundle `/mnt/project-files/semantic-queries/codemod-local-api.bundle`.
- **Working notes:** `/mnt/project-files/.task-notes/cmsg_01TSPGaAriSnWz4JvYSbfq2RMqHCLpWJANmiwyp8kEtm7f/working-notes.md`.
- **Plan for the wider semantic work:** `/mnt/project-files/semantic-queries/PLAN.md`.
- **This doc:** `/mnt/project-files/handoff/rust-semantic-support.md`, with a copy as `HANDOFF.md` on `dev/rust-semantic`.
