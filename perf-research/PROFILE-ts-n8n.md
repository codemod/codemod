# PROFILE-ts-n8n: pqc-audit on n8n (does not finish; two causes found)

Stream 4, measurement only. Same binary and method as PROFILE-ts-calcom.md (engine `06c07e503`
release, pqc-audit 2.0.1). Read the "Words used here" section there first; extra words:

- **Flow cache**: `FlowCache` in `crates/language-javascript/src/dataflow.rs`. It keeps each
  file's parsed dataflow facts (`FileFlow`) up to a byte budget, 256 MB by default
  (`DEFAULT_FLOW_CACHE_BYTES`, overridable with `CODEMOD_FLOW_CACHE_MB`), and evicts the least
  recently used files past it.
- **File-flow build**: `build_file_flow_with_mode`: parse one file with oxc and collect its dataflow
  facts. Costs milliseconds per file, mostly in `malloc`.
- **entryPoints**: `list_entry_points` -> `language_flow::query::all_entry_points`: for every
  workspace file and every function in it, ask the analyzer whether it is an entry point
  (`entry_points_of` -> `export_entry_points` -> `package_of`).

## Target

n8n `1b8a6328`: 239 tsconfig files (22 with `references`, 44 with `paths`), pnpm workspace,
35,709 files in the candidate scan, 15,062 in the TypeScript step, ~20,000 JS/TS files in the
analyzer's workspace walk. No `node_modules`. No files over 500 KB.

## Result: it does not finish

| run | steps 1 to 3-pre | TypeScript step | stopped at | CPU-s | peak RSS |
|---|---|---|---|---|---|
| default (256 MB flow cache) | cand. scan 248 s, entry points 100 s | 150 of 15,062 files in 16 min | 1,331 s wall (killed) | 4,402 user + 125 sys | 4.4 GB |
| `CODEMOD_FLOW_CACHE_MB=4096` | cand. scan 251 s, entry points 47 s | 3,900 of 15,062 in 21 min | 1,505 s wall (stopped by me) | 4,571 user + 775 sys | 5.9 GB |

At the rate of the second run the TypeScript step would need well over an hour. These runs are
single runs (no repeats), and the second had perf sampling and uprobe counting attached for
~2 minutes, so treat their wall times as rough. The second run's 775 sys CPU-s is partly the uprobes and perf I attached; I did not separate it. The cause analysis does not depend on them.

## Cause 1: the flow cache thrashes, so every property-flow question re-parses the repo

**Before.** `properties::accesses` (one call per property-flow question) loops over every workspace
file and asks for its flow (`host.flow(file)` -> `FlowCache::get_or_build`). n8n's facts for
~20k files do not fit in 256 MB. A full pass in a fixed order over more files than an LRU
cache holds misses on every file, so each question rebuilds the facts of every file.

**Evidence.** Live perf sample of the TypeScript step (25 s, 9,188 samples): 94% of CPU under
`FlowCache::get_or_build` -> `build_file_flow_with_mode` (oxc parse + `facts_from_semantic`),
`_int_malloc` 40% self. Uprobe counts over 30 s: **79,826 file-flow builds for 4 property-flow
questions** (about 20,000 per question, i.e. the whole workspace each time). The same counts on
cal.com: 4,557 builds for 853 questions in the whole TypeScript step (each file built about once;
cal.com fits in the budget).

**With a 4 GB budget**: 0 file-flow builds in a 30 s window, framework entry points step 100 s ->
47 s, the TypeScript step's first 3,000 files in ~10 min (the default run managed 150 in 16 min), RSS ~6 GB.

**Ideas.**

1. The question that scans "every file's member accesses for one name" should not need every
   file's full flow facts resident. Build the per-name member-access index once (also idea 3 in
   PROFILE-ts-calcom.md) and keep it; then a question touches only the files that mention the
   name, and the cache only needs those.
2. Short of that: an LRU budget below the working set of a full scan makes it strictly worse than
   no eviction. Either size the budget from the workspace (files x average facts size) or stop
   using a full-workspace scan as an access pattern on the LRU.
3. Do not just raise the default: 4 GB was enough here but scales with repo size.

## Cause 2: every entryPoints call re-reads and re-parses package.json for every function

**Before.** `all_entry_points` walks the workspace (again), and for each function in each file
calls `entry_points_of` -> `export_entry_points`, which calls `package_of(path)`.
`package_of` calls `package_manifest`, which reads `package.json` files walking up from the file
through `read_file` (no cache), then `serde_json::from_str` into a `Value`, every time.
`public_specifiers_of` does more of the same. Nothing memoizes per package directory, and the
`all_entry_points` result itself is not kept between calls.

**Evidence (n8n, 4 GB cache run).** Live perf sample (20 s, 7,360 samples): `package_of` 58% of
CPU (JSON parsing 39%, `read_file` 13%), `public_specifiers_of` 12%, walker threads 16%.
Uprobes over 30 s: 3 `all_entry_points` calls, 400,120 `package_of` calls, 400,123
`package_manifest` calls, about 133,000 per entryPoints call.

**Same thing on cal.com, smaller.** Whole run: 15 entryPoints calls, 236,985 `package_of` calls
(~15,800 per call). `all_entry_points` is 5.1% of the TypeScript step's CPU there
(`package_of` 4.1%).

**Ideas.**

1. Read and parse each `package.json` once per run: memoize `package_of` by package directory
   (the nearest manifest is the same for every file in a package). This deletes the repeated
   reads and parses rather than adding a layer: `build_layouts` and `workspace_packages`
   already keep per-directory answers the same way.
2. Then check whether `all_entry_points` needs recomputing at all between calls when no file
   changed (the step is a dry run; files change only through `process_file`).

## What this means for the stream

On a repo the size of n8n, the TypeScript step is dominated by repeated whole-workspace work
(re-walks, re-parses after eviction, package.json re-parses), not by anything TypeScript-specific.
The TypeScript checker is not started (the run logs "no TypeScript 7 checker was found").
Fixing cal.com's hotspot 1 (walk once) and these two causes are the same idea: do whole-workspace
work once per run.
