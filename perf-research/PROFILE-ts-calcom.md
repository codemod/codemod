# PROFILE-ts-calcom: what TypeScript work costs in pqc-audit on cal.com

Stream 4 (TypeScript type-info cost), measurement only. Engine base `06c07e503`, release build
(`CARGO_PROFILE_RELEASE_DEBUG=line-tables-only`, same codegen as plain release). pqc-audit 2.0.1
from codemod-models `a1f9837`. No engine code changed.

## Words used here

- **pqc-audit**: the workflow being measured. Run as
  `codemod workflow run -w packages/pqc-audit/workflow.ts -t <repo> --dry-run --no-interactive --format jsonl --param output=full`.
- **Step**: one stage of the workflow. The ones that matter here are step `2` (candidate scan,
  regex patterns over every file), `3-pre` (framework entry points) and `3` (the TypeScript step:
  symbols, dataflow, call graph and entry points for TS/TSX/JS).
- **Analyzer**: `AccurateAnalyzer` in `crates/language-javascript/src/accurate.rs`, the oxc-based
  TypeScript/JavaScript provider. It parses files, resolves imports and answers dataflow questions.
- **TypeScript checker**: the real `tsc` 7 sidecar in `ts_api.rs`. It starts only when the target has
  `@typescript/typescript-<os>-<arch>` installed in `node_modules` or `CODEMOD_TS_API` is set.
- **Workspace walk**: listing every `.ts/.tsx/.js/.jsx/.mjs/.cjs` file under the target with the
  `ignore` crate (`WalkBuilder`, honours `.gitignore`). Each walk stats every entry and builds a
  gitignore matcher for every directory.
- **Property-flow question**: `language_flow::properties::accesses(host, path, key, name)`:
  "where else is property `name` read or written?". It asks the analyzer for every workspace file
  (`FlowHost::workspace_files`) and scans each file's member accesses for that name.
- **canonicalize / realpath**: turning a path into its absolute, link-free form. glibc `realpath`
  makes one `readlink` syscall per path component, so a path 8 directories deep costs ~9 syscalls.
- **ConfinedProvider**: `crates/core/src/confined_semantic.rs`, the wrapper that keeps semantic
  answers inside the target. `contains(path)` canonicalizes the path on every call.
- **Snapshot key**: `language_core::snapshot::key`, which canonicalizes a path before every
  file-snapshot lookup.
- **tsconfig `extends`**: a tsconfig that inherits from another one. cal.com's packages say
  `"extends": "@calcom/tsconfig/nextjs.json"`, which only resolves when `node_modules` is installed.
- **CPU-s**: seconds of CPU time (user + sys) summed over threads. **Peak RSS**: most memory the
  process held at once.
- **uprobe**: a kernel counter on a function entry in the binary. Used here to count calls exactly;
  runs with uprobes on were not used for timing.

## Short answer

The TypeScript checker is never started in these runs (no `node_modules`, no `CODEMOD_TS_API`), so
"type information" costs nothing. The TypeScript-specific work the analyzer does pay for
(tsconfig lookups, module resolution with path aliases, package.json and `.d.ts` lookups) is about
**3% of the TypeScript step's CPU**. The big cost in the TypeScript step is not TypeScript at all:

1. **The analyzer re-walks the whole repository once per property-flow question**: 809 full walks
   in one run, about **38% of the TypeScript step's CPU** (walker threads plus re-checking every
   file each time).
2. **Path canonicalization on every semantic call** (ConfinedProvider and snapshot keys): 2.6M
   `realpath` calls, about **5% of the TypeScript step's CPU** and much of the 50 sys CPU-s.
3. tsconfig.json and package.json files are re-read tens of thousands of times, but this costs only
   ~0.3% CPU. Worth fixing only if it falls out of something else.

Outside the TypeScript step: step `2` (candidate scan) spends most of its time in QuickJS regex
(`lre_exec_backtrack`), about a third of the whole run's CPU. That is jssg-side and belongs to
another stream.

## Why cal.com, and the target used

- **cal.com** `ae027bb`: 34 tsconfig files with `extends` and `paths`, 5,037 TS/JS files (4,529
  non-test), Yarn workspaces, a Next.js app, NestJS API and many packages. It fits in 15 GiB
  (peak RSS ~0.9 GB) and runs in ~2 minutes, so it can be measured 3 times.
- outline has one tsconfig and ~2,500 files, so it does not exercise multi-project lookups. Skipped.
- **n8n** `1b8a6328` (239 tsconfigs, ~28k JS/TS files): does not finish; see PROFILE-ts-n8n.md.

**The cal.com checkout has to drop `.yarn/releases/yarn-4.12.0.cjs`.** With it, step `3-pre`
(framework entry points) spent over 13 minutes on one core matching patterns in that one 3 MB
bundled file (tree-sitter cursor walk + ast-grep `match_node`; nothing to do with types). I killed
it at 920 s wall, 1,026 CPU-s, 1.3 GB. All numbers below use a copy without that file
(`calcom-ny`, one commit on top of `ae027bb` deleting it). **This is a lead for the split/large-file
stream: one big generated file can stall a whole step.**

## Machine and method

- 4 vCPU, 15 GiB, nproc 4. Load average 0.3 to 3.1 at run start. CPU steal 2.7 to 3.6 s per run
  (about 1% of CPU time), measured from `/proc/stat`.
- 3 back-to-back runs, release build, isolated `HOME`, analytics off, `--dry-run`. Normalized output
  digest identical across all runs (`7aa7cf6efd4cae6b`).
- Profiles: `perf record -e cpu-clock -F 99 --call-graph dwarf` (35,162 samples). Exact call counts:
  uprobes on `index_workspace_files`, `FlowHost::workspace_files`, `canonical_path`, `read_file`,
  `ensure_indexed_with`, `properties::accesses`, `std::sys::fs::canonicalize`. Callers of
  `realpath` and `read_file`: `perf record` on those uprobes with dwarf stacks (steps 0 to 3-pre).
  Partial `strace` of steps 0 to part of 3 for which files get opened.

## Baseline (calcom-ny, base 06c07e503)

| run | wall s | user CPU-s | sys CPU-s | peak RSS MB |
|---|---|---|---|---|
| 1 | 115.3 | 310.8 | 53.3 | 911 |
| 2 | 111.6 | 301.4 | 49.0 | 909 |
| 3 | 114.4 | 306.5 | 49.8 | 909 |
| **median** | **114.4** | **306.5** | **49.8** | **909** |

Spread: wall 3.3%, user 3.1%, sys 8.8% (sys is noisier). Per step (median): candidate scan 34.3 s,
`3-pre` 5.4 s, TypeScript step 67.3 s (65.3 to 68.3), everything else ~5 s.

## Hotspot 1: one full repository walk per property-flow question

**Before.** `AccurateAnalyzer`'s `FlowHost::workspace_files` (accurate.rs) does this on every call:

```rust
fn workspace_files(&self) -> Vec<PathBuf> {
    self.flow_everywhere.store(true, Ordering::Relaxed);
    let _ = self.index_workspace_files();   // full ignore::WalkBuilder walk, every time
    self.cache.files()
}
```

`index_workspace_files_ignore` walks the whole target with `WalkBuilder::build_parallel()`
(gitignore matcher per directory, `path.is_file()` stat per entry), then runs
`ensure_indexed_with` over every file found (each one a `canonical_path` lookup and a cache check).
Nothing remembers that the walk already happened.

`language_flow::properties::files()` calls it for every property-flow question:

```rust
fn files(host: &dyn FlowHost, path: &Path) -> Vec<PathBuf> {
    ...
    let mut files: Vec<PathBuf> = host.workspace_files()   // walk #N
        .into_iter().filter(|f| !host.is_installed_file(f)).collect();
```

Other callers: `fields.rs` (field index build), `inputs.rs:196`, `query.rs:3475`
(`all_entry_points`), `query.rs:3767` (callers), plus `find_references` and `package_exports`
in accurate.rs, which call `index_workspace_files` directly.

**Counts (uprobes, one run, TypeScript step only):**

| what | calls |
|---|---|
| `properties::accesses` (property-flow questions) | 791 |
| `FlowHost::workspace_files` | 808 |
| `index_workspace_files` (full walks) | 809 |
| `ensure_indexed_with` | 9,745,469 (~12,000 files per walk) |
| `canonical_path` | 11,578,087 |

Step `3-pre` walks once; the TypeScript step 809 times.

**Cost (perf, TypeScript step window, 18,503 samples):**

- `ignore` walker threads (`ignore::walk::Worker::run`): **31.1%** of samples, of which
  gitignore building/matching ~10%, `statx` ~8%.
- `ensure_indexed_with` over the re-walked list (rayon): **6.8%**.
- So about **38% of the TypeScript step's CPU, roughly 70 CPU-s per run**, is re-listing files
  the analyzer already knows. Whole run: the walker alone is 16.4% of all samples; it runs
  continuously from second 45 to 105.
- The question itself, scanning every file's member accesses by name
  (`properties::accesses` self + filter), is a further **10.6%**.

**Ideas (prefer removing repeat work):**

1. Walk the workspace once per analyzer. After the first full walk, `self.cache.files()` already
   holds every file; files the run writes reach the analyzer through `process_file` /
   `notify_file_processed`. A "walked" flag (or keeping the walk's file list) turns 808 walks into 1.
   Expected: most of the 38% above. It removes work rather than adding a cache layer: the cache it
   would read already exists. Check: dry-run created files still appear (they come through
   `process_file`), and `clear()` resets the flag.
2. While there: the walk callback calls `path.is_file()` (one `statx` per entry) although
   `entry.file_type()` already says whether it is a file. Small, but it is per entry per walk.
3. `accesses()` scans every file's `member_accesses` for one name per question (791 questions x
   ~12k files). `fields.rs` already builds an index of member accesses by name; answering
   `accesses()` from one index built once would delete the per-question scan. Measure after idea 1,
   since the scan is the next biggest item once the walks are gone.

## Hotspot 2: canonicalizing paths on every semantic call

**Before.** Two wrappers canonicalize on every call, with no memo:

```rust
// crates/core/src/confined_semantic.rs
pub fn contains(&self, path: &Path) -> bool {
    resolve(path).is_some_and(|path| path.starts_with(&self.root))  // std::fs::canonicalize
}

// crates/language-core/src/snapshot.rs
fn key(path: &Path) -> PathBuf {
    path.canonicalize().unwrap_or_else(|_| path.to_path_buf())
}
```

`ConfinedProvider` calls `contains` on the input path and on every path in every result it
returns (`get_data_flow`, `get_definition`, `get_call_graph`, `imports`, `importers`, ... via
`Vec::retain`). `snapshot::key` runs on every `get_or_read` (each `snapshot_content`,
`get_definition`, `get_data_flow`). Inside the analyzer, `canonical_path` does memoize, but only
successes (a missing path is canonicalized again each time).

**Counts.** 2,589,000 `std::fs::canonicalize` calls per run (2,147,355 in the TypeScript step,
424,882 in `3-pre`). Each is one glibc `realpath`, about 9 `readlink` syscalls at cal.com's depth.
Callers (steps 0 to `3-pre`, every call recorded):

| caller | share |
|---|---|
| `ConfinedProvider::contains` | 47% |
| `snapshot::key` | 25% |
| sandbox `PendingFiles::presence` | 9% |
| other (jssg runner, `canonical_path` misses, imports) | 19% |

**Cost.** `realpath` and its `readlink`s: 5.2% of the TypeScript step's CPU (`contains` 3.4%,
`snapshot::key` 1.8%), 3.4% of the whole run. Most of it is sys time.

**Ideas.**

1. Canonicalize each distinct path once per run in `ConfinedProvider` (the target does not move
   during a run) and in `snapshot::key`. Better: canonicalize at the edge where a path enters the
   engine, so the inner layers can compare paths as given and both per-call canonicalizations go
   away. The prototype thread should check symlink cases inside the target before choosing.
2. Cache failures in `AccurateAnalyzer::canonical_path` too, or drop it in favour of the same
   edge canonicalization.

## Hotspot 3 (small): tsconfig.json and package.json re-reads

**Before.** cal.com's tsconfigs `extends` an npm package (`@calcom/tsconfig/...`). With no
`node_modules`, oxc_resolver's `load_tsconfig` fails on the `extends` and returns an error.
`Cache::get_tsconfig` only stores a tsconfig that loaded, and `find_tsconfig`'s
`get_or_try_init` does not store errors either, so every resolution from a file under that
package reads and parses the tsconfig again and walks up looking for the extended package.
Separately, `package_manifest`, `declaration_file` and `build_layout`'s `entry_candidates`
read `package.json` files through `read_file`, which has no cache.

**Counts (partial strace, steps 0 to part of 3):** 126,930 tsconfig.json opens
(`apps/web/tsconfig.json` 18,544, `packages/features` 9,989, `packages/ui` 8,739,
`packages/app-store` 8,650) and 297,419 package.json opens (`apps/web/package.json` 20,011).
`read_file` calls: 833,000 per run (820,614 in the TypeScript step). In `3-pre`, half of the
`read_file` calls come from `build_layout`/`entry_candidates` under `resolve_module`, a quarter
from `ensure_indexed_with`, an eighth from `package_manifest`.

**Cost.** Small. Whole-run CPU for tsconfig loading (`resolve_tsconfig`, `TsConfig::parse`,
`get_extended_tsconfig_path`) is ~0.3%; `package_manifest` 0.9%; `resolve_module` in total 1.3%
of the TypeScript step. Most of it is open/read syscalls, which the page cache absorbs.

**Ideas.** Only if it comes cheap: build one tsconfig and one package.json lookup for the run
and share it between the three oxc resolvers (`primary`, `fallback`, `nearest` each have their
own cache today), and remember failed tsconfig loads. Not worth its own change on these numbers.
Note that on an installed checkout (with `node_modules`) the tsconfig cache works and this
re-reading mostly disappears.

## Hotspot 4: entryPoints re-reads package.json for every function

`all_entry_points` (15 calls per run on cal.com) walks the workspace and, for every function,
calls `package_of`, which reads and JSON-parses the nearest `package.json` with no memo:
236,985 `package_of` calls per run, **5.1% of the TypeScript step's CPU** (`package_of` 4.1%).
On n8n this becomes the main cost (58% of CPU once the flow cache is big enough); details and
ideas in PROFILE-ts-n8n.md. Idea: memoize `package_of` per package directory, the way
`build_layouts` already does.

## What did not show up

- **The TypeScript checker**: 0 calls. pqc-audit's TS scripts call `types` (receiver-scan.ts,
  python-results.ts, rust-scan.ts), but `ts_api` needs `typescript@7` in the target's
  `node_modules` or `CODEMOD_TS_API`; neither checkout has it, so `get_type` answers without a
  checker. On an installed checkout this may change; not measured here.
- **Several programs or projects opened**: the analyzer opens no TypeScript "programs". It keeps
  one file cache and three oxc resolvers (`primary` with the root tsconfig, `fallback` with none,
  `nearest` discovering the closest tsconfig). They do not share caches, but the duplicated work
  is the small tsconfig/package.json cost above.
- **`.d.ts` lookups**: `declaration_file` is memoized per module; it did not appear above 0.1%.
- **Regex in the TypeScript step**: 0.3%. The regex cost is in step `2` (candidate scan).

## Suggested order for the prototype thread

1. Walk once per analyzer (hotspot 1, idea 1). Largest, and it deletes work. Measure CPU-s and
   wall on calcom-ny, check the output digest stays `7aa7cf6efd4cae6b`.
2. Canonicalize once per path / at the edge (hotspot 2).
3. Memoize `package_of` per package directory (hotspot 4; large on n8n).
4. Re-profile; then decide on the per-name member-access index (hotspot 1, idea 3), which also
   fixes n8n's flow-cache thrash (PROFILE-ts-n8n.md, cause 1).

## Files

- Bench scripts: `/home/user/bench/scripts/` on this thread's machine (`run.sh`, `norm.py`,
  `steps.py`, plus `perfrun.sh`, `probecallers.sh`). Same as the split thread's bench-scripts.
- Target: cal.com `ae027bb` with `.yarn/releases/yarn-4.12.0.cjs` removed.
