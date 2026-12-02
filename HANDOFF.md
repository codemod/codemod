# Handoff: Close Python semantic gaps for JSSG

## Goal

Bring JSSG's Python semantic support (`crates/language-python`) to parity with JS/TS, through the new analyses API (lookups and `crawl`, no node methods):

1. The call graph resolves methods called on parameters and other values.
2. Module resolution: `resolveModule`, `specifierFor`, importers.
3. `types("python").typeOf` uses ty (Ruff's checker) inference.
4. Built-in entry points: pyproject, `__main__`, Django, FastAPI, Flask, Celery, click/typer.
5. Tighter Python dataflow scoping.

Show before/after numbers on the shopfloor-django and dispatch-fastapi demos.

## Status: done, not merged

- Repo: `codemod/codemod`
- Branch: `claude/project-thread-34ufd6`, pushed for handoff. No PR, by Dev's decision 6a (see below).
- Base: `local/semantic-queries` at `9be710c`, from `/mnt/project-files/semantic-queries/codemod-local-api.bundle`. The base is included in the pushed branch.
- Commits: 11 on top of the base, all authored by Dev Agrawal, with no attribution lines.

| Commit | What |
|---|---|
| d712168 | `types("python")` turns on ty for `typeOf` and type-resolved member calls |
| 4905ace | Python `resolveModule`, `resolveExport`, `specifierFor`, importers (provider side) |
| d215986 | `symbols(lang).imports` / `.importers` lookups for JS/TS and Python |
| 3dda2ea | Built-in entry points from packaging and frameworks |
| c67d5c0 | Absolute imports resolve like `sys.path` (`shopfloor/celery.py` no longer shadows `celery`) |
| 66b1f5a | Spec: crawl from `entryPoints("python")` reaches what routes call |
| 27b09c2 | Flow scoping: `match` captures bind to the subject; `:=` in comprehensions binds in the enclosing function |
| a281011 | pytest `pythonpath` and the conftest directory are on the import search path |
| e92a91c | A read after an unconditional reassignment sees only the new value (`q = clean(q)` stops a flow) |
| b90bbdb | Module-lookup specs ask for workspace scope; `resolveModule` docs mention Python |
| (top) | This HANDOFF.md |

Gate at `b90bbdb` passed:

- `cargo test -p language-flow -p language-javascript -p language-python -p semantic-factory -p language-core`
- `cargo test -p codemod-sandbox semantic`
- `cargo test -p codemod-workflow`
- clippy with `-D warnings` on those crates, `--all-targets`
- `cargo fmt --all -- --check`

### What a codemod author gets

```ts
import { step, forEachFile } from "codemod/workflow";
import { parse, types, callGraph, symbols, dataflow, entryPoints, crawl } from "codemod/ast-grep";

// ty types: importing and calling types("python") turns ty on for the step.
const { typeOf } = types("python");
typeOf.get(node); // "Repo", "list[Order]", "str | None"

// Member calls on parameters / loop variables resolve by the receiver's type (via: "type").
callGraph("python").callees.get(fnDef);

// Every file that depends on a module (needs semanticAnalysis: "workspace").
await crawl(symbols("python").importers, [parse(file).root()]);

// Live code from routes, tasks, signals, CLI commands, __main__.
await crawl(callGraph("python").callees, entryPoints("python"));

// Taint stops at a sanitizer the value was reassigned through.
await crawl(dataflow("python").sources, [sink], { stopAt: root.findAll("clean($$$)") });
```

## Numbers (scratch harness at provider level, not committed)

| | dispatch-fastapi (163 files) | shopfloor-django (159 files) |
|---|---|---|
| typeOf, types off | 269 / 895 | 143 / 726 |
| typeOf, ty, no venv | 574 / 895 | 428 / 726 |
| typeOf, ty, demo requirements in a local .venv | 836 / 895 | 589 / 726 |
| Unresolved library calls that now carry a declaration | 672 | 86 |
| Extra calls resolved by type | +2 | 0 |
| Scan time, types off → ty with venv | 0.5s → 10s | 0.2s → 4.7s |
| Entry points | 92 http, 7 task, 16 dependency, 1 hook, 1 main | 21 http, 13 task, 8 signal, 17 hook, 1 main |
| Importers of the busiest module | `database/core.py`: 39 | `orders/models.py`: 14 |
| Reads of a variable with several values (reassignment fix) | 42 → 36 of 5135 | 37 → 33 of 2273 |

## Decisions made by Dev (for context)

- **1a:** Importing `types("python")` turns ty on. There is no new option.
- **2b + "also js/ts":** `imports` and `importers` are built-in lookups for both languages.
- Node methods removed (callees, callers, flowsTo, dependsOn, typeInfo, entryPoints, resolveModule, importers, specifierFor, definition, references, flowsFrom, reaches). Python goes only through `symbols(lang)`, `types`, `callGraph`, `dataflow`, `entryPoints` and `crawl`.
- **19a:** `symbols(lang)` follows the step's scope. `imports` and `importers` need workspace scope.
- **20a:** `entryPoints(lang)` is a map from function to reasons.
- **1a (venvs):** Demo requirements were installed into local `.venv`s in read-only demo copies to measure. Nothing was pushed to the demo repos.
- **2a:** Flow-sensitive reassignment.
- **6a:** No separate PR. These commits fold into the main semantic branch (`local/semantic-queries`, then the one PR into `engine/code-first` on `feat/semantic-queries`).

## Not done / open

- **Not folded yet:** I have not checked whether the main semantic thread has folded these commits into `local/semantic-queries`. Check whether `b90bbdb` is an ancestor of that branch. If it isn't, cherry-pick `d712168..b90bbdb` onto it.
- **Library declarations are not exposed:** with a venv, ty knows where `db_session.query` or Django ORM calls are declared, but the `callees` lookup skips unresolved entries. Exposing them, e.g. as edges with `via: "library"`, would be a design choice for Dev.
- **Reassignment only applies to straight-line statements in a function body:**
  - It does not apply at module level, in branches or in loops (those still merge).
  - It does not apply to names that nested functions, lambdas, classes or generators read.
  - There is no phi or SSA merge after an if/else.
- **Walrus edge case:** if a function reads `x` before `(x := …)` in a comprehension, that earlier read resolves outward.
- **ty is slow:** about 4–10s on a 160-file demo. It runs only when a step calls `types("python")`.
- **pyproject only:** pytest `pythonpath` is read only from `[tool.pytest.ini_options]` in `pyproject.toml`, not from `pytest.ini` or `setup.cfg`.
- **No phi on match:** a `case` capture's binding gets the subject with an Element edge for nested patterns. Captures in different `case`s merge into one binding per name.

## Decisions still waiting on Dev

None from this thread. One possible next question:

**Expose library declarations through `callees`?**
- (a) Yes, as unresolved edges carrying a declaration. My pick: it makes the venv work visible to codemods.
- (b) No, the call graph stays workspace-only.

## Resume

```bash
# Get the code
git clone --filter=blob:none https://github.com/codemod/codemod && cd codemod
git fetch origin claude/project-thread-34ufd6 && git checkout claude/project-thread-34ufd6
# or, offline:
git fetch /mnt/project-files/semantic-queries/python-semantic.bundle claude/project-thread-34ufd6
#   (that bundle needs 9be710c from codemod-local-api.bundle)

# Gate (watch disk: the target dir reaches ~16G; these flags keep it smaller)
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
cargo test -p language-flow -p language-javascript -p language-python -p semantic-factory -p language-core
cargo test -p codemod-sandbox semantic
cargo test -p codemod-workflow
cargo clippy -p language-python -p language-javascript -p language-core -p semantic-factory -p codemod-sandbox -p codemod-workflow --all-targets -- -D warnings
cargo fmt --all -- --check

# Fold into the main semantic branch, if not already done
git checkout local/semantic-queries
git cherry-pick 9be710c..claude/project-thread-34ufd6
```

## Where things live

- **Specs:**
  - `crates/language-python/tests/{types,modules,entry_points}.rs`
  - `crates/language-python/src/flow.rs` (unit tests at the bottom)
  - `crates/workflow/tests/semantic_python.rs`
  - `crates/workflow/tests/semantic_analyses.rs`
- **Code:**
  - `crates/language-python/src/{ty.rs,modules.rs,entry_points/,flow.rs,flow_host.rs,provider.rs}`
  - `crates/language-core/src/{modules.rs,provider.rs}` (`Import`, `SemanticProvider::imports`)
  - `crates/language-javascript/src/{accurate.rs,provider.rs}` (JS imports)
  - `crates/semantic-factory/src/{factory.rs,lazy.rs,config.rs}`
  - `crates/codemod-sandbox/src/ast_grep/{analysis.rs,sg_node.rs}`
  - `crates/cli/npm/types/modules/ast-grep.d.ts`
- **Bundle:** `/mnt/project-files/semantic-queries/python-semantic.bundle` (head `b90bbdb`, prereq `9be710c`)
- **Working notes:** `/mnt/project-files/.task-notes/cmsg_01TSPGaAriSnWz4JvYSbfq2RGXxYmy2EjCUMyqfsn7Zm9v/working-notes.md`
- **Measurement harness (scratch, not committed):** `measure.rs` in this session's scratchpad. It is likely gone; it is easy to rewrite against `RuffSemanticProvider::workspace_scope(root).with_types(..)`.
- **Demos:** `/mnt/project-files/semantic-queries/codemod-demos*.bundle` (dispatch-fastapi, shopfloor-django).
