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
