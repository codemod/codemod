# Framework pass profile A: timeout repos 1-5

Status: done (Dec 13). Short version: in all four slow repos one bundle file spends the whole 20 minutes in the Express 5 model, resolving the same calls and names again and again, and each lookup on a big file also costs 100x more in the engine than it should. Read-only work: no engine or model code was changed, nothing pushed.
Companion: FRAMEWORK-PROFILE-B.md (repos 6-10 and hyperframes) finds the same causes; its words and mine mean the same things.

## Words used here

- **Framework pass**: pqc-audit 2.0.1 step `3-pre · Framework entry points and Koa middleware context flow`. For every JS/TS file (tests excluded) it builds an Express model (Express 5 when the repo declares no `express` dependency, which is the case for all four slow repos here), a Hono model and a Next model, calls `entryPoints(root)` on each, then runs Koa `chains(root)` and `contextReads`. The models are in github.com/devagrawal09/codemod-models (`packages/express/5`, `hono/4`, `next/16`, `koa/3`).
- **Heavy call**: a call from model code into the engine that does real work: `findAll`, `find`, `matches`, `inside`, `has`, `precedes`, `follows` on a node, or `get` on a semantic lookup (`symbols(lang).definition.get(node)`, `.imports.get(program)`, `.importers.get(program)`). The lookups share one `get`, so they show up as `sym.get`.
- **Definition lookup**: `symbols(lang).definition.get(node)`, "where is this name declared?". In the models it is always reached through `definitionOf` (express/5 `bindings.ts:152`).
- **Exact repeat**: the same heavy call asked again in the same file with the same receiver node and the same rule (or the same looked-up node). It returns what the first call already returned.
- **Call site**: the model functions on the JS stack above a heavy call, as `file:line`.
- **Bundle**: a built or minified JS file checked into a repo (a Yarn release `.cjs`, a `*.min.js`, a Vite asset). Every slow file in repos 1-5 is one.
- **Counted run / uncounted run**: a counted run has the counters below installed; an uncounted run has only a per-file clock.

## How it was measured

- Engine: release build of codemod at dev/2.2.2-integration **06c07e503**. a7707a53c (dev/2.2.2-timeout-triage) only adds TIMEOUTS.md over it, so the engine is the same.
- Models: codemod-models main, pqc-audit 2.0.1 (a1f98378), run from source, not the registry.
- Repos at the TIMEOUTS.md pins: migrate 2cfadbb, typora_plugin c5cbd65, lossless-cut 717376c, strix 0ac7e0e, freenet-core 9fcc373.
- Machine: 4 vCPU, 15 GiB. Steal 0.1-0.3% in every run; load before and after each run is in `framework-profile-a/results/*.time.txt` and the run folders. One run per repo, **capped at 20 minutes** (`timeout 1200`); rc 124 means the cap stopped it.
- Workflow: pqc-audit's own workflow, stopped right after 3-pre (`harness/prof-workflow.diff`). Steps 1 and 2 run as normal.
- Counters (`harness/prof.ts`, local only): wrap the node and lookup prototypes from JS, time **only the native call** with `Date.now()`, take the JS stack (4 frames) for the call site, and key exact repeats. The stack capture is outside the timed region, so per-site milliseconds are engine time, not counter time. Counts are exact. Calls under 1 ms round down, so small-file sites read low.
- Deep stacks (`harness/prof-deep.ts`, 16 frames): one 300 s counted run each on the Yarn bundle alone and the Marp bundle alone, to find which top-level function drives the repeats. These two ran beside the strix counted run, so their seconds are not comparable; only their shares are used.
- Uncounted runs (`harness/prof-light.ts`): the same workflow with only a per-file clock, one per slow repo, to give real seconds. See "Real seconds" below.

Files: `/mnt/project-files/perf-research/framework-profile-a/` (`harness/`, `results/<repo>.txt` with the per-site and per-file tables, `results/<repo>.time.txt`, `results/deep/`, `results/light/`).

## Per repo

| Repo | 3-pre in TIMEOUTS.md | Uncounted run here | Counted run here | Slow file | Where its time went |
|---|---|---|---|---|---|
| migrate (99 files) | 1,197 s | **capped at 1,202 s**; 39 of 40 files done in 0.2 s; CPU 1,196 s; RSS 550 MB | capped at 1,201 s; CPU 1,201 s; RSS 601 MB | `.yarn/releases/yarn-4.18.0.cjs` (3.8 MB), unfinished in both | `assignedValue` findAll 70%, `definitionOf` 27% |
| typora_plugin (386 files, 196 JS) | 1,197 s | **capped at 1,201 s**; 195 of 196 done; `marp-core.min.js` 237 s; CPU 1,553 s; RSS 815 MB | capped; `marp-core.min.js` 251 s; CPU 1,610 s; RSS 866 MB | `plugin/echarts/echarts.min.js` (1.1 MB) unfinished in both, plus five more bundles at 24-237 s each | `definitionOf` 63%, `assignedValue` findAll 17% |
| lossless-cut (394 files, 196 JS) | ~1,195 s | **capped at 1,200 s**; 195 of 196 done in 3.1 s; CPU 1,208 s; RSS 628 MB (the engine microbenchmark ran beside it for a few minutes) | capped at 1,201 s; CPU 1,223 s; RSS 613 MB | the same `yarn-4.18.0.cjs` as migrate (same SHA-256), unfinished | `assignedValue` findAll 73%, `definitionOf` 22% |
| strix (571 files, 68 JS) | 1,093 s | **813 s**, finished; the asset took 807 s; CPU 826 s; RSS 208 MB | 1,013 s, finished; the asset 1,005 s; CPU 1,027 s; RSS 242 MB | `strix/interface/viewer/static/assets/index-N7_-0tFr.js` (1 MB) | `definitionOf` 70%, `assignedValue` findAll 4% |
| freenet-core (1,191 files, 13 JS) | 0.23 s | not needed | 0.2 s of callbacks | none | nothing to fix here; its timeout is in the Rust steps |

**Real seconds.** The uncounted runs show the counters change little on these files: the bundles stall in both, marp takes 237 s against 251 s, and the strix asset 807 s against 1,005 s (1.25x). On small files the counters do inflate time a lot (migrate's 39 small files: 0.2 s uncounted, about 4 s counted; lossless-cut's 195: 3.1 s against about 20 s), as profile B saw on claudexor. That is why the counted seconds below are used only as shares, and the per-file seconds above come from the uncounted runs.

Hono, Next and Koa together took under 2 s per repo. All of the time is in the Express 5 model, on bundles.

## Ranked repeats

All shares are of timed engine time in the counted run, summed over the repo's files.

### 1. `callSitesOf` resolves every call in the file again for each function (package, Express 5)

This is the root that the next three items hang from. With 16-frame stacks, **95% of the engine time on the Yarn bundle and 95% on the Marp bundle** is under `callSitesOf` (express/5 `app.ts:265`), reached from `passedApp` (`app.ts:282`) ← `computeReceiver` ← `receiverOf`.

```ts
// express/5/src/app.ts:265 today: memoized per function, but each function
// walks every call in the file (and in its importers) and resolves each callee
function callSitesOf(fn) {
  for (const program of [fn.getRoot().root(), ...importers])
    for (const call of program.findAll({ rule: { kind: "call_expression" } })) {  // app.ts:271
      const target = calleeFunction(call.field("function"));                      // app.ts:272 -> resolveValue -> valueOf -> definitionOf / assignedValue
      if (target && keyOf(target) === key) out.push(call);
    }
}
```

`passedApp` asks "which app does this parameter receive?" for each function whose parameter is used like an app (`x.get(...)`, `x.use(...)`), so in a bundle it is asked for many functions. Each one resolves the callee of every call in the file again:

| File | calls in the file | `callSitesOf` walks (functions) | callee resolutions asked | distinct calls |
|---|---|---|---|---|
| yarn-4.18.0.cjs (migrate, lossless-cut), 20 min | 45,858 | 3-4 started, none finished | up to ~180,000 | 45,858 |
| echarts.min.js (typora), 20 min | 11,405 | 75 | up to ~855,000 | 11,405 |
| marp-core.min.js (typora) | 8,918 | 16 | ~143,000 | 8,918 |

Under `callSitesOf`, the work lands in the next three items. `calleeFunction` (app.ts:251) is on the stack for 27% (lossless-cut), 29% (migrate), 60% (typora) and 60% (strix) of engine time even with 4-frame stacks, which hide deeper callers.

Shape of a fix (same as profile B's): resolve each call once per program and group by target.

```ts
const callsByTarget = memoByProgram((program) => {
  const m = new Map<string, SgNode[]>();
  for (const call of program.findAll({ rule: { kind: "call_expression" } })) {
    const t = calleeFunction(call.field("function"));
    if (t) push(m, keyOf(t), call);
  }
  return m;
});
const callSitesOf = (fn) => programsOf(fn).flatMap((p) => callsByTarget(p).get(keyOf(fn)) ?? []);
```

This turns functions x calls into calls. It is not enough alone on the Yarn bundle: in 20 minutes not one `callSitesOf` call finished its pass over 45,858 calls, because each callee resolution there pays items 2 and 3 (a definition lookup at 1.9 ms, an `assignedValue` walk at 100-150 ms). Items 2-4 have to go with it.

### 2. `definitionOf` asked again for the same node (package; engine could answer once)

| Repo | calls | repeat share of its time | share of repo time | ms per lookup, bundle vs small file |
|---|---|---|---|---|
| strix | 1,378,632 | 99% | **70%** | 0.50 vs 0.02 |
| typora_plugin | 1,698,599 | 96% | **63%** | 0.64 (echarts), 0.85 (marp) vs 0.04 |
| migrate | 201,202 | 79% | 27% | 1.64 vs 0.03 |
| lossless-cut | 163,989 | 73% | 22% | same bundle as migrate |

Call site: `definitionOf` (express/5 `bindings.ts:152`) ← `valueOf` (`values.ts:148`) ← `resolveValue` (`values.ts:249`, `284`) ← `calleeFunction` (`app.ts:251`) ← `callSitesOf` (`app.ts:272`). Also ← `resolveValue` (`values.ts:259`) and ← `assignedValue` (`values.ts:322`). `definitionOf`, `valueOf` and `resolveValue` have no memo, so the same identifier is resolved again from every path. A memo of `valueOf(node)` by `node.key()` within the file covers it on the package side.

Why a lookup costs more on a bigger file (engine, `crates/language-javascript/src/accurate.rs`): each `get_definition` call does

```rust
// accurate.rs:756, process_file: every lookup
self.type_texts.set(&canonical, content);          // FileTexts::set: new Arc<str> copy of the whole file, global write lock, two map inserts
// accurate.rs:771, process_file_with
self.cache.content_matches(&canonical, content)    // whole-file string compare
// accurate.rs:816
file_symbols.references.iter().find(|r| covers(r, range)) // linear scan of every reference
// accurate.rs:826, building the answer
DefinitionResult::new(loc, content.to_string(), ..) // another whole-file copy
```

and the provider reads the file through `snapshot.get_or_read` (`provider.rs:207`) after `ConfinedProvider::contains` (`core/src/confined_semantic.rs:90`). Then `definition_value` (`codemod-sandbox/src/ast_grep/sg_node.rs:3057`) finds the node by range and walks it for the name. Profile B's gdb samples on cypress land in the same three places (`FileTexts::set`, `content_matches`, the snapshot compare) plus `find_node_at_range`.

Measured directly (`harness/micro-workflow.ts`: one identifier looked up 500 times in a row after the file is indexed, so every call is an exact repeat; one run per file, during the lossless-cut uncounted run, so 1 of 4 cores was busy):

| File | size | ms per definition lookup | ms per root `findAll` (assignment with regex) | ms per root `findAll` (call_expression) |
|---|---|---|---|---|
| migration.ts | 20 KB | 0.018 | 0.3 | 0.3 |
| util.ts | 23 KB | 0.020 | 0.7 | 0.7 |
| strix asset | 0.98 MB | 0.50 | 49 | 59 |
| echarts.min.js | 1.1 MB | 0.73 | 67 | 82 |
| marp-core.min.js | 2.4 MB | 0.91 | 69 | 78 |
| yarn-4.18.0.cjs | 3.8 MB | **1.92** | 155 | 176 |

A repeated lookup of the same name costs about 0.5 ms per MB of file, about 100x more on the Yarn bundle than on a 20 KB file, though the answer is already known. 25 gdb stack samples during the Yarn lookups (`results/engine/s*.txt`):

| Samples | Where | What it does |
|---|---|---|
| 6 | `memcmp` in `SymbolCache::content_matches` (cache.rs:231) < `process_file_with` | compares the whole file to the cached text |
| 6 | `memcmp` in `edited_in_this_step` < `find_definition` (codemod-sandbox) | compares the whole snapshot to the parsed source |
| 4 | `memcpy` in `get_definition` (accurate.rs:826) | copies the whole file into `DefinitionResult.content` |
| 3 | `memcpy` in `FileTexts::set` (ts_api.rs:109) < `process_file` | copies the whole file into a new `Arc<str>` |
| 2 | `find_node_at_range` (sg_node.rs) | walks siblings one by one to turn the answer's range back into a node |
| 2 | `get_definition` itself | the linear reference scan |
| 2 | other (`find_definition`, `realpath`) | |

19 of 25 samples (76%) are whole-file copies and compares that only confirm the text hasn't changed. The root `findAll` is a full tree walk and scales with size as it should; the waste there is that the models ask it again (item 3).

### 3. `assignedValue` walks the whole scope again for the same variable (package)

| Repo | calls | repeat share of its time | share of repo time | ms per call on the bundle |
|---|---|---|---|---|
| lossless-cut | 5,818 | 95% | **73%** | ~150 |
| migrate | 7,808 | 96% | **70%** | ~106 |
| typora_plugin | 17,516 | 99% | 17% | ~27 (echarts) |
| strix | 8,982 | 99% | 4% | ~4 |

Call site: `scope.findAll({ assignment_expression, has: { field: "left", kind: "identifier", regex: "^name$" } })` at express/5 `values.ts:321`, from `valueOf` (`values.ts:155`) when a variable is declared with no value (`let e;`, common in bundles). The "scope" is the nearest `statement_block` or `program`, which in a bundle is the whole module wrapper. It is not memoized, so the same variable re-walks the same scope every time it is resolved, and each distinct name walks the scope again.

```ts
// one walk per scope instead of one per name per resolution
const assignmentsIn = memoByNode((scope) => group(scope.findAll({ rule: { kind: "assignment_expression", has: { field: "left", kind: "identifier" } } }), (a) => a.field("left")!.text()));
const assigned = assignmentsIn(scope).get(name.text()) ?? [];
```

Engine side, the same call recompiles its rule each time: `findAll` deserializes and compiles the matcher (`convert_matcher`) on every call, so a regex like `^e$` is compiled 5,818 times on lossless-cut. Small next to the walk itself.

### 4. `moduleOf` reads the same program's imports again (package)

lossless-cut: 4,284 `imports.get` calls from `moduleOf` (express/5 `values.ts:10`), 77% repeats, 1.1% of time. Under 0.2% elsewhere in repos 1-5. Profile B has it at 50% on claudexor; here it is minor.

### Not costs in repos 1-5

- `findApps`, `bindingTable` (`bindings.ts:88`, `108`), `appCalls` (`app.ts:422`), `exportedValue` (`values.ts:63`): one walk per file each, under 0.1% together.
- Hono `importTable`/`findApiCalls`, Next `findServerActions`, Koa `chains`: under 2 s per repo together.
- One pass per framework vs one pass per file: the separate root walks per framework cost under 0.5% here. Merging them is cleaner but won't move these timeouts; the repeats inside Express are the cost.
- freenet-core: 3-pre takes 0.2 s (13 JS files). Its timeout is in the Rust steps.

## What would fix these timeouts, in order

1. Package: group calls by resolved target once per program (item 1). Removes the functions x calls factor.
2. Package: memo `valueOf`/`resolveValue` per node key and `assignedValue` per scope (items 2, 3). Removes the 73-99% repeats.
3. Engine: make a definition lookup cost the same on a 4 MB file as on a 20 KB file: skip `FileTexts::set` and the whole-file compare when the text is the one already indexed (pointer or hash check), don't copy the file into `DefinitionResult`, and find the reference by binary search. Each lookup on the Yarn bundle would drop from 1.9 ms toward the 0.02 ms of a small file.
4. Engine, optional: answer the same `definition.get(node)` once per file (a memo keyed by node range in the sandbox), so models that don't memoize don't pay.

1 and 2 without 3 still leave a single pass over the Yarn bundle at minutes; 3 without 1 and 2 still leaves millions of lookups. TIMEOUTS.md's 126.5 min for the framework pass is these bundles.
