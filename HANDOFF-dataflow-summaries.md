# Handoff: per-function dataflow summaries (cross-call dataflow)

Thread: "Build per-function dataflow summaries so data crosses calls" (codemod channel). Written Dec 2, 2026, when Dev asked every thread to stop and hand off.

## Goal

Make JSSG dataflow (`dataflow(lang).sources` / `uses`) follow values across function calls for JS/TS and Python:

- It must be precise, with no leaks between callers. A value that goes into `identity()` from one call comes back only at that call.
- It must be fast enough that crawls stay small.
- The engine owns lookups, and walking stays in user code.
- Specs follow the one-rule-per-`test()` style.
- It is measured against the xcall baselines and the 12 demos, ending in a recommendation on on-by-default versus a flag.

Dev picked shape **9b, on by default** (Dec 1). On naming, Dev said "make the reasonable choice".

## API as it stands (commit 751b044)

```ts
import { crawl, dataflow } from "codemod:ast-grep";
const { sources, uses, calls, returns } = dataflow("typescript"); // or "python", "tsx"

// sources/uses: one hop, stay in the function, use callee summaries.
uses.get(userArg);      // audit(user) where audit doesn't return/keep user -> edge has stop: true
sources.get(callExpr);  // first(1, user) where first returns its 1st param -> only `1`

// calls/returns: only the hops across calls, each edge has crossing: "into" | "out".
calls.get(arg);         // argument -> callee parameter; returned value -> call sites
returns.get(callExpr);  // call -> callee's returned values; parameter -> callers' arguments

// Crawled together, a value comes back only to the call it went in by:
await crawl([uses, calls], req.body);
await crawl([sources, returns], node);
```

The `interprocedural` option on `dataflow(lang, …)` is gone. The node-method option `interprocedural` in `sg_node.rs` (`flowsTo`/`flowsFrom`) is a different, older API and is left as it was.

## Done

Repo: codemod/codemod

| What | Branch | Commit | Link |
|---|---|---|---|
| Summaries engine + 9b on by default (the work to ship) | `dev/dataflow-summaries` | 1c27886 then 751b044 | https://github.com/codemod/codemod/tree/dev/dataflow-summaries |
| Handoff doc (separate commit, drop before merging) | `dev/dataflow-summaries` | on top of 751b044 | same branch, `HANDOFF-dataflow-summaries.md` |
| Measurement harness and the prototype/WIP history (not for merging) | `claude/project-thread-7p509k` | a4b5d19 | https://github.com/codemod/codemod/tree/claude/project-thread-7p509k |

There is no PR, because none was asked for. Base: `origin/engine/code-first` at 36821e8.

- **1c27886**:
  - Summaries per parameter: `returns` (reaches the result) and `stored` (kept beyond the call). They are computed lazily and transitively, and cached next to the callers table (`SummaryCache` in `CallerIndexSlot`).
  - Python handling: self/cls, keywords, `*args`/`**kwargs`.
  - JS handling: rest and spread.
  - Unknown callees carry everything.
- **751b044**:
  - `FlowOptions.call_steps` added in the engine.
  - Sandbox lookups `calls`/`returns`, with `crossing` on edges.
  - `sources`/`uses` always pass `acrossCalls: true`.
  - Summaries skip installed packages.
  - The callers table leaves out `node_modules`/`site-packages` files.
  - Docs (`docs/community/jssg/dataflow.mdx`, "Across calls" section) and types (`crates/cli/npm/types/modules/ast-grep.d.ts`) updated.
  - Specs updated.
- The commit was sent to the coordinator (Dec 1) to pass to the engine/2.1 thread, which combines `dev/dataflow-summaries` into `engine/2.1`.

### Results (Dec 1, final build)

- Tests:
  - `cargo test -p codemod-sandbox --test integration_tests semantic`: 79 passed in 0.7 s.
  - The language-flow, javascript, python and sandbox suites are green.
  - fmt and clippy `-D warnings` are clean.
- 12 demos (`demo-out/final3`, copied to `/mnt/project-files/semantic-queries/xcall-summaries/demos/final-9b`): all 12 diffs are byte-identical to the off baseline. Times:

  | Demo | Off | 9b final |
  |---|---|---|
  | i18n | 3.1 s | 2.0 s |
  | tenant-isolation | 9.9 s | 10.2 s |
  | relay n-plus-one | 2.2 s | 2.3 s |

  The other demos are about the same.
- Slowdowns found and fixed on the way:
  1. Summaries resolved targets inside installed packages. This slowed tenant-isolation to 18.9 s and relay to 5 s.
  2. The callers table parsed react-dom's minified bundle once `scheduler` got indexed. That took 61 s in `file_calls` and slowed i18n to 66 s.
- Corpus (Nov 26, earlier 9b build): Solid workspace uses→parameter crawl p95 was 28 nodes, the same as off. Lookups stayed under about 25 µs at p95.

## Not done

- The corpus measurement was not rerun on 751b044, because the harness is on the WIP branch and not ported. The Nov 26 9b numbers above are from an earlier build.
- There is no changelog line for 2.1 announcing `calls`/`returns` and summaries. Leave it to whoever owns the 2.1 changelog (engine/2.1 thread).
- Known gap: a keyword that goes into `**kwargs` and is then spread again with `**kwargs` lands on every keyword parameter (Python). In shape 9a this caused a wrong `mask_email(temperature)` edit. It doesn't show in 9b demos, but it is unfixed.
- The callers table now skips files under `node_modules`/`site-packages`/`dist-packages`. This is a behavior change: callers located inside a dependency are no longer reported. No test or demo depended on them. If anyone needs them, gate it instead.

## Decisions waiting on Dev

1. **Lookup names.** I picked `calls` (pairs with `uses`) and `returns` (pairs with `sources`) under "make the reasonable choice". Alternatives were `uses.across`/`sources.across`, or one `calls` lookup with crawl picking the direction. Rename in `analysis.rs` (`Builtin::Calls`/`Returns`, `name()`, `dataflow_rjs`), the d.ts, the docs and the two spec files.
2. **Skipping installed packages in the callers table.** I recommend keeping it.
3. **Whether to merge as two commits or squash** into the 2.1 semantic area commit.

## Resume

```bash
git clone https://github.com/codemod/codemod && cd codemod
git fetch origin dev/dataflow-summaries engine/code-first
git checkout -b dataflow-summaries origin/dev/dataflow-summaries
git log --oneline origin/engine/code-first..   # 1c27886, 751b044, handoff commit
git revert --no-edit HEAD   # or drop the HANDOFF commit before merging

# tests (sandbox semantic specs)
cargo test -p codemod-sandbox --test integration_tests semantic
cargo test -p language-flow -p language-javascript -p language-python
cargo fmt --all -- --check
cargo clippy -p language-core -p language-flow -p language-javascript -p language-python -p codemod-sandbox --all-targets -- -D warnings
```

Where the code lives:

- Engine: `crates/language-flow/src/summary.rs` (`one_hop`, `Summaries`, `SummaryCache`) and `crates/language-flow/src/query.rs` (`installed()`, `CallerIndex::build`, `call_sites_of`).
- Options: `crates/language-core/src/dataflow.rs` (`FlowOptions.across_calls`, `call_steps`, `FlowStep.stop`, `crossing`).
- Sandbox: `crates/codemod-sandbox/src/ast_grep/analysis.rs` (`Builtin::Calls`/`Returns`, `edges_crossing`, `crawl` crossing matching) and `sg_node.rs` (`callSteps` option).
- Specs: `crates/codemod-sandbox/tests/integration/semantic/fixtures/codemods/summaries_{ts,py}.js`, with fixtures under `fixtures/{typescript,python}/summaries/`.

To rerun the 12 demos:

1. Build the CLI with this engine. The demo build was `feat/deps-api` merged in, plus the 751b044 engine; see the bundle below, branch `local/summaries-demos`.
2. It needs `crates/cli/report-ui/dist/index.html` present. A placeholder file is enough.
3. Run:

```bash
cargo build --release -p codemod && cp target/release/codemod ~/bin/codemod-new
bash demo-tools/setup.sh                      # copies demos to /home/user/demos-run, installs, prisma generate
TIMEOUT=900 bash demo-tools/run-all-demos.sh ~/bin/codemod-new out/new
python3 demo-tools/cmp.py out/off out/new     # or cmp the .diff files
```

The demo scripts are in `/mnt/project-files/semantic-queries/xcall-summaries/demo-tools/`. The demo repos are in the `codemod-demos.bundle` below (branch `new-api-ports` holds the workflows ported to the lookups API).

## Artifacts

- `/mnt/project-files/handoff/bundles/dataflow-summaries-all.bundle` has these refs:
  - `local/dataflow-summaries` (751b044)
  - `local/dataflow-summaries-wip` (a4b5d19, harness)
  - `local/summaries-demos` (bca73c6, the demo CLI build: deps-api merge plus the final engine)
- `/mnt/project-files/handoff/bundles/codemod-demos.bundle`: the local demo repos (no GitHub remote), with branch `new-api-ports` f31e94f.
- `/mnt/project-files/semantic-queries/codemod-summaries.bundle`: origin/engine/code-first..751b044.
- `/mnt/project-files/semantic-queries/xcall-summaries/`:
  - corpus results (`*.txt`, `compare.txt`, `cmp.py`, `README.md`)
  - `measurement-harness.patch`
  - `0001-feat-dataflow-summaries-on-by-default-cross-call-hop.patch`
  - `demos/{off,on,9b,final-9b}`
  - `demo-tools/`
- `/mnt/project-files/semantic-queries/PLAN.md` (§10 is the summaries design).
- Working notes: `/mnt/project-files/.task-notes/cmsg_01TSPGaAriSnWz4JvYSbfq2R39ecjWKasmVk6ePjFYEJod/working-notes.md`.
