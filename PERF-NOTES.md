# QuickJS binding performance — pqc-audit 2.0.1

A binding is the Rust implementation of a JavaScript API. CPU time is user time plus kernel time, not elapsed time. Peak RSS is the highest resident memory. GC is QuickJS’s cycle collection; ordinary reference-counted destruction is not necessarily GC.

## What changed

Reuse the converted JavaScript string when the same large, immutable AST root is read repeatedly. Retain at most one string per cache, only after the second read. The private QuickJS class gives every wrapper its own traceable reference to the shared cache. Distinct node and root wrappers stay distinct; it is only the primitive string that is reused. Short/non-root text skips the unnecessary Rust buffer copy on native when tree-sitter lends the bytes. On WASM the size gate uses the native code-unit offsets, rather than a source-wide byte-offset conversion.

Pass concrete matchers through to ast-grep's existing node-kind filter and populate the JavaScript array during traversal, rather than collecting a Rust vector first. Centralize same-tree wrapper construction. The three engine files add 149 and remove 199 lines, excluding 43 test lines. The implementation is smaller overall because it removes repeated lifetime conversion and wrapper setup and a result-collection pass; the one new cache is what eliminates the observed repeated UTF-8 decoding. No public API, permissions, or docs changes.

## Full audit A/B on macOS

Exact base: `06c07e5036401e9157d834ac97a0acefb442c397`. Run the frozen published audit package as a local directory, so no registry/v1 fallback. No target code is executed. Three fresh processes per variant per repository. The initial combined variant interleaved A/B; the final variant consolidates the wrapper construction and was measured in a later block on the same shared Mac. Contention is visible in kernel time; treat cross-repo changes in total CPU as noisy. In particular this does not demonstrate a general speedup.

Build both CLI binaries with `CARGO_TARGET_DIR="$PWD/target/own" CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0 CARGO_PROFILE_RELEASE_DEBUG=line-tables-only cargo-locked build --release -p codemod --locked`. A fresh checkout needs `pnpm --filter codemod-report-ui... install --frozen-lockfile` and `pnpm --filter codemod-report-ui build` first: the original build exited 101 because the release compiler embeds the missing report UI, not because the lock failed.

Run `DISABLE_ANALYTICS=true NO_COLOR=1 <binary> run <local-pqc-audit-2.0.1> --target <pinned-target> --no-interactive --dry-run --format jsonl --param output=full`. On macOS, use `wait4` to read user+system seconds and divide `ru_maxrss` by 2²⁰ for MiB. Each cell below is **CPU seconds / peak MiB**, not wall time.

| Repository | Engine | Run 1 | Run 2 | Run 3 | Median CPU / RSS |
| --- | --- | ---: | ---: | ---: | ---: |
| hexstrike-ai `d689933` | Base | 87.56 / 381.88 | 86.78 / 413.86 | 87.10 / 415.94 | 87.10 / 413.86 |
| | Initial combined | 96.38 / 377.97 | 92.03 / 413.06 | 81.89 / 376.53 | 92.03 / 377.97 |
| | Final | 84.58 / 413.73 | 112.22 / 378.19 | 96.44 / 372.52 | 96.44 / 378.19 |
| action-tmate `7a47031`, minified bundle | Base | 71.82 / 227.75 | 79.82 / 237.62 | 67.46 / 227.36 | 71.82 / 227.75 |
| | Initial combined | 49.89 / 234.61 | 85.70 / 235.19 | 54.42 / 238.41 | 54.42 / 235.19 |
| | Final | 98.12 / 216.05 | 49.06 / 233.39 | 67.23 / 249.64 | 67.23 / 233.39 |
| zod `9758cb6` | Base | 212.70 / 553.73 | 158.13 / 540.62 | 193.03 / 571.59 | 193.03 / 553.73 |
| | Initial combined | 219.69 / 562.11 | 126.46 / 579.33 | 216.89 / 559.23 | 216.89 / 562.11 |
| | Final | 324.85 / 537.89 | 159.09 / 556.30 | 132.34 / 548.53 | 159.09 / 548.53 |

Median user CPU (base → final): hexstrike 71.22 → 67.57 s; action-tmate 43.97 → 31.33 s; zod 93.12 → 90.44 s. The action-tmate win is isolated in the ablations below. The hexstrike and zod changes are small enough in user time and variable enough in kernel time that neither establishes a speedup on its own.

All 27 runs succeeded with no partial steps or failed files. The seven emitted report diffs plus full `run_finished.output` compared byte-for-byte within each repo after dropping only run IDs, timestamps, durations and event sequence numbers. Full findings, coverage and CBOM were included. All normalized event payloads also agreed as multisets, but the asynchronous progress/log interleaving is not byte-identical. SHA-256 for the normalized report-event bytes: hexstrike `24caadc10ed3d45ebac674a50add93fb80c8e8a5ec9aa1d4a213e51ed175d8aa`; action-tmate `2e5fd9deb44f27c04852ac474f9960d81db479bbb347c1c20c6a27bc4e24d3f0`; zod `c4b9b6497c4432245233deabbb4b1069b64172968e96d0b872d3ae2e5a487b13`.

## Profiles

Used `sample $pid 12 3 -mayDie`, starting at the Python step for hexstrike and the JS crypto-facts step for action-tmate and zod. Counts are exclusive best-effort stack classification with known idle frames removed, not measured CPU percentages for the whole run. Inlined wrapper construction cannot be separated from adjacent Rust/JS work when the stack does not show an allocation frame.

| Repository | Active stacks | Pattern compile/match | Tree walk | Wrapper alloc. visible | String conversion | GC | Pure JS / built-ins | Other host / unclear |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| hexstrike-ai | 6147 | 23 | 160 | 0 | 1 | 0 | 834 | 5129 |
| action-tmate | 3411 | 12 | 231 | 0 | 11 | 7 | 111 | 3039 |
| zod | 5948 | 1 | 2 | 0 | 0 | 0 | 11 | 5934 |

Likely host costs: file metadata calls and the Ruff lexer on hexstrike, file metadata and memory compares on action-tmate, and path hashing and allocation/free on zod. QuickJS regex backtracking accounted for 478 sampled hexstrike stacks. Do not push an arbitrary prefilter into the generic bridge: it cannot infer literal semantics for JS regexes, and regex flags, state and matching semantics are observable. That would require a specific caller/API choice. The action-tmate snapshot starts after its most expensive phase (framework prepass), so the ablations are more informative for its root-text hotspot.

## One-at-a-time smoke trials

Action-tmate, same optimized experimental binary, one run per setting, starting from the initial combined changes. All report bytes agreed. The differences in user CPU give direction; one run cannot establish small changes, and kernel time was particularly noisy.

| Trial | User + kernel = CPU seconds | Peak MiB | Decision |
| --- | ---: | ---: | --- |
| Control | 30.86 + 16.06 = 46.91 | 234.38 | Compare below |
| Disable cached root string, still borrow Rust bytes | 46.35 + 31.69 = 78.04 | 237.17 | Retain JS string reuse |
| Disable both string improvements | 43.44 + 11.17 = 54.61 | 245.58 | Borrowing alone was not enough; retained the direct borrowed conversion because it deletes a copy |
| Disable kind prefilter | 34.18 + 19.47 = 53.65 | 230.83 | Retain existing ast-grep filter |
| Restore intermediate result vector | 30.59 + 17.80 = 48.38 | 251.53 | No CPU win isolated; direct array removes the vector |
| Bounded 64-entry compiled pattern/rule cache per Rust thread | 30.69 + 18.78 = 49.47 | 236.91 | No clear benefit; key decoding/comparison is still needed |
| GC threshold 64 MiB | 32.33 + 16.43 = 48.76 | 241.69 | Do not change default |
| JS memory cap 512 MiB | 32.05 + 25.23 = 57.28 | 231.75 | Do not impose an API-visible failure threshold |

Wrapper reuse was ruled out by the observable identity/expando contract, not a full-run timing result. Returning the same wrapper would let JS observe equality and modified properties between independent calls. Boundary batching here is inside existing `findAll` (one array, no intermediate Rust vector). Batching separate user calls needs an API/script change, so was not timed. Cache and prefilter affect different work; the package's own memoized table still calls `program.text()` on each hit, so the cache saves repeated Rust→JS conversion even with package memoization intact. The next section measures how these changes overlap with the other engine branches.

## Combined engine stack

Local-only base `0c8ebc095` merges `498731fb1`, `7c6b8959b`, `72eba118a`, `8b7f3dbad` and `21adea8b0` onto `06c07e503`. The only merge conflict was a notes file. The bundle change `8b7f3dbad` already reuses large node/source strings via a separate runtime LRU. A second root cache duplicates that job. The stacked add-on (`214196c0a`, local only) is just the kind prefilter and direct result array, keeping the stack's existing string cache. Compare three interleaved processes per variant, same report parity checks as above. Each cell is **CPU seconds / peak MiB**. All 18 stacked runs emitted the same report bytes as the original base.

| Repository | Engine | Run 1 | Run 2 | Run 3 | Median CPU / RSS |
| --- | --- | ---: | ---: | ---: | ---: |
| hexstrike-ai | Stack | 29.72 / 417.73 | 29.00 / 401.97 | 27.11 / 419.47 | 29.00 / 417.73 |
| | Stack + add-on | 29.78 / 422.25 | 28.84 / 422.56 | 32.24 / 405.19 | 29.78 / 422.25 |
| action-tmate | Stack | 26.44 / 234.69 | 29.22 / 238.22 | 29.78 / 243.94 | 29.22 / 238.22 |
| | Stack + add-on | 27.29 / 226.50 | 27.10 / 234.97 | 25.08 / 232.56 | 27.10 / 232.56 |
| zod | Stack | 137.22 / 569.08 | 221.40 / 545.70 | 148.39 / 557.84 | 148.39 / 557.84 |
| | Stack + add-on | 136.84 / 507.75 | 166.31 / 501.80 | 145.94 / 567.22 | 145.94 / 507.75 |

Stack → stack + add-on median user CPU seconds: 21.46 → 20.90 hexstrike, 16.68 → 16.25 action-tmate, 83.48 → 83.68 zod. The stack as a whole saves considerably more than the extra binding work. The smaller win to check on a quiet host is action-tmate's reduced traversal and array setup; no CPU win is established on the other targets. Keep one string cache, not both.

## Large-file prepass check

Scoped the unchanged package to Hyperframes `f5ab8f2a`'s `registry/blocks/frost-sequence-camera-orbit/assets/frost.js` (1,605,813 bytes) using `include` and `js` parameters; other source language lists were empty. Both the exact baseline and the standalone final binding build were stopped at 180 seconds in the framework prepass (step 2), before they emitted any report. Baseline used 115.68 CPU seconds and 365.95 MiB peak RSS; final used 96.86 CPU seconds and 367.72 MiB. These are resource totals for incomplete runs, not completion times, proof of a speedup, or output parity. The root string cache did not resolve this tail by itself.

Validation: `cargo fmt --check`, `git diff --check`, and 166 release sandbox unit tests (including Unicode root text across fresh wrappers, captures/traversal order and post-GC access). Product docs and Wish skill docs do not apply to this internal-only change.
