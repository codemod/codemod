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
