# PROFILE-ts-excalidraw: what TypeScript work costs in pqc-audit on excalidraw

Measurement only; no engine code was changed. Base `dev/2.2.2-integration` at `06c07e503`,
release build. Target: excalidraw at `a0351b8` (807 TypeScript files, 13 tsconfig files,
`pnpm install --frozen-lockfile --ignore-scripts` done, so `node_modules` is present).
Companion file for a repository without `node_modules`: [PROFILE-ts-calcom.md](PROFILE-ts-calcom.md).

## Words used here

- **CPU time**: user + sys seconds over all threads, from `/usr/bin/time -v`. **Wall**: elapsed
  seconds. **Peak RSS**: the largest resident memory of one process (time's "Maximum resident set
  size"; the checker, when it runs, is a separate process and is counted separately).
- **Step 3**: pqc-audit's step "TypeScript, TSX, JavaScript: library crypto facts by symbols,
  dataflow, callGraph, entryPoints". It is a per-file step running on 4 threads, and it is where
  almost all of the run's time goes.
- **Analyzer**: the oxc-based JavaScript/TypeScript semantic provider (`AccurateAnalyzer` in
  `crates/language-javascript`). It parses files itself; it is not the TypeScript compiler.
- **entryPoints**: the jssg call `entryPoints(lang)`, which lists every function in the workspace
  that something outside the code can call (package exports, route handlers, and so on). In the
  engine it is `list_entry_points` → `language_flow::query::all_entry_points`, which visits every
  indexed file and asks `entry_points_of` for every function in it.
- **Facts / FlowCache**: the per-file dataflow facts (`FileFlow`) and the cache that keeps them,
  capped at 256 MB by default (`CODEMOD_FLOW_CACHE_MB` overrides it). Past the cap it drops the
  facts used longest ago, and a later question re-parses that file.
- **`package_of`**: the analyzer function that finds the nearest `package.json` above a file,
  reads it and parses it as JSON, to learn the package name and its `exports`.
- **Canonicalize**: turning a path into its real path with links resolved
  (`std::fs::canonicalize`, glibc `realpath`). Each call makes one `readlink` system call per
  path component.
- **TypeScript 7 checker**: `tsc --api`, the Go port of the TypeScript compiler, which the engine
  starts as a child process when a step imports `types` and a 7.0.x `tsc` is found
  (`ts_api.rs`). It speaks msgpack over stdin/stdout.
- **Snapshot / project / program**: the checker's state. The engine sends `updateSnapshot` with
  files to open; the checker answers with a new snapshot that holds one or more projects (a
  tsconfig project, or an **inferred project** for a file no tsconfig lists). Each project is a
  program: the set of files it type-checks together.
- **Callback**: the checker asking the engine back, over the same pipe, whether a file exists
  (`fileExists`) or what it contains (`readFile`).
- **Uprobe**: a kernel counter on a function's entry; used here to count calls exactly.
- **Sampling profile**: `perf record` at 97 Hz with DWARF call stacks; a function's share is the
  share of samples with that function on the stack (inclusive) or at the top (self).

## Short answer

1. **On excalidraw the TypeScript checker never starts in a normal run.** pqc-audit does turn
   types on (its `receiver-scan.ts` imports `types`), but excalidraw pins TypeScript 5.9.3, not
   7.0.x, so the run logs "no TypeScript 7 checker was found" and answers without one. The
   coordinator's note said pqc-audit imports only `parse`; that holds for most of its scripts,
   not for `receiver-scan.ts`.
2. **The TypeScript-specific work the analyzer pays for is small**: tsconfig lookups 0.0%,
   module resolution 0.2 to 0.7%, declared types 0.1%, `.d.ts` lookups not visible. Same as
   cal.com.
3. **The big cost is repeated work around entryPoints, not TypeScript**:
   - **entryPoints is rebuilt from scratch 18 times in step 3**, once per crypto call it classifies
     (`reachOf` in crypto-inventory's `js.ts`). Each pass visits ~75,800 functions. This is
     **40% of all CPU**, and since it runs on one thread it is **most of step 3's wall time**:
     for about 120 of step 3's ~180 s only one core is busy.
   - Inside each pass, **files' facts are re-parsed** (16% of CPU) because the facts cache is
     too small for a pass over every file, **every function re-reads and re-parses its
     package's `package.json`** (15% of CPU; 1,007,060 parses), and **export names are looked
     up by linear scan** (5%; 1,186,564 lookups).
   - **Paths are canonicalized ~16 million times** (10 million `readlink` calls in 65% of the
     run), from two wrappers with no memo; a large part of the 25 s of sys time.
4. **Measured: with the facts cache large enough (an environment setting, no code change), the
   run drops from 3:32 to 1:55 wall, 423 to 289 s CPU and 2.02 to 1.24 GB peak memory, with
   identical output.** Even then, the 18 entryPoints passes are still 21% of CPU and about 54 s of
   single-threaded time, so doing the pass once per step is the next step after that.
5. **With a TypeScript 7 checker supplied** (`CODEMOD_TS_API`), the checker costs ~21 s of its own
   CPU and **1.26 GB** of extra memory, opens **37 snapshots** (35 of them to add one loose file,
   each rebuilding an inferred project), fetches **45 MB** of syntax trees, and answers **107k
   `fileExists` callbacks for 11k distinct paths**. Duplicate questions are rare (14 repeated
   `getTypeAtLocation` out of 359). It adds about 26 s of wall time (+12%).

One entryPoints pass per step instead of 18 should remove both the re-parsing and most of the
rest; from the two profiles I estimate a run of about 1:05 to 1:15 wall on this machine. That
is an estimate, not measured.

## Machine and method

- 4 vCPU, 15 GiB, load average below 1.1 at each timed start, CPU steal 2 to 3 s per run.
- `codemod workflow run -w workflow.ts -t <excalidraw> --allow-dirty --no-interactive --format
  jsonl` from codemod-models `packages/pqc-audit` (pqc-audit from GitHub, models linked with
  `npm install`). `HOME` and `TMPDIR` in a scratch directory, analytics off.
- Sampling profile: `perf record -F 97 --call-graph dwarf` on a build with line tables
  (36,282 samples). Call counts: uprobes on the analyzer and flow functions (one run, which the
  probes slowed to 4:16). File traffic: `strace -f` on openat/readlink/stat, first 2.0 GB of
  trace (steps 0 to about two thirds of step 3). Checker traffic: a wrapper that copied the
  checker's stdin and stdout to files, decoded afterwards; and a wrapper that sampled the
  checker's CPU and peak memory from `/proc` every 0.25 s.
- Timed runs interleaved (no checker, checker, no checker, ...), 20 s apart.

## Timing

All runs give the same findings; the report files of the no-checker and bigger-cache runs are
byte-identical to each other. CPU = user + sys.

| case | runs | wall (each) | wall median | CPU median (spread) | peak RSS median |
|---|---|---|---|---|---|
| base, no checker | 5 | 3:19, 3:55, 3:23, 3:50, 3:32 | **3:32** (212 s) | **423 s** (383 to 431) | **2.02 GB** (1.64 to 2.12) |
| base + TypeScript 7 checker | 3 | 3:58, 3:57, 4:00 | **3:58** (238 s) | **463 s** (453 to 471) | **2.25 GB** engine + **1.26 GB** checker |
| base, facts cache cap raised to 8 GB (`CODEMOD_FLOW_CACHE_MB=8192`, no code change) | 3 | 2:16, 1:51, 1:55 | **1:55** (115 s) | **289 s** (284 to 333) | **1.24 GB** (1.20 to 1.25) |

The base runs fall in two groups (about 200 s and about 232 s; step 3 alone 182 to 216 s), a
spread of 18%, more than the 5% the rules allow. Five runs did not tighten it, and load and steal
were the same in both groups, so this looks like the run itself, not the machine: which files'
facts get dropped depends on thread timing (hotspot 2). The bigger-cache runs still spread 22%
(one slow run), so treat their median as a rough number. The checker runs were tight (1.6%).
The first checker run in the timing loop is left out: my wrapper gave the checker no input, so it
exited at once and the run went on without types.

## Hotspot 1: entryPoints rebuilt 18 times in step 3 (40% of CPU, most of the wall time)

**Before.** crypto-inventory's `reachOf` (codemod-models `packages/crypto-inventory/1/src/js.ts`)
runs once per crypto call it classifies:

```ts
const { callers } = callGraph(ctx.lookups.language);
const reached = await crawl(callers, fn, { maxDepth: 6, maxSteps: 5_000 });
outside = entryPoints(ctx.lookups.language);   // full workspace pass, every time
```

In the engine, each `entryPoints()` call goes `entry_points_rjs` → `provider.list_entry_points`
→ `AccurateAnalyzer::all_entry_points` → `language_flow::query::all_entry_points`, which loops
over every indexed file on one thread, fetches its facts (`host.flow`) and calls
`entry_points_of` for every function. Nothing keeps the result: the step's file snapshot is
fixed for the whole step, so all 18 passes return the same answer.

**Evidence.**

| measure | value |
|---|---|
| `all_entry_points` calls per run (uprobe) | 18 |
| `entry_points_of` calls | 1,364,666 (~75,800 functions per pass) |
| `FlowHost::flow` calls | 7,781,533 |
| share of all CPU under `list_entry_points` (inclusive) | 39.7% |
| of which `entry_points_of` | 22.3% |
| of which `FlowHost::flow` (fetching or rebuilding facts) | 17.4% |

Time series of the sampling profile: from 0 to ~70 s, 3 to 4 cores are busy; from ~70 s to
~190 s, almost only one thread runs, and its samples are `all_entry_points` (one thread: 11,881
samples, about 122 s; a second thread 2,536 samples, about 26 s). So the 18 passes are ~120 s of
single-threaded wall time in a ~200 s run. In a profile of a bigger-cache run (hotspot 2), the
passes are still 21.0% of CPU (`entry_points_of` 20.9%, `package_of` 10.9%, `export_name_at`
7.2%) and one thread spends 44 s in them, a second 10 s, of a 106 s run.

**Ideas.**

1. Compute entry points once per step and hand out the same list (the snapshot does not change
   within a step). Smallest engine change: keep the last `list_entry_points` answer in the
   provider next to the step's snapshot, cleared where the snapshot is cleared, keyed by the
   entry-point rules (they are already fixed per step: a second call with other rules throws).
   Expected, from the profiles: on base, 17 of 18 passes gone (about 37% of CPU, ~110 s of
   wall); on top of a big enough facts cache, about 50 s of the remaining ~54 s single-threaded
   time. This adds a small cache; the simpler-code alternative is in idea 3.
2. If one pass is still slow, run `all_entry_points` over files in parallel (rayon), as
   `build_importers_index` already does. On one pass that is ~7 s on one core.
3. Simplest of all, outside the engine: crypto-inventory could call `entryPoints` once per step
   instead of inside `reachOf`. That is a model change, so it is out of scope for this stream,
   but it shows the engine cache is only needed because the API makes the repeat easy. Listing
   this so the prototype thread can weigh "cache in the engine" against "document that
   entryPoints is a workspace pass".
4. `entry_points_rjs` also builds a new `Lookup` (re-reading each file's root) on every call; the
   same once-per-step change removes that.

## Hotspot 2: facts re-parsed inside every entryPoints pass (16% of CPU; -46% wall when avoided)

**Before.** `FlowHost::flow` goes through `FlowCache::get_or_build`. Of the 17.1% of CPU spent in
`build_file_flow_with_mode` (parsing a file and building its facts), **16.4% is under
`all_entry_points`**, so most passes rebuild facts that an earlier pass built. The pass visits
every indexed file (probably including the `node_modules` files that crawls pulled in, since a
pass sees ~75,800 functions for 807 TypeScript files), and the facts for all of them exceed the
256 MB cap (the test below confirms the cap is the cause). Visiting files in the same order every pass is the
worst case for a "drop the oldest" cache: every file is dropped just before it is needed again.

**Evidence.** Profile shares above; `FlowHost::flow` 7.8M calls. Test with a larger cap:
raising the cap to 8 GB, with no other change, takes the
median wall time from **3:32 to 1:55 (-46%)**, CPU from **423 s to 289 s (-32%)** and peak RSS
from **2.02 GB to 1.24 GB (-39%)**, with identical output (Timing table). Memory goes down, not
up; my guess is that dropping and rebuilding facts fragments the heap more than keeping them
does (`malloc_consolidate` falls from 3.8% to 1.9% of CPU), but I did not check this further. A sampling profile
of a bigger-cache run shows `build_file_flow_with_mode` down from 17.1% to 0.4% of CPU.

**Ideas.** Fixing hotspot 1 removes 17 of the 18 cyclic scans, which removes this cost without
touching the cache. If a single pass still thrashes, prefer not building facts that the pass
does not need (it needs only function declarations and their export status) over raising the
cap.

## Hotspot 3: one package.json read and JSON parse per function (15% of CPU)

**Before.** `entry_points_of` calls `export_entry_points` for each function, which calls
`package_of(file)`, and `public_specifiers_of` calls it again. `package_of` walks up directories
reading `package.json` through `read_file`, and parses the text with `serde_json` every time:

```rust
fn package_of(&self, file: &Path) -> Option<PackageInfo> {
    let (dir, text) = self.package_manifest(file)?;   // read_file at each level
    let json: serde_json::Value = serde_json::from_str(&text).ok()?;
    ...
}
```

**Evidence.**

| measure | value |
|---|---|
| `package_of` calls | 1,007,060 |
| `package_manifest` calls | 1,007,908 |
| `read_file` calls (all callers) | 2,216,368 |
| `package.json` opens in strace (first 65% of the run) | 349,845, for 2,942 distinct files |
| most-opened | `typescript/package.json` and `typescript/lib/package.json` 55,196 each; `packages/excalidraw/package.json` 13,455 |
| CPU share of `package_of` (all under `all_entry_points`) | 15.1% (JSON parse 9.2%, `package_manifest`/`read_file` 4.3%) |

**Ideas.** The answer depends only on the directory. Compute `PackageInfo` once per file (not per
function) in `export_entry_points`, or once per directory for the run. Hotspot 1's fix divides
this by 18 on its own; the per-file change takes the rest down by another factor of ~94
(75,800 functions over ~800 files). Per-file needs no new cache, only hoisting the call out of
the per-function loop.

## Hotspot 4: export names found by linear scan (5% of CPU)

**Before.** `FileSymbols::export_name_at` (`cache.rs`) finds the symbol at a range with
`symbols.iter().find(...)` and then its export with `exports.iter().find(...)`. `entry_points_of`
calls it for each function, and again when entry-point rules are set, so the cost is
functions × symbols per file.

**Evidence.** 1,186,564 calls; 5.2% self time in the flat profile, 4.9% inclusive, all under
`entry_points_of`.

**Ideas.** Hotspot 1's fix divides it by 18. After that, if still visible, build the
range → export map once per file when the symbols are built (the map replaces the two scans; it
does not sit beside them).

## Hotspot 5: path canonicalization on every semantic call (16M calls, most of 25 s of sys time)

**Before.** Same two wrappers as on cal.com: `ConfinedProvider::contains`
(`crates/core/src/confined_semantic.rs`) canonicalizes the input path and every path in every
result, and `snapshot::key` (`crates/language-core/src/snapshot.rs`) canonicalizes on every
`get_or_read`. Inside the analyzer, `canonical_path` memoizes successes only.

**Evidence.** `canonical_path` calls: 15,981,027. strace (first 65% of the run): 10,158,383
`readlink` calls; `/home`, `/home/user` and `/home/user/excalidraw` 1.42M each (one per
`realpath`), `packages/element/src/binding.ts` alone 193,270. In the profile `realpath` is 2.4%
of CPU (`snapshot::key` 0.8%, `contains` 1.4%). The `readlink` calls are system calls, so most of
their cost is kernel time, part of the run's 25 to 30 s of sys time.

**Ideas.** As in PROFILE-ts-calcom.md: canonicalize where a path enters the engine and compare
paths as given further in, which deletes both per-call canonicalizations; or memo per distinct
path for the run. Also cache misses in `canonical_path`.

## The TypeScript 7 checker, when there is one

Run with `CODEMOD_TS_API` pointing at `tsc` 7.0.2 (installed in a scratch directory). Output
differs from the run without a checker (more resolved types), as expected.

**Requests the engine sent (one run, decoded from the pipe):**

| method | requests | request bytes | response bytes |
|---|---|---|---|
| `getSymbolsAtPositions` | 591 | 306 KB | 13.0 MB |
| `getTypeAtLocation` | 359 | 53 KB | 37 KB |
| `typeToString` | 359 | 57 KB | 12 KB |
| `getSourceFile` | 302 | 43 KB | **45.1 MB** |
| `getReferencedSymbolsForNode` | 103 | 16 KB | 114 KB |
| `updateSnapshot` | **37** | 3 KB | 3.0 MB |
| `getDefaultProjectForFile` | 37 | 4 KB | 123 KB |
| `release` | 36 | 1 KB | 0 |

Callbacks from the checker: 106,557 `fileExists` and 3,061 `readFile`, for 11,144 distinct
paths; the most repeated were asked 211 to 265 times each (`@types/lodash/common/package.json`,
`packages/excalidraw/components/package.json`, `react/jsx-runtime.d.ts` and `.tsx`).

**What is repeated.**

1. **Programs opened: 37 snapshots in one run.** One holds the root `tsconfig.json` project, one
   `examples/with-script-in-browser/tsconfig.json`; **35 open a single file into the inferred
   project**: scripts (`scripts/*.js`, `.lintstagedrc.js`, `public/service-worker.js`),
   `setupTests.ts`, and JavaScript inside `node_modules` (`react/cjs/react.production.js`,
   `vitest/dist/chunks/...`, `jotai/esm/vanilla.mjs`, `@sentry/core/...`, `fonteditor-core/...`).
   Each `updateSnapshot` makes the checker rebuild the inferred project and re-run module
   resolution for it, which is where the 107k `fileExists` callbacks (about 10 per distinct path)
   come from. `open_ahead` batches opens when a crawl asks for 2+ new files at once, but these
   arrive one at a time.
2. **Syntax trees: 45 MB for 302 files**, each fetched once (no repeats): `lib.dom.d.ts` alone is
   8.3 MB, plus the other `lib.*.d.ts` files and playwright's `types.d.ts`. These are fetched
   whole to answer questions about a declaration inside them.
3. **Duplicate questions: few.** 14 of 359 `getTypeAtLocation` requests repeat an earlier one
   exactly; nothing else repeats.
4. **Every request waits on one lock.** `TsTypes::with_session` holds a single mutex for the whole
   exchange, so the step's 4 threads queue behind each other for type questions. The checker
   spends 14 s of its ~21 s CPU in the first 10 s of step 3, which is when all four threads ask.

**Cost.** Checker process: 21.7 s and 20.9 s CPU in two runs, peak RSS **1.26 GB** (on top of
the engine's ~2 GB). Engine side: see the Timing table; the difference between the two cases is
+26 s of wall time (+12%), +40 s of CPU (+10%), of which about 21 s is the
checker's own CPU, and +0.23 GB in the engine plus the checker's 1.26 GB. The wall difference is
smaller than the base runs' own spread, so it is an estimate.

**Ideas.**

1. Do not open files under `node_modules` (and other files no tsconfig lists) one by one into the
   inferred project. Either answer those without the checker (they are library JavaScript, the
   analyzer already knows their declarations) or open all such files of the step in one
   `updateSnapshot`, which `open_ahead` already knows how to do. 35 inferred-project rebuilds
   become 0 or 1, and most of the 107k callbacks go with them.
2. For declarations inside `lib.*.d.ts`, ask the checker for the declaration's position and name
   instead of fetching the whole file's syntax tree (`lib.dom.d.ts` is 8.3 MB per run).
3. Answer `fileExists` from a per-session memo of the answers already given. Smaller than idea 1
   and unneeded if idea 1 lands.
4. Repeated `getTypeAtLocation` (14) is not worth a change.

## What did not show up

- **tsconfig lookups**: 10,754 `tsconfig_paths` calls and 8,754 `tsconfig.json` opens in the
  strace window, 0.0% of CPU. Unlike cal.com, excalidraw's tsconfigs load (no unresolved
  `extends`), so the cache works.
- **Module resolution with path aliases**: `resolve_module_path` 502,184 calls but 0.2% of CPU;
  `oxc_resolver` 0.2%; `build_layout` 49,047 calls, `package_source_aliases` 47,836, both small.
- **`.d.ts` and declared types**: `declared_types` 0.1%; `global.d.ts` opened 5,630 times and
  `vite-env.d.ts` 1,251 times in the strace window, negligible CPU.
- **The importers index** (`build_importers_index`): 0.6%, built once.

## Other costs in the same run, for the other streams

- QuickJS regex (`lre_exec_backtrack`) 10.8% of CPU, in steps 1 and 2 (candidate scan).
- `crawl` 12.3%, `Lookup::edges_with` 17.6%, `facts_from_semantic` 14.6% (overlaps with the
  entryPoints numbers above).
- Allocator: `_int_malloc` 11.6% self, `malloc_consolidate` 3.3 to 3.8%, mostly from building and
  freeing facts and JSON values in the passes above.

## Suggested order for the prototype thread

1. One entryPoints answer per step (hotspot 1). It removes the cyclic scans that defeat the facts
   cache (hotspot 2) and divides hotspots 3 and 4 by 18. Measure it against base and against
   base with `CODEMOD_FLOW_CACHE_MB=8192`, which already shows -46% wall with no code change.
2. If a single pass still drops facts, look at what the pass needs (function declarations and
   export status) before touching the cache size.
3. `package_of` once per file, not per function (hotspot 3), if still above ~1%.
4. Canonicalize at the edge (hotspot 5), shared with the cal.com finding.
5. Checker: stop opening loose and `node_modules` files one at a time (only matters on repos with
   TypeScript 7 installed).

## Files

Raw data in `/mnt/project-files/perf-research/profile-ts-excalidraw/`: call counts
(`uprobe-counts.txt`), strace summary, every timed run (`timing.txt`, `step-times.txt`), checker
message counts (`checker-requests.txt`), folded call stacks for a base run (`cg.folded.gz`) and a
bigger-cache run (`fc-bigcache.folded.gz`), and the scripts used (`run.sh`, `timing*.sh`,
`tsmsg.py`, `who.py`, `fold.py`, `steps.py`, `wrap/`). `who.py <folded> <name> <depth>` prints a
function's callers and callees with shares.
