# Handoff: Codemod CLI 2.1 on one branch (engine/2.1)

Written 2026-12-02 ~19:00 UTC, when Dev asked every thread to stop and hand off. All work below is pushed.

## 1. Goal

All of 2.1 ships as one branch and one PR into `main` of `codemod/codemod`: the semantic lookups (JS/TS, Python, Rust),
function summaries, strict `commitEdits` with `codemod/ast-edit`, the cross-file `commitChanges()`, and every gap
Dev placed in 2.1 (candidates and ideas included). The `#2528` snapshot host stays out. Dev's scoping words:
"i want a single branch/pr for everything in 2.1", "dont pull in snapshot host yet".

## 2. What's done

### Repo `codemod/codemod`

| Branch | Head | What | State |
|---|---|---|---|
| `engine/2.1` | `4a972700` | 23 commits on `origin/main` | Pushed. Draft PR [#2533](https://github.com/codemod/codemod/pull/2533). CI all green on `4a972700` |
| `proposal/caller-walk` | `3feb741d` | `engine/2.1` + 1 prototype commit (caller walk + callback rules) | Pushed 2026-12-02 for the handoff. **Not for merge**: a proposal waiting on Dev's design answers. No PR |

Commits on `engine/2.1` (oldest first, all authored as Dev, no Claude attribution):

- `19861ed9` symbols, dataflow, callGraph, entryPoints, types lookups for JS/TS
- `e8b8bf34` Python; `c2e69de8` Rust (open source: no gating, docs and changelog say so)
- `2a31f81f` function summaries, cross-call hops in `calls`/`returns`; `27c86a1e` stale cached summary fix; `02f64088` yields/list pushes carry through calls
- `6ec6bec7`, `ae5f44bb`, `c1c80a60`, `319a45e8`, `ba18967c`, `e7234b83`, `58f7e071`, `f153bedf`, `11f4a5d3`: gap fixes, docs, types, CI fixes
- `cd31f5c8` strict `commitEdits` (syntax check every write, overlaps throw; escape hatches `{ check: false }`, `{ overlaps: "first-wins" }`) and experimental `codemod/ast-edit` (templates with `$X` holes + typed tree-sitter builders, list-aware insert/remove, comment adjacency, import helpers)
- `7525639a` `semanticAnalysis` removed from `forEachFile` (lookups always see the workspace; old option accepted, ignored, warns), crawl limit-and-throw (`maxSteps`, `maxDepth`), `typeOf` null on Unknown/Any (`{ partial: true }` gives raw)
- `74e2ddde`, `aee07512` CI and stable-API snapshot fixes
- `658b5f1a` + `da16626c` cross-file workspace commit, named `commitChanges()` (Dev's pick); `createFile`/`moveFile`/`deleteFile` constructors in `codemod/ast-edit`; all or nothing per commit; parallel callbacks merge under strict overlap rules
- `0701ef8d` perf: own-file writes skip the merge (fixed the 5k-file RSS guard, 1.25x back to ~1.0x)
- `4a972700` perf: process-wide parse cache (identical text only) + `prepare()` hint that opens a crawl level's files in one checker update. Prisma trace step 7.0 s to 2.6 s (release), identical results

### Demo workflows (no GitHub remote of their own)

- Local repo `/home/user/codemod-demos`, commit `487ddfe` "Port demo workflows to the 2.1 API" (authored as Dev), on top of `dcc83bd`.
- Pushed copy: `devagrawal09/dataflow-handoff`, branch `claude/project-thread-gu74fo`, folder `engine-2.1/` (bundle + patch).
- Result: all 12 demos run on `engine/2.1` and match the November results, except pydantic-v2's `pyproject.toml` edit (Python manifests not in `dependencies()` yet).
- Notable port: fix-n-plus-one's `hot_path` rule moved from the ignored `semanticAnalysis` option to `entryPoints("python", { rules })` in `lib/loops.ts` (4 hot loops again, was 2).

## 3. Not done (Dev's 2.1 order)

1. **Caller walk proposal**: waiting on design answers (section 4). Then build the agreed design on its own branch, compare again, and only merge into `engine/2.1` on Dev's yes.
2. `dependencies()` leftovers: `install()` (removed from `codemod/deps`; demos use `shell("pnpm install --lockfile-only --ignore-scripts")` for now), Python manifests (pyproject/requirements edits), uv/poetry/pip install, dirty tree for read-only steps. Source of the old work: demos-check commits `66a4055..29ef2e8` and #2527 items (see `/mnt/project-files/semantic-queries/` bundles).
3. Diagnostics type + ESLint/Ruff adapters (check/fix report).
4. T-54 semantic quality.
5. Workflow inspect gaps.
6. `languageServer` / `codemod/lsp` (also where ast-edit formatting goes: LSP formatting/rangeFormatting).
7. jssg gaps the framework models found (their `GAPS.md`): writing `import type`, `insertAfter` dropping the comma on a one-item list, `moveFile` not fixing imports. Offered as "Add gaps to 2.1"; no answer yet.
8. Before the PR leaves draft: rebase on latest `main`, changelog review, mark ready, Dev decides reviewers.

Also open from 2.0 (not this branch): YAML rename edge case (edit.rs), 8 should-fix items, #1426, changesets failure on `@jssg/utils`.

## 4. Decisions waiting on Dev (ask one at a time, with tradeoffs and examples)

**Q1 (asked, on the task card): when does the caller walk run?**
1. Always: every parameter-based call is walked, even when values or the checker already resolve it. Simplest; slowest.
2. **Only unresolved calls (my pick)**: after values fail, before models and the checker. Matches Dev's order "values, callers, models, checker last".
3. Only when asked: `callGraph(lang, { walkCallers: true })`. Cheapest default, but codemods miss calls unless authors know the flag.

Queued after Q1:
- **Q2** `callers()` table misses calls only the walk resolves (the walk is off while the table is built). Options: second pass after build / accept the gap and document it / build lazily per query. Pick: second pass, only for parameter-based call sites.
- **Q3** Language built-ins (Array/Promise methods, Python builtins like `map`, `sorted`): in the engine (they are the language, not a framework) vs a community package. Pick: engine, since Dev's rule "no models built into jssg" is about frameworks; ask.
- **Q4** Where rules are passed: `callGraph(lang, { callbacks })` / dataflow options per call vs one registry (`models([lodash(), react()])` once per workflow). Plus new rule kinds from GAPS.md: return-value rules (`useMemo`, `useNavigate`, `createLink`), "property `Component` is called", JSX props as a component's first parameter, loader params. Pick: one registry.
- **Q5** Entry-point parameter values declared as types (`{ module: "next/server", type: "NextRequest" }`) vs tags (`source:user-input`) vs both. Pick: both.

## 5. Caller-walk proposal (details)

Write-up: `engine-2.1/caller-walk-proposal.md` (also `/mnt/project-files/semantic-queries/caller-walk-proposal.md`).

- Hook: `origins()` in `crates/language-flow/src/query.rs` at a `Parameter` binding calls `parameter_origins()`, which goes `call_sites_of()` (callers table) then `origins(argument)`. Limits: `MAX_CALLER_DEPTH = 4`, a per-thread loop guard, more than 16 callers = entry point. Off while the callers table is built (`BUILDING_CALLERS`). Python `self` offset as in `summary.rs` `landing`.
- Callback rules: `crates/language-flow/src/callback_rules.rs`, JSON-shaped, loaded from env `CODEMOD_CALLBACK_RULES` (a stand-in for the workflow API). Shape: `{ module?, exports[], methods[], callback: N, params: [ {argument: M} | {element: M} | "receiver" | "receiverElement" | null ] }`. Named callbacks work (`jobs.forEach(runJob)`).
- Env switches: `CODEMOD_CALLER_WALK=0` turns the walk off.
- Results (debug build, deps installed):
  - Every function's callees in 7 code bases: +10 calls, 0 lost. The gains are aiforge `sort.ts` `fn(item)` (+2) and shopfloor `perf.py` decorator `func(*args)` resolving to 4 decorated functions (+8). Rules add +0 on the demos.
  - Synthetic repo (`tools/synth`): the walk resolves `repo.create` to 2 classes and `fn(item)`; the rules resolve `job.run()` in named and inline lodash/Array callbacks, 3 calls the engine misses today.
  - All 12 demos give identical output with the walk off and on.
  - Debug timings: Prisma trace 6.8 to 8.4 s; tenant-isolation 7.0 to 10.1 s; pii-data-map 7.0 to 8.8 s. Likely cause is building the callers table up front; option 2 of Q1 would cut it.
- Typed-only calls the checker finds today and the engine doesn't:
  - canvas `CommandPalette` `cmd.run()` needs `useMemo`/`filter` result rules plus spread
  - relay Nest DI constructor parameter
  - Python comprehensions over registries
  - acme search generics

## 6. Resume

```bash
git clone https://github.com/codemod/codemod && cd codemod
git fetch origin engine/2.1 proposal/caller-walk
git worktree add ../e21 engine/2.1
git worktree add ../cw proposal/caller-walk

# disk-light build (the cloud box had ~3 GB free)
export CARGO_TARGET_DIR=$PWD/target CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
# TS 7 checker for typed tests/demos
npm i --prefix /tmp/ts7 typescript@7.0.2
export CODEMOD_TS_API=/tmp/ts7/node_modules/@typescript/typescript-linux-x64/lib/tsc

# gates (run for touched crates)
cargo fmt --all -- --check
cargo clippy -p language-flow -p language-javascript -p codemod-sandbox -p workflow -- -D warnings
cargo test -p language-flow -p workflow -p codemod-sandbox
cargo check --workspace
pnpm install && pnpm typecheck && pnpm exec oxfmt --check   # pnpm exec, not npx (different oxfmt)

# demos
git clone -b claude/project-thread-gu74fo https://github.com/devagrawal09/dataflow-handoff
git clone dataflow-handoff/engine-2.1/bundles/codemod-demos-2.1.bundle codemod-demos
# run copies with deps: pnpm i --frozen-lockfile (canvas-ui, relay-api, aiforge/web, acme-saas);
# uv sync --frozen (dispatch-fastapi, shopfloor-django, aiforge/api)
bash dataflow-handoff/engine-2.1/tools/run-all-demos.sh target/debug/codemod out/   # edit SRC/RUN paths at the top
bash dataflow-handoff/engine-2.1/tools/prisma.sh target/debug/codemod out/prisma    # Prisma trace timing
```

Commits: author and committer `Dev Agrawal <devagrawal09@gmail.com>`, no Claude attribution. Push `engine/2.1`
freely; nothing to `main`; no PR, GitHub comment or Linear change without Dev's yes.

## 7. Known issues and gaps

- pydantic-v2 demo: no `pyproject.toml` edit (Python manifests, deps leftover).
- `commitChanges()` and the template line mapping run in the CLI's QuickJS host only; the hosted Node path throws. Template errors inside `forEachFile` callbacks point at generated `__cb_*.js`, not the workflow line (needs a source map via `oxc_sourcemap`).
- Two `file.rename` calls to one path fail the whole step (documented); `commitChanges` move clashes fail both callbacks.
- Local-only test failures, not in CI: `codemod-agents` background-process test and `codemod-mcp` `timed_out_package_script_kills_descendant_processes` (the container's PID 1 doesn't reap zombies).
- CI runners `hetzner-server-0/2` sometimes run out of disk (linker bus error, no logs). A rerun on another runner passed. Consider `debug = 0` for the rust-test job.
- The callers table doesn't include walk-gained calls (Q2).
- Caller walk costs about 25% on the Prisma trace in debug builds (not measured in release).

## 8. Where everything is

- `/mnt/project-files/handoff/engine-2.1/` (mirrored in `devagrawal09/dataflow-handoff` @ `claude/project-thread-gu74fo`, folder `engine-2.1/`):
  - `HANDOFF.md`: this doc
  - `caller-walk-proposal.md`, `caller-walk-prototype.patch`
  - `demos-port-2.1.patch`: the demo port as one commit
  - `bundles/codemod-demos-2.1.bundle`: the demos repo, both commits
  - `bundles/proposal-caller-walk.bundle`
  - `bundles/engine-2.1-backup-refs.bundle`: pre-rebase states `work/combine`, `e21-before-main`, `e21-pre9b-squash`; superseded by `engine/2.1`, kept just in case
  - `tools/`:
    - probe workflows (`probe/untyped.ts`, `probe/typed.ts`, `probe/run.sh`)
    - `synth/` test repo
    - `rules-*.json` callback rules
    - `run-all-demos.sh`, `demo-summary.py`, `prisma.sh`
    - `norm.py` (normalizes jsonl for diffing), `rss.py`
    - `instrument.patch` and `measure.patch` (timing instrumentation, not for merge)
  - `results/comparison-results.tar.gz`: probe edge lists, demo outputs (deps, walk off, walk + rules)
- `/mnt/project-files/semantic-queries/`: PLAN.md, earlier bundles, `demo-results-new-api.md` (November baseline)
- `/mnt/project-files/engine-2.1/`: `engine-2.1-wip.bundle` (Dec 1 WIP), `summaries-gap-fixes.patch`
- Working notes, the full chronological log: `/mnt/project-files/.task-notes/cmsg_01TSPGaAriSnWz4JvYSbfq2RJJcEcRx5vVq97xG34AFwbn/working-notes.md`
