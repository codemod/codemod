# Framework pass profile B: timeout repos 6-10 and hyperframes

Status: done (Dec 13). Six repos profiled with counters, four re-run without counters.
Owner: framework profile B thread. Read-only work: no engine or model code was changed, nothing pushed.

## Words used here

- **Framework pass**: pqc-audit 2.0.1 step `3-pre · Framework entry points and Koa middleware context flow`. For every JS/TS file (tests excluded) it builds the Express 4 or 5 model (by the declared version), the Hono model and the Next model, calls `entryPoints(root)` on each, then runs Koa `chains(root)` and `contextReads`. The model code lives in github.com/devagrawal09/codemod-models (`packages/express/4`, `express/5`, `hono/4`, `next/16`, `koa/3`).
- **Heavy call**: a call from model code into the engine that does real work: `findAll`, `find`, `matches`, `inside`, `has` on a node, or `Lookup.get` on a semantic lookup (`symbols(lang).definition.get(node)`, `.imports.get(program)`, `.importers.get(program)`).
- **Light call**: `field`, `text`, `ancestors`, `children`, `parent`. Counted, not timed per call.
- **Exact repeat**: the same heavy call asked again in the same file with the same arguments: same method, same matcher and same receiver node for searches; the same looked-up node for `Lookup.get`. A repeat returns the answer the first call already had.
- **Call site**: the four model functions on the JS stack above the heavy call, `file:line:col`.
- **Inclusive time**: time of heavy calls made while a function is anywhere on the stack.

## How it was measured

- Engine: release build of codemod at dev/2.2.2-integration **06c07e503**. a7707a53c (dev/2.2.2-timeout-triage) adds only TIMEOUTS.md over 06c07e503, so results apply to both.
- Models: codemod-models main (pqc-audit 2.0.1, models unchanged since Dec 7).
- Machine: 4 vCPU Linux, 15 GiB; load and steal recorded per run in `framework-profile-b/results/<repo>/load.txt`. No other heavy job ran during a profile run.
- Instrumentation (local only, never committed): `harness/prof.ts` wraps the SgNode and Lookup prototypes from JS inside the workflow, times each heavy call, takes the call stack, and keys exact repeats. `harness/workflow-prof.ts` is pqc-audit's workflow with step 2 skipped (a syntax scan, no semantic state), the counters installed per file in 3-pre, and a stop right after 3-pre. One run per repo, capped at **20 minutes** (`timeout 1200`). Files still running at the cap report a partial record.
- Engine-side sampling: 10 `gdb` stack samples of the running process while the cypress Yarn runtime file was stuck.
- **The counters are expensive; read times as shares, not real cost.** On claudexor the real workflow (`harness/workflow-base.ts`: pqc-audit 2.0.1 unchanged, stopped after 3-pre) runs 3-pre in **7.4 s** (step 1 3.3 s, step 2 54.7 s; run 65.6 s wall, 236 s CPU, 0.85 GB). With the counters 3-pre took 83.4 s. Counts (calls, distinct, repeats) are exact; seconds below are inflated about 11x on claudexor. TIMEOUTS.md has claudexor 3-pre at 529 s on the Mac with A0 timers on, so A0's own cost there may be most of that number.
- The cypress Yarn file stall is not a counter artefact: the gdb samples were 9 of 10 in engine code (item 1).

Files: `/mnt/project-files/perf-research/framework-profile-b/` (`harness/` scripts, `results/<repo>/SUMMARY.md`, `time.txt`, `load.txt`, `results/cypress/gdb/`).

## Per repo

| Repo (commit) | 3-pre here (wall) | CPU user+sys | Peak RSS | Files | Where the time went |
|---|---|---|---|---|---|
| free-claude-code (c75de5ae) | 0.54 s | | | 9 | nothing to fix |
| rustfs (35718...) | 0.40 s | | | few | nothing to fix |
| claudexor (2d782c92) | 84 s (529 s in TIMEOUTS.md) | 274 s | 1.36 GB | 1,695 | Express 5: 98% of summed per-file time |
| cypress (a0564a38) | 1,200 s, **capped** | 1,270 s | 1.20 GB | 3,634 (1 unfinished) | Yarn runtime `yarn-3.2.0.cjs` (2.17 MB): 1,140 s, unfinished; Express 4 |
| django-modern-rest (264b663e) | stopped at 16 min (machine paused by the usage limit; 20-min cap not reached) | | | 13 (3 unfinished) | 4 minified bundles in `dmr/static/`: `scalar.min.js` 3.95 MB, `web-components.min.js` 2.09 MB, `swagger-ui-bundle.js` 1.53 MB unfinished after 960 s each; `redoc.standalone.js` 939 KB 218 s. Express 5 |
| hyperframes (f5ab8f2a) | 1,202 s, **capped** | 4,688 s | 5.51 GB | 3,184 (2 unfinished) | `frost.js` 1.6 MB unfinished after 600 s; 20 copies of `registry/blocks/*/lib/shaders.iife.js` (1.44 MB) at ~155-160 s each; `packages/engine/src/utils/ffprobe.ts` (68 KB, real code) 201 s. Express 5 |

## Uncounted runs (the real workflow, no counters)

`harness/workflow-base.ts`: pqc-audit 2.0.1 unchanged except a `return` right after 3-pre. One run each, 20-min cap.

| Repo | step 1 | step 2 | 3-pre | run wall / CPU / peak RSS | vs counted 3-pre |
|---|---|---|---|---|---|
| claudexor | 3.3 s | 54.7 s | **7.4 s** | 65.6 s / 236 s / 0.85 GB | 83.4 s counted: counters 11x on small files |
| cypress | 2.4 s | 31.9 s | **>1,166 s, capped** (3,600 of 3,634 files in 9 s, then stuck) | 1,200 s / 1,304 s / 1.16 GB | same stall |
| hyperframes | 0.4 s | 72.8 s | **1,128.5 s** | 1,202 s / 4,675 s / 5.55 GB | counted run capped with 2 files left: counters under ~10% |
| django-modern-rest | 0.3 s | 5.2 s | **>1,197 s, capped** | 1,203 s / 3,910 s / 1.26 GB | same stall (4 bundles) |

Why the overhead differs: on big files the time is inside the engine's per-lookup whole-file work (item 1), which the counters don't slow; on small files it is in the JS calls the counters wrap. So the seconds in the tables below are close to real for cypress, hyperframes and django-modern-rest, and only the counts should be trusted for claudexor.

## Ranked repeats

### 1. Whole-file copy and compare on every definition lookup (engine)

Each `symbols(lang).definition.get(node)` on a JS/TS file does about three full passes over the file's text before it answers. On small files it is about 0.075 ms per lookup (claudexor average). On the 2.17 MB Yarn runtime it is about **1 ms per lookup**: 146,845 lookups took 149 s of the first 180 s on that file.

gdb, 10 samples on the stuck cypress file, 9 of them in `Lookup.get` → `definition`:

| Samples | Frame | What it does |
|---|---|---|
| 4 | `language_javascript::ts_api::FileTexts::set` (ts_api.rs:109), from `AccurateAnalyzer::process_file` (accurate.rs:756) | allocates a new `Arc<str>` copy of the whole text each call |
| 3 | `SymbolCache::content_matches` (cache.rs:231), from `process_file_with` (accurate.rs:772) | memcmp of the whole text to see that the file is already indexed |
| 2 | `SgRootInner::snapshot_mismatch` (codemod-sandbox sg_node.rs:714), from `find_definition` | memcmp of snapshot against the parsed source ("edited in this step?") |
| 1 | `SgNodeRjs::is` | model code |

Uncounted cypress (the real workflow, no counters), 12 more gdb samples while 3-pre was stuck (`results/base-cypress/gdb/`): 6 whole-file copy or malloc in `get_definition` / `FileTexts::set`, 1 `edited_in_this_step` memcmp, **3 in `find_node_at_range`** (codemod-sandbox sg_node.rs:1087, called from `definition_value`), 2 in `findAll`. `find_node_at_range` turns the answer's byte range back into a node by scanning children one by one at every level; minified bundles have nodes with thousands of children. tree-sitter's `descendant_for_byte_range` does this directly. The diffusers profile found the same range-to-node scan on the Python side.

After those, `AccurateAnalyzer::get_definition` (accurate.rs:816) finds the reference at the range with a linear `references.iter().find(...)`, which is also proportional to file size.

```rust
// today, every definition.get on a 2 MB file:
self.type_texts.set(&canonical, content);          // copy 2 MB
if self.cache.content_matches(&canonical, content) // compare 2 MB
if *snapshot == *document_source(&self.grep)       // compare 2 MB
file_symbols.references.iter().find(|r| covers(r, range)) // scan all references

// shape of a fix: equality by pointer or hash first, set only when new,
// references sorted by start so the lookup is a binary search
Arc::ptr_eq(&cached, &content) || cached_hash == content_hash
```

Answers do not change: these are checks that the text is the same, and they are almost always true.

### 2. `definitionOf` asked again for the same node (package, or engine memo)

| Repo | Lookup.get calls | distinct nodes | repeats | repeat time | most for one node |
|---|---|---|---|---|---|
| claudexor | 1,138,051 | 249,789 | 888,262 (78%) | ~145 s of 166 s | 6,732 |
| cypress | 1,588,203 | 117,308 | 1,470,895 (93%) | ~959 s of 988 s | 8,791 |
| django-modern-rest (16 min) | 2,899,631 | 109,308 | 2,790,323 (96%) | ~1,792 s of 1,921 s | 4,345 |
| hyperframes | 6,570,192 | 901,861 | 5,668,331 (86%) | ~2,831 s of 3,261 s | 110,400 |

Top call sites (all in express/4 and express/5, same line numbers in both majors give or take 4 lines):

| Rank | Time | Calls | Site |
|---|---|---|---|
| cypress 1 | 336 s (32% of heavy) | 499,804 | `definitionOf` (bindings.ts:152) < `valueOf` (values.ts:148) < `resolveValue` (values.ts:249) < `resolveValue` (values.ts:284) |
| cypress 2 | 287 s (28%) | 446,099 | `definitionOf` < `resolveValue` (values.ts:259) < `calleeFunction` (app.ts:255) < `callSitesOf` (app.ts:276) |
| cypress 3 | 259 s (25%) | 444,817 | `definitionOf` < `valueOf` (values.ts:148) < `resolveValue` (values.ts:249) < `calleeFunction` (app.ts:255) |
| claudexor 2 | 26.5 s (15%) | 354,620 | `definitionOf` < `valueOf` < `resolveValue` < `calleeFunction` (express/5 app.ts:251) |
| claudexor 3 | 12.4 s | 246,409 | `definitionOf` < `valueOf` < `resolveValue` < `resolveValue` (values.ts:284) |
| claudexor 4 | 11.8 s | 189,568 | `definitionOf` < `resolveValue` (values.ts:259) < `calleeFunction` < `callSitesOf` (app.ts:272) |

Why it repeats: `callSitesOf(fn)` (app.ts:262-279) is memoized per function, but each new function walks **every call in its file and in every importer** and resolves each callee again:

```ts
// express/4/src/app.ts, today: O(functions with an app parameter x calls in file)
function callSitesOf(fn) {
  for (const program of [fn.getRoot().root(), ...importers])
    for (const call of program.findAll({ rule: { kind: "call_expression" } })) {
      const target = calleeFunction(call.field("function")); // resolveValue -> valueOf -> definitionOf
      if (target && keyOf(target) === keyOf(fn)) out.push(call);
    }
}

// one pass per program: resolve each call once, group by target
const callsByTarget = memoByProgram((program) => {
  const m = new Map<string, SgNode[]>();
  for (const call of program.findAll({ rule: { kind: "call_expression" } })) {
    const t = calleeFunction(call.field("function"));
    if (t) push(m, keyOf(t), call);
  }
  return m;
});
const callSitesOf = (fn) => [fn.getRoot().root(), ...importers].flatMap((p) => callsByTarget(p).get(keyOf(fn)) ?? []);
```

In cypress `callSitesOf` ran 1,209 times and its `findAll call_expression` returned 1,329,471 calls in total, each then resolved. `valueOf` and `resolveValue` have no memo either, so the same identifier is resolved again from `calleeFunction`, `computeReceiver` and nested `resolveValue`. A memo of `valueOf(node)` by `keyOf(node)` within a step covers the rest.

### 3. `moduleOf` reads the same program's imports again (package)

claudexor's largest single site: **91.3 s, 50% of heavy time**, 203,048 calls of `symbols(lang).imports.get(program)` from `moduleOf` (express/5 values.ts:10) < `importedValue` (values.ts:210) < `valueOf` (values.ts:169) < `resolveValue` (values.ts:249). Another 11.6 s at `moduleOf` < `resolveValue` (values.ts:277) < `calleeFunction` < `callSitesOf`. In cypress the same site is 10.9 s (express/4). On hyperframes it is 374 s (11%), and it alone explains the 201 s on `packages/engine/src/utils/ffprobe.ts` (68 KB): 121,484 `imports.get` calls for that one program, 65 edges each, 139 s. The imports of one program never change within the step.

```ts
// values.ts:10 today: one imports lookup per resolved import name
const edges = symbols(langOf(program)).imports.get(program) ?? [];
// a Map per program key answers it once per file
const importsOf = memo((program) => symbols(langOf(program)).imports.get(program) ?? []);
```

### 4. `assignedValue` searches the scope once per variable (package)

`scope.findAll({ assignment_expression, left: ^name$ })` (values.ts:321) runs once per declared-empty variable lookup, and again each time the same variable is resolved:

| Repo | calls | distinct | repeats | time |
|---|---|---|---|---|
| claudexor | 24,212 | 808 | 97% | 10.2 s |
| cypress | 14,616 | 544 | 96% | 49.7 s |
| django-modern-rest (16 min) | 33,278 | 2,003 | 94% | **882 s, 31% of heavy time**, up to 238 ms per call |
| hyperframes | 34,504 | 1,719 | 95% | 130 s |

On minified bundles this is the second-largest cost: single-letter names (`i`, `r`) are declared empty in function scopes hundreds of KB long, so each search walks the whole scope.

One `findAll assignment_expression` per scope, grouped by left-hand name, answers every variable in that scope.

### 5. The same syntax search done by several frameworks on one file (package: one pass per file)

| Search | who runs it | claudexor repeats | cypress repeats | time |
|---|---|---|---|---|
| `call_expression` | express `appCalls`, express `callSitesOf`, koa `chains` | 4,024 of 6,908 (1,887 across frameworks) | 4,706 of 8,611 | 2.9 s / 4.0 s |
| `call_expression` or `new_expression` | express `findApps`, hono `findApiCalls` | 1,695 of 3,390 | 3,633 of 7,266 | 0.6 s / 0.7 s |
| `import_statement` | express `bindingTable`, hono `importTable` | 1,598 of 3,392 | 2,935 of 6,588 | 0.6 s / 0.6 s |
| `variable_declarator` | express `bindingTable` | 84% | 54% | 0.5 s |

Real but small: under 5 s per repo. One shared per-file index of these node kinds (package side), or a per-root kind cache in the engine, removes them. This is not where the timeouts come from.

## What to fix first

1. Engine: make a definition lookup O(1) in file size (item 1): no whole-text copy in `FileTexts::set`, pointer or hash equality in `content_matches` and `snapshot_mismatch`, `descendant_for_byte_range` in `find_node_at_range`, and a sorted reference search. Helps every model and every step, and is what turns large minified files into stalls (cypress, django-modern-rest and hyperframes really stall without counters).
2. Express 4 and 5 package: `callsByTarget` per program (item 2), memo `valueOf`, memo `imports.get` per program (item 3). Together these remove about 80-93% of lookups.
3. Express package: one assignment search per scope (item 4).
4. Shared per-file search for call/new/import nodes across Express, Hono and Koa (item 5): a few seconds.

Express is the whole story on these repos: Hono, Next and Koa together were under 4 s on claudexor, about 6 s on cypress, under 1 s on django-modern-rest and about 55 s of 4,660 s on hyperframes. One Hono call to watch: `usesOf` (hono/4 bindings.ts:220) < `callSitesOf` (hono/4 app.ts:443) took up to 24.7 s for a single call on hyperframes (8 calls, 24.7 s).
