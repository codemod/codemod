# Rust callers: conditional analysis

A **view** is rust-analyzer's copy of a workspace with a different set of
`#[cfg]`-gated items visible. A **callers lookup** reports where a function is
called. The provider builds a workspace-wide table for the first lookup and
reuses it. **Peak RSS** is the most physical memory resident in the process
during the run. **CPU time** is user time plus system time, not elapsed time.

## Setup

Base: `2ef30c37560e4b848e916694efbb5790e9b63804`. Apple M4 Pro (14 cores,
48 GiB RAM), macOS 26.5.2, shared build machine. Each trial starts a fresh
provider and process, asks for two function declarations in the same file,
and writes the unmodified serialized results as two JSON lines.

| Checkout | Commit | File | First then second |
| --- | --- | --- | --- |
| rust-lang/regex | `fde4946d4a3cb367338a21493ec91ec7106a12b4` | `src/regex/string.rs` | `is_match`, `find` |
| BurntSushi/memchr | `9a179612d1a534ccd33546b9b21b44cc4ab3dfa6` | `src/memchr.rs` | `memchr`, `memchr2` |
| BurntSushi/aho-corasick | `6c0abf5681bfc30bb9d8f7f52b68a350b436fffa` | `src/ahocorasick.rs` | `is_match`, `find` |

```sh
export CARGO_TARGET_DIR="$PWD/target/own"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
~/.local/bin/cargo-locked build --release --locked -p language-rust --example callers_perf
/usr/bin/time -l "$CARGO_TARGET_DIR/release/examples/callers_perf" \
  "$PWD/target/bench/regex" src/regex/string.rs is_match find > regex.json
```

Use the same checkout path before and after (paths are part of the result).
If the checkouts sit inside the Codemod worktree as above, add an empty
`[workspace]` section to the ignored memchr and aho-corasick copies'
`Cargo.toml` files so Cargo treats them as standalone packages.
Compare stdout byte for byte with `cmp`; wall time and maximum resident
bytes come from macOS `time -l` on stderr. The example also prints first and
second query durations and entry counts separately on stderr. Profiling is
separate from timing. All three checkouts used the provider's offline
manifest fallback (offline Cargo metadata could not resolve dependencies).
These are direct Rust calls, not whole `pqc-audit` runs.

## Profiles and baseline work

It batches all local files **one view at a time** for the callers table and
retains only the resolved call information. Before entering the table build,
it also fetches the original file's facts to see whether the lookup applies.
This step can create *every* view in its few-file mode and ask them about the
file, only for the table builder to drop them all and start again.

The first macOS `sample` captures on the unoptimized regex binary used 10 ms
intervals. 992 samples of the initial 15 s trace and 1,059 samples of a 12 s
trace in the first lazy view contained rust-analyzer's
`crate_local_def_map`, reached via edition detection in `block_impls`.
Loading each of the three cfg inputs itself took just 0.43–0.58 s; the
expensive work is resolving the workspace and dependencies after the load.
In memchr, 1,209 samples in the initial 15 s trace were in that same
definition-map work. These samples count time on stacks, not CPU seconds.

A 15 s `sample` of the release baseline at 10 ms intervals on each repo
caught the first batch as well. The largest single stacks under definition maps had
221 samples (regex) and 190 (memchr); under body type inference they had
413 and 105. The initial database load stack had at most 57 and 73 samples.
These are inclusive stack counts, not disjoint buckets. Constructors in
the release trials typically took 0.12–0.34 s each; processing the files
against a bulk view took about 1.6–7.0 s. The next lookup used the callers
table and took less than 1 ms, with no view rebuild.

On the first lookup, regex loaded **9** cfg databases (3 for the starting
file, then 3 each for its two workspaces); memchr loaded **11** (2 for the
starting file, 9 in bulk across nested workspaces); aho-corasick loaded
**6** (2 for the starting file, 4 in bulk). These counts exclude the
original Cargo database of each workspace.

## What changed

- **Batch the first declaration lookup.** Before, a lookup at a function's
  name or declaration warmed all its lazy views before the table rebuilt
  them. The original file already knows which function the lookup names,
  so go directly to the batch. Lookups whose starting function depends on
  resolving an expression still use the lazy path.
- **Share the unchanged analysis between views.** Before, each bulk view
  discarded its entire database even when the next view changed only a few
  files. Now the batch updates the changed files in the same database, using
  rust-analyzer's own invalidation, and clears the index of block-local
  trait implementations at each switch. Drop the database after at most
  three variants so old memoized results cannot pile up across an arbitrarily
  long sequence. The query order and merge order are unchanged.

Engine code: **73 lines added, 13 removed** (excluding test-only code, the
benchmark, and these notes). The bulk path is simpler to operate: it has one
owned database at a time, one code path for applying a variant, and no new
resident cache; it does add code to bound reuse and invalidate stale facts.
The existing sparse-query path stays in place rather than forcing a whole
workspace scan for a few lookups.

## One-run probes

Each entry is **wall s / CPU s / peak GiB** for one release trial. Wall
time is noisy on this shared machine; CPU time and RSS are better for
comparing probes. All probes below produced the same JSON as the base.

| Probe | Regex | Memchr | Aho-corasick |
| --- | ---: | ---: | ---: |
| Base | 47.50 / 57.91 / 2.131 | 47.40 / 45.20 / 4.774 | 23.61 / 21.62 / 1.853 |
| Batch from first declaration | 28.95 / 57.72 / 1.536 | 40.39 / 43.19 / 4.758 | 23.50 / 18.82 / 1.875 |
| Batch + same database across views | 15.71 / 40.71 / 1.432 | 23.25 / 36.01 / 4.763 | 11.63 / 13.94 / 1.845 |
| Carry one already-warmed database into the batch | 29.49 / 59.49 / 2.143 | 37.36 / 44.85 / 4.826 | 28.65 / 20.56 / 1.883 |
| Build only call facts in conditional views | 30.96 / 59.41 / 2.158 | 49.46 / 47.69 / 4.763 | 21.66 / 21.74 / 1.868 |

Batching alone cut the constructor counts to **6 / 9 / 4**. Updating the
same database cut them further to **2 / 5 / 2**. For example, regex applied
only 30 changed file texts over the second and third variants in each
workspace instead of rewriting all 93 affected files twice. The one-entry
cache saved only one construction per run, didn't reliably save CPU, and
increased memchr's memory. Building just call facts removed extra graph
work but didn't cut CPU on this workload: rust-analyzer still needed its
definition maps and type inference. Neither probe shipped.

A file with no cfg attributes is **not** necessarily unaffected. The existing
`views_answer_the_same_one_at_a_time_and_only_one_is_loaded` case has a
cfg-free `user0.rs` that calls a type alias declared in another file; every
view resolves the same call site to a different backend. Skipping that file
based on its own attributes would drop callers, so this was rejected on
correctness before timing.

## Final results

Three fresh runs per binary per repository, alternating the order between
rounds. Each cell is **wall s / CPU s / peak GiB**. Both queries' raw JSON
matched byte for byte in all 18 runs, including across repetitions of each
binary. SHA-256:

- Regex: `b04d28061290db66cc6283848a1225e21af2c6ab95ea26f0d52ebabcd872ecef`
- Memchr: `0021451f3f3f2b155c6f24771ef9716d8510f0150ec8781f609a4bb3844b4b75`
- Aho-corasick: `ea0eb3c5df4de4b7238e8a061b024af1a6d87e4a4a4abe804e34cf530e61969a`

| Repo | Version | Run 1 | Run 2 | Run 3 | Median |
| --- | --- | ---: | ---: | ---: | ---: |
| Regex | Base | 43.47 / 59.74 / 2.055 | 34.00 / 56.41 / 2.245 | 45.61 / 57.14 / 2.121 | **43.47 / 57.14 / 2.121** |
| | Final | 17.34 / 41.69 / 1.486 | 17.41 / 37.31 / 1.454 | 20.44 / 36.67 / 1.466 | **17.41 / 37.31 / 1.466** |
| Memchr | Base | 33.60 / 47.24 / 4.798 | 39.47 / 46.86 / 4.764 | 41.51 / 47.66 / 4.786 | **39.47 / 47.24 / 4.786** |
| | Final | 24.36 / 35.48 / 4.782 | 27.54 / 34.24 / 4.790 | 22.24 / 36.44 / 4.791 | **24.36 / 35.48 / 4.790** |
| Aho-corasick | Base | 24.09 / 20.62 / 1.869 | 37.54 / 22.06 / 1.856 | 17.18 / 21.54 / 1.911 | **24.09 / 21.54 / 1.869** |
| | Final | 9.44 / 13.86 / 1.841 | 25.86 / 14.65 / 1.839 | 10.44 / 14.06 / 1.838 | **10.44 / 14.06 / 1.839** |

Median first-lookup times: **43.381 → 17.356 s** (regex),
**38.917 → 23.705 s** (memchr), **23.996 → 10.361 s** (aho-corasick).
Memchr's median peak RSS rose by about 4 MiB, within the baseline run-to-run
range; its highest final peak was lower than its highest baseline peak.

Validation: workspace format check, release Clippy for `language-rust`, and
all 72 `language-rust` tests passed. Internal only; no public docs or API
changes.


# Dataflow walk performance

The baseline is `517a4eede`: the bundle speedups (`8b7f3dbad`) plus integration
`06c07e503`, which includes the one-hop dataflow memo fix (`4a881c556`).
The comparison adds only this branch's dataflow-walk changes. There are no
public API, file selection, or walk-depth changes.

An origin walk follows a value back through assignments, imports, calls, and
property accesses. Before, it stored an owned file path and node number for
each visited node and cloned the visited set for isolated sub-walks. Now it
gives each file a number and packs it with the node number into a 64-bit key.
Small sets and traversal stacks stay inline. Isolated sub-walks see the
parent's visited nodes, then undo only the nodes they inserted. Property
lookups borrow names, stream matching stores, and reuse projection buffers.

The production Rust diff adds 185 lines and removes 71 (test code
excluded). It is not shorter overall: one private walk state replaces
the copy-and-discard paths and centralizes branch isolation, but the inline
set and file numbering add code. A plain hashed set would be shorter but
would allocate even for tiny walks; a single linear list would make large
walks pay linear lookup per node. The added machinery is confined to the
walk, not a new shared cache or public layer.

## Setup

Apple M4 Pro, arm64 macOS 26.5.2, Rust 1.97.1. Both binaries were built with
`cargo-locked build --release -p codemod` (private `target/own`, debug
info and incremental compilation disabled for dev/test validation).
The comparison uses a local copy of pqc-audit 2.0.1
(workflow SHA-256 `157817c8da6d65199dc8aad9fe80c0cdfe1718ffca1dfe6674ebd5d016453998`),
so registry fetches are not measured. The same command ran from each clean
pinned checkout:

```sh
env time -l "$bin" workflow run -w "$workflow" --compat 2.1 --target . \
  --no-interactive --dry-run --format jsonl --param output=full
```

| Checkout | Commit |
|---|---|
| kska32/ebooks | `d37305ec12c8ae668011e8d2ed24a01583bf75fe` |
| mxschmitt/action-tmate | `7a47031e0b4a52c4e72f1b5ab2b123f8063a5a67` |
| colinhacks/zod | `9758cb66f47e82328f80ca59974dad0707f9ed48` |
| vuejs/create-vue (TypeScript app) | `857c0d15b0ad76a662cd5105e87742494f106735` |

Three pairs per checkout: before/after, after/before, before/after. CPU is
user plus system CPU time from `time -l`; peak RSS is its maximum resident
set size in MiB. Step 3 is wall time for the main JS/TS audit step from JSONL.
This was a shared machine; use CPU rather than wall time as the primary
comparison, and treat changes comparable to run-to-run spread accordingly.

## Measurements

| Checkout | Variant | CPU s (three runs; median) | Peak RSS MiB (three runs; median) | Step 3 wall s (three runs; median) |
|---|---|---:|---:|---:|
| ebooks | before | 75.71, 83.10, 101.02; **83.10** | 202.4, 203.2, 208.6; **203.2** | 51.90, 59.18, 43.71; **51.90** |
| ebooks | after | 55.11, 53.14, 53.67; **53.67** | 207.1, 202.1, 214.2; **207.1** | 21.85, 24.84, 20.25; **21.85** |
| action-tmate | before | 41.51, 32.29, 32.50; **32.50** | 235.1, 230.8, 227.2; **230.8** | 17.75, 7.33, 6.91; **7.33** |
| action-tmate | after | 48.73, 44.63, 43.44; **44.63** | 237.8, 235.3, 230.2; **235.3** | 14.20, 13.79, 14.09; **14.09** |
| zod | before | 156.06, 212.73, 257.75; **212.73** | 551.1, 539.5, 545.2; **545.2** | 56.38, 111.20, 92.26; **92.26** |
| zod | after | 162.45, 158.49, 198.71; **162.45** | 558.9, 566.0, 546.2; **558.9** | 39.95, 48.98, 63.40; **48.98** |
| create-vue | before | 4.96, 4.78, 4.97; **4.96** | 205.7, 212.1, 206.9; **206.9** | 0.23, 0.50, 0.22; **0.23** |
| create-vue | after | 5.09, 4.95, 4.83; **4.95** | 209.3, 207.6, 207.5; **207.6** | 0.27, 0.21, 0.30; **0.27** |

Ebooks was the clearest win: median CPU fell 35.4%, median step 3
wall time fell 57.9%, and median retired instructions went from 1.216T to
0.772T. Zod median CPU fell 23.6% and instructions fell from 2.041T to
1.818T, but the first CPU pair went the other way and system time varied
widely. Action-tmate regressed in all three CPU pairs (+37.3% by median);
median system time was 15.26 → 25.99 seconds, with nearly identical
instruction counts (464.6B → 463.7B). This is a measured regression under
shared load, not evidence that the engine now does 37% more work there;
a quieter repeat would help distinguish the causes. Create-vue's total CPU
did not move materially. Median peak RSS rose 0.7–13.7 MiB across the
four repos; these runs do not show a peak-memory win.

## Output identity

All runs succeeded with zero failed files and no partial steps. Full
output included findings, coverage, CBOM, per-step results, and report
diffs. For comparison only, remove top-level event fields `ts`, `seq`,
`run_id`, `duration_ms`, and `elapsed_ms`, and discard progress ticks.
Serialize with Python `json.dumps(..., sort_keys=True)`, sort event lines
to ignore inter-worker event order, and join with newline plus a trailing
newline. Nested values and array order remain intact. `cmp` found all six
normalized outputs byte-identical within each checkout.

| Checkout | Unique digests | SHA-256 |
|---|---:|---|
| ebooks | 1 | `69c616f3969418692d57cef0d9040d131332a5c5a3bce2a1d866d7ef7fac42d4` |
| action-tmate | 1 | `27f1a7166979ec21f206d96502a7b2c43dcfc60d46ac65b7d32c78b7af3a3389` |
| zod | 1 | `5e027a28a4a2ea0c5f3562604ea766541dcefc0f56794113041a247c79a4c60d` |
| create-vue | 1 | `dc07fe8d3a84fcbe14bd494495c8d6d78cd2850fbe45d1484c8c708f6bed7ed0` |

## Profiling context

[A0 metering](https://github.com/codemod/codemod/blob/9694e16604713b6b047c36f70f3e4d5fe6dc4412/A0.md)
separately used `CODEMOD_TRACE` and `codemod trace summarize`; its pre-memo
zod sample attributed 55.9 s to one dataflow query. An exploratory macOS
`sample` on ebooks also put more than 99% of step 3 samples in dataflow,
including path hashing and visit-set cloning. Both predate the memo fix, so
neither is the A/B baseline. A post-memo ebooks smoke on this baseline took
94.83 s in step 3, 67.54 s of process CPU, and 215.5 MiB peak RSS, with no
failed files. It is not counted in the three measured pairs.

## Checks

`cargo fmt --check`, strict Clippy on `language-flow` and
`language-javascript` tests, 5 flow tests, 121 JavaScript provider tests
plus 1 doctest, and 43 sandbox semantic tests passed. The private target
reached 6.9 GiB after checks. No product docs changed: this is internal.
