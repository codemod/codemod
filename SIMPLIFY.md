# Simplify the performance stack

A **cache** keeps previous work so a later lookup can reuse it. A **parse**
turns source text into a syntax tree or facts from that tree. **CPU time**
is user time plus kernel time. **Peak RSS** is the process's highest
resident memory reading.

This is a scratch integration, not the release merge. No memory-admission
changes, new API, or new public docs.

## What is in each build

- **Base** `06c07e503`: integration, including the existing recursive dataflow fix.
- **Combined** `5882a1481`: base + Python definitions `7c6b8959b`, JS reverse
  postings and cross-step reuse `72eba118a`, bundle work `8b7f3dbad`, and
  Rust build-configuration views `498731fb1` (a view is analysis with one
  set of conditional declarations visible).
- **Simplified** `38f66b232`: combined + three small simplification commits.
- **Final** `a540887eb`: simplified + the requested follow-up merge of
  JSSG bindings `b2f8c9f70`, with its second root-string cache removed. This
  build ran in a separate later block, not interleaved with the first three.

## What collapsed

| First-parent commit | Production Rust lines added / removed | Why |
| --- | ---: | --- |
| `05be60db1` Python merge | 72 / 28 | Keep compact bindings instead of re-parsing for every definition lookup. |
| `a16e52075` JS reuse merge | 1218 / 125 | Import/export name lookup tables and cross-step reuse (not all of this is simplification). |
| `f76da45d3` bundle merge | 366 / 66 | Adds runtime string reuse and cheaper positions; excludes the benchmark driver. |
| `5882a1481` Rust view merge | 73 / 13 | Same database for adjacent views instead of rebuilding it each time. |
| `204cda2a3` JS file entries | 27 / 46 | The live index and the next step's pool use the same file record. Move the file map, not a temporary vector of duplicate tuples. Active entries still win over unvalidated pooled ones. Also drop a duplicate import-name helper and one source-string copy before parsing facts into the cache. |
| `b1e9b724d` native whole-file strings | 11 / 5 | A node covering the whole file and `root.source()` use the same key in the bounded QuickJS string cache. Partial spans still use their own keys; WebAssembly retains a distinct document key because its offsets differ. |
| `38f66b232` test counters | 0 / 32 | Python parse and Rust view counters now compile only in tests. Physical source diff is +15/−4; test-only lines are excluded here. |
| `a540887eb` JSSG follow-up | 61 / 204 | One whole-file string cache, no additional traced cache class on each wrapper. Keep the traversal's concrete node-kind filter, write directly into the result array, and route wrappers through one constructor. |

The simplification commits plus the follow-up are **99 added / 287 removed**
production lines relative to Combined, excluding tests. Lines above are
per first-parent diff, not cherry-picked branch totals.

The syntax trees are not interchangeable: the sandbox has tree-sitter
nodes and edit ranges; JS semantics uses OXC to build symbols/flow; Python
module queries keep Ruff binding facts, not another copy of a full Rust or
tree-sitter tree. A QuickJS string is likewise not the pinned Rust source
bytes. Treating any of those as one global parse cache would change ownership,
invalidation or the available facts. Kept the separate semantic facts and
the step snapshot; collapsed only the file-record copies and identical
native JS strings. This keeps the bundle and matcher wins from doing the
same string work twice.

## Reproduction

macOS 26.5.2 (arm64, M4 Pro), Rust 1.97.1; foreground runs only. Build from
each revision with the same report UI build and release flags. No registry
network time in the measured processes. Local pqc-audit **2.0.1** workflow
SHA-256: `157817c8da6d65199dc8aad9fe80c0cdfe1718ffca1dfe6674ebd5d016453998`.

```sh
pnpm install --frozen-lockfile
pnpm --filter codemod-report-ui build
export CARGO_TARGET_DIR="$PWD/target/own"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
~/.local/bin/cargo-locked build --release --offline --locked -p codemod
CI=1 DO_NOT_TRACK=1 RUSTUP_AUTO_INSTALL=0 env time -l "$binary" workflow run \
  -w "$package/workflow.ts" --compat 2.1 --target "$checkout" \
  --no-interactive --dry-run --format jsonl --param output=full
```

Explicit `--compat 2.1` matches the frozen package's manifest (it does not
declare a later engine). This measures the published audit's workload,
not a stand-alone Rust callers query; see `PERF-NOTES.md` for the latter.
All input trees are pinned and no target programs were executed.

| Repository | Exact input revision |
| --- | --- |
| colinhacks/zod | `9758cb66f47e82328f80ca59974dad0707f9ed48` |
| excalidraw/excalidraw | `0d9da45cd4662f75a024acaf31d35f4384b1df40` |
| 0x4m4/hexstrike-ai | `d689933ff579d839c676c82b231f8e98326c5f04` |
| rust-lang/regex | `fde4946d4a3cb367338a21493ec91ec7106a12b4` |
| mxschmitt/action-tmate | `7a47031e0b4a52c4e72f1b5ab2b123f8063a5a67` |

## Measurements

Each cell is **CPU seconds / peak RSS MiB** from macOS `time -l`. Fresh
processes; three runs per build and checkout. The base, combined and
simplified orders were rotated per checkout and round (45 runs). Final
adds 15 more runs.

| Repo | Build | 1 | 2 | 3 | Median |
| --- | --- | ---: | ---: | ---: | ---: |
| zod | Base | 172.79 / 497.8 | 146.25 / 567.3 | 150.90 / 573.7 | **150.90 / 567.3** |
| | Combined | 136.28 / 473.0 | 169.84 / 478.3 | 158.25 / 558.1 | **158.25 / 478.3** |
| | Simplified | 137.38 / 430.8 | 226.44 / 531.4 | 154.58 / 580.3 | **154.58 / 531.4** |
| | Final | 134.56 / 570.4 | 146.53 / 555.7 | 139.64 / 564.2 | **139.64 / 564.2** |
| excalidraw | Base | 931.94 / 861.1 | 741.64 / 871.3 | 754.41 / 908.2 | **754.41 / 871.3** |
| | Combined | 826.44 / 758.8 | 780.62 / 896.7 | 732.21 / 900.6 | **780.62 / 896.7** |
| | Simplified | 1589.13 / 881.4 | 839.46 / 875.2 | 724.53 / 875.0 | **839.46 / 875.2** |
| | Final | 751.99 / 882.4 | 768.84 / 880.8 | 791.30 / 895.1 | **768.84 / 882.4** |
| hexstrike-ai | Base | 86.20 / 417.5 | 78.36 / 411.0 | 76.07 / 415.7 | **78.36 / 415.7** |
| | Combined | 35.48 / 413.4 | 29.59 / 417.2 | 29.79 / 417.5 | **29.79 / 417.2** |
| | Simplified | 36.70 / 423.5 | 27.78 / 419.4 | 29.40 / 421.5 | **29.40 / 421.5** |
| | Final | 23.16 / 416.4 | 22.46 / 417.3 | 22.77 / 419.0 | **22.77 / 417.3** |
| regex | Base | 76.06 / 1604.6 | 69.93 / 1578.8 | 69.91 / 1582.2 | **69.93 / 1582.2** |
| | Combined | 81.80 / 1345.8 | 69.01 / 1593.9 | 68.44 / 1586.3 | **69.01 / 1586.3** |
| | Simplified | 73.92 / 1574.1 | 69.55 / 1606.5 | 69.16 / 1602.2 | **69.55 / 1602.2** |
| | Final | 68.23 / 1597.7 | 68.53 / 1581.6 | 70.52 / 1584.6 | **68.53 / 1584.6** |
| action-tmate | Base | 75.25 / 226.9 | 50.82 / 231.5 | 50.36 / 232.8 | **50.82 / 231.5** |
| | Combined | 38.02 / 225.8 | 24.01 / 228.2 | 25.05 / 227.2 | **25.05 / 227.2** |
| | Simplified | 35.55 / 238.7 | 25.68 / 233.2 | 24.18 / 230.0 | **25.68 / 233.2** |
| | Final | 21.53 / 228.4 | 22.20 / 235.5 | 22.63 / 228.6 | **22.20 / 228.6** |

Action-tmate and hexstrike-ai retained the largest stack wins after
simplification. Final regex and excalidraw are effectively near base in
this audit; no claim of an excalidraw speedup. The simplified excalidraw
median was worse than combined, and its first run used 1,332 s of kernel
CPU versus 588 s in combined while user CPU moved only 239 → 257 s.
Zod had a smaller combined-to-simplified CPU improvement, with some
memory given back. The later JSSG block looks promising on action-tmate,
hexstrike-ai, and zod, but the machine was quieter; these are not isolated
per-commit speedups.

## Output and checks

All **60** successful audit runs had zero failed files and no partial steps.
The full generated report diffs (HTML, findings, coverage and CBOM) matched
byte-for-byte per checkout; the comparison envelopes only sort filenames.
The full JSONL also matched per checkout after removing top-level
`ts`, `seq`, `run_id`, `duration_ms`, `elapsed_ms`, dropping progress
ticks, and sorting event lines/object keys. Nested values and arrays were
not reordered.

Report envelope SHA-256:

- zod: `7e8e02b9ecf1` (prefix)
- excalidraw: `2f970cd3369d` (prefix)
- hexstrike-ai: `4169f2271d72` (prefix)
- regex: `ee3247b31039` (prefix)
- action-tmate: `7804bfdb66a7` (prefix)

Workspace format check and strict release Clippy for JS, Python, Rust and
the sandbox passed. JS/Python/Rust provider tests and the targeted string
test passed (329 checks including doctests); 168 sandbox unit tests passed
on the follow-up. Private build directory peaked at 5.2 GiB and was
removed at the end.
