# Why the PQC audits timed out

PQC means post-quantum cryptography. This audit inventories existing public-key cryptography, not vulnerabilities. A **lookup** asks where a name is defined or used, what calls a function, how a value moves (**dataflow**), or what type a value has. **JS** means the audit's JavaScript running in QuickJS; **native** means the engine code it calls. A **binding** is the bridge used to call native code from JS. A **caller index** is the table used to answer “what calls this?”.

**None of the ten finished under ten minutes.** Nine hit the 20-minute cap; claudexor finished in 15m 11s. The main costs were repeated syntax searches and definition lookups in the framework pass, Rust caller-index construction and type inference, and Python caller-index construction and type inference. Project-wide dataflow work was substantial on claudexor but was not what blocked most of the sample.

## Ranked causes

These are **attributed step wall-minutes summed across runs** (195.2 minutes observed), not elapsed time on the Mac, exact self-time by function, or minutes a patch will save. Attribution uses the step interval, A0 timers, and repeated stack evidence together. There is no double counting between rows. Time in a mixed step is grouped with the dominant workload, not all assigned to whichever function topped a sample.

| Rank | Dominant work in the interval | Minutes | Evidence and owner |
|---|---|---:|---|
| 1 | Framework matching: repeated native syntax walks and definition lookups | 126.5 | `3-pre` on migrate, typora_plugin, lossless-cut, strix, django-modern-rest, claudexor, and cypress. About 11.6M completed definitions across these intervals; the slowest was 0.34 s. Samples repeatedly land in `SgNodeRjs::find_all` / tree-sitter traversal, or definition resolution including path normalization and confinement checks. **JSSG binding cost + bundle perf**, plus **new work** to reduce the number of walks/lookups the audit requests. This is not primarily parsing, building the tables for references, or executing JS bytecode. |
| 2 | Rust call graph and type inference | 34.9 | Freenet and rustfs `3d`. Freenet's long `CallerIndex` build took **974.4 s**; a caller query containing that work took **1,048.4 s**. Other threads recorded **6,203.9 worker-seconds** waiting on builds, not extra wall time. Freenet's late samples show call-target selection, source mapping and inference. Rustfs shows native inference and trait solving under `get_call_graph`; late stacks include `CallerIndex`, even though no Rust caller lookup completed in its trace. **Rust view caching + caller-index work**: reuse the same view and narrow what a call index must compute. Measure separately: timed workspace loads were only ~15 s total on Freenet and ~4 s on rustfs, both in worker time; load caching alone is not a 35-minute fix. |
| 3 | Python call graph and type inference | 19.7 | Free-claude-code `3e`. All seven in-step samples (45–1,170 s) show the Python provider building `CallerIndex`, with Ruff/ty type inference below it. Completed definitions in `3e` total only **0.32 worker-s**, so Python definition caching does not address this long call. **New work**: make caller indexing avoid inferring types for files or call sites that cannot contribute. |
| 4 | JS dataflow volume and one expensive caller-index build | 7.6 | Claudexor `3` (5.87 min) collected **2,866 worker-s across 540k dataflow queries**, longest 1.84 s, not one runaway query. That step also logged 3,254 JS workspace-index timing calls (~161 worker-s, 9.7M *listed* file entries, not parses). Strix spent its remaining 1.69 min in `3` after finishing `3-pre`; its 1,170 s sample shows `CallerIndex` with path hashing, parameter projection and origin resolution, while no caller query had returned. **Dataflow file IDs + callers index**: test cheaper lookups and one shared catalog; do not credit file IDs for the unmeasured share of the callers build. |
| — | Other or not attributed | 6.5 | Includes 3.67 min in Rust re-export scanning (`3d-pre`), 2.49 min in initial candidate scanning (`2`), and startup, other small steps, reporting and shutdown. |

The long tail is visible even before profiling: on migrate 39 of 40 framework callbacks completed within ~10 s of process launch; the last ran to the cap. On cypress intermediate progress reached 3,600 of 3,633 by ~51 s and only ended on cancellation. Large bundled files are strong leads: migrate and lossless-cut each carry a 3.78 MB Yarn runtime, typora_plugin has a 2.43 MB minified Marp bundle, django-modern-rest a 3.95 MB minified Scalar bundle, and cypress a 2.17 MB Yarn runtime; strix has a 0.99 MB built viewer asset. A0 does not name unfinished callbacks, so file size and presence are not proof of which exact file was still active. Claudexor is a check against a bundle-only diagnosis: much of its `3-pre` sample is parallel matching and definition work on a mostly TypeScript tree.

## Per-repository measurements

`Cap` means terminated at 1,200 s, including runs that emitted a final canceled step. Parse columns count timed syntax-tree parses, answer-file cache misses, and JS semantic indexing parses, respectively. They count operations, not distinct files; they miss checker-internal parses. Peak RSS is sampled resident RAM for the audit process tree, in MiB; a killed process can miss its true peak.

| Repo | Exact pin | Main language | Tracked files | Audit s | <600 s? | Peak MiB | Parse ops: syntax / answer / JS index |
|---|---|---|---:|---:|:---:|---:|---:|
| graphile/migrate | `2cfadbbdb8865ff86db029d04b406a6c808b52b1` | TypeScript | 99 | 1200.00 (cap) | No | 621.3 | 40 / 44 / 19 |
| obgnail/typora_plugin | `c5cbd65663120d832e3ce23832fa3e421526d3ec` | JavaScript | 386 | 1200.00 (cap) | No | 1113.8 | 196 / 61 / 62 |
| mifi/lossless-cut | `717376cfb3ba172e87a687ee8a29b2f3bd5cca4c` | TypeScript | 394 | 1200.00 (cap) | No | 698.9 | 196 / 159 / 19 |
| usestrix/strix | `0ac7e0ee646a00a29edbd771ef265141e39dc207` | Python | 571 | 1200.00 (cap) | No | 328.2 | 89 / 13 / 0 |
| freenet/freenet-core | `9fcc373139d488395bf9665d56899420d3467a89` | Rust | 1,191 | 1200.00 (cap) | No | 11473.5 | 1,438 / 612 / 39 |
| wemake-services/django-modern-rest | `264b663e9568dcb95a98bfafd7fd7cea70cb873f` | Python | 1,214 | 1200.00 (cap) | No | 1348.6 | 13 / 0 / 0 |
| Alishahryar1/free-claude-code | `c75de5aef096828c8f7bf93b3155c9942cb279a0` | Python | 1,216 | 1200.00 (cap) | No | 567.3 | 37 / 37 / 0 |
| razzant/claudexor | `2d782c92c866ea97c81f02e1620c2c214a7a689b` | TypeScript | 4,235 | 911.11 | No | 3067.4 | 4,691 / 2,627 / 2,637 |
| rustfs/rustfs | `3571808dead931e918609ade9424543206ebb436` | Rust | 4,879 | 1200.00 (cap) | No | 10814.4 | 3,031 / 77 / 0 |
| cypress-io/cypress | `a0564a38a377e4571a9861c2efd75fa0b25f2c3b` | TypeScript | 7,239 | 1200.00 (cap) | No | 1297.5 | 3,633 / 1,089 / 1,136 |

### Step wall seconds

`1` is file listing, `2` candidate scanning, `3-pre` framework matching, `3` JS/TS semantic analysis, `3d-pre` Rust re-exports, `3d` Rust semantic analysis, `3e` Python semantic analysis. `*` means interrupted: an end timer emitted during cancellation, or the interval from step start to the cap if there was no end record. Omitted steps were not reached.

| Repo | Seconds by step, in order |
|---|---|
| migrate | 1: 0.04; 2: 1.96; 3-pre: 1197.18* |
| typora_plugin | 1: 0.08; 2: 2.03; 3-pre: 1197.00* |
| lossless-cut | 1: 0.19; 2: 4.10; 3-pre: ~1194.80* |
| strix | 1: 0.35; 2: 4.27; 3-pre: 1093.28; 3: ~101.18* |
| freenet-core | 1: 0.12; 2: 37.28; 3-pre: 0.23; 3: 0.78; 3d-pre: 59.77; 3d: ~1100.90* |
| django-modern-rest | 1: 0.12; 2: 3.61; 3-pre: ~1195.39* |
| free-claude-code | 1: 0.51; 2: 8.62; 3-pre: 1.59; 3: 4.70; 3d-pre: 0.03; 3d: 0.04; 3e: ~1183.38* |
| claudexor | 1: 1.70; 2: 23.57; 3-pre: 529.18; 3: 352.10; 3d-pre: 0.03; 3d: 0.03; 3e: 0.24; 3f: 0.24; 3g: 1.22; 4: 0.21; 5: <0.01; 6: 0.18; 7: 0.39 |
| rustfs | 1: 0.43; 2: 47.22; 3-pre: 0.05; 3: 0.07; 3d-pre: 160.18; 3d: ~991.20* |
| cypress | 1: 0.52; 2: 16.01; 3-pre: 1182.82* |

### Lookup timers

Cells are **completed calls / total worker-seconds / longest call seconds** from the latest cumulative snapshots, all steps. These are native provider timers, inclusive of work below a call and summed across workers; do not subtract them from wall time to infer JS time. `—` means no completed call was recorded, not that the lookup was never invoked. A0 records a lookup only on return; a killed run can omit the biggest costs. One-hop and transitive callers are included; callees are separate (Freenet added 1,408 Rust callee worker-s).

| Repo | Definitions | References | Callers | Dataflow | Type |
|---|---:|---:|---:|---:|---:|
| migrate | 204,050 / 107.137 / 0.145 | — | — | — | — |
| typora_plugin | 1,644,883 / 351.048 / 0.336 | — | — | — | — |
| lossless-cut | 214,760 / 116.155 / 0.194 | 3 / 0.001 / 0.001 | — | — | — |
| strix | 1,379,587 / 274.054 / 0.186 | — | — | 6 / 0.002 / 0.001 | — |
| freenet-core | 420,828 / 1187.297 / 17.452 | — | 527 / 8522.217 / 1048.381 | 2,538 / 2.063 / 0.208 | 190,666 / 129.553 / 2.621 |
| django-modern-rest | 4,205,542 / 1018.447 / 0.198 | — | — | — | — |
| free-claude-code | 4,600 / 1.289 / 0.027 | — | 222 / 0.234 / 0.048 | 3,439 / 1.469 / 0.066 | 55 / 0.004 / <0.001 |
| claudexor | 1,599,530 / 422.212 / 0.118 | 14 / 0.051 / 0.039 | 13,789 / 43.024 / 1.448 | 540,509 / 2866.234 / 1.841 | 1,615 / 0.333 / 0.030 |
| rustfs | 16,868 / 49.935 / 2.694 | — | — | — | 8,558 / 3.952 / 0.217 |
| cypress | 2,627,836 / 496.659 / 0.129 | 11 / 0.001 / <0.001 | — | — | — |

### JS versus native

A0 does not have exclusive JS/native clocks. The table gives sampled **thread observations** in the longest step of each repo instead of claiming a precise wall-time split. Each macOS `sample` snapshot is ~1 s at 10 ms intervals. The deepest work class on each call path wins; e.g. `JS_CallInternal → find_all → tree cursor` is native, not JS. Known parked threads and trace-sampler paths are left out. Unknown includes runtime frames, unclassified I/O and waits. Multiple working threads can be sampled at the same instant, and the snapshots are unevenly spaced, so do not treat the counts as wall seconds. In particular, Freenet had mixed JS and native activity earlier in `3d` and a native-dominated late interval.

| Repo | Longest step | Snapshots inside step | JS | Native identified | Unclassified |
|---|---|---:|---:|---:|---:|
| migrate | 3-pre | 8 | 2 | 686 | 1391 |
| typora_plugin | 3-pre | 8 | 29 | 1437 | 1386 |
| lossless-cut | 3-pre | 8 | 4 | 1222 | 1388 |
| strix | 3-pre | 7 | 12 | 598 | 1241 |
| freenet-core | 3d | 5 | 939 | 3020 | 1143 |
| django-modern-rest | 3-pre | 8 | 45 | 2735 | 1376 |
| free-claude-code | 3e | 7 | 0 | 585 | 1170 |
| claudexor | 3-pre | 4 | 15 | 4114 | 700 |
| rustfs | 3d | 4 | 0 | 2287 | 650 |
| cypress | 3-pre | 7 | 14 | 1814 | 1187 |

## What to test next

1. **Remove repeated work first.** In `3-pre`, share candidate selection across framework detectors; a negative syntax filter should skip a walk, not skip a file that might contribute findings. Compare the JSSG `findAll` binding and large-JS fixes separately and together. Keep track of small wins: fewer nodes visited, fewer result objects copied, fewer repeated path canonicalizations and fewer text copies. The bundle and binding fixes may hit the same work; do not sum their isolated speedups.
2. **Keep one caller catalog; avoid unnecessary type work.** For Rust, measure the view-cache branch separately from narrower index input, then stack them: share the view rather than retain duplicate materializations. Track actual index build and inference time, not the sum of blocked worker time. For Python, capture the first index build rather than assuming definition caching will help free-claude-code. Report peak memory too: Freenet and rustfs each exceeded 10 GiB, limiting how many runs fit together.
3. **Use compact file IDs and avoid repeat catalog scans.** On claudexor compare `dataflow-fileids`, `callers-index` and the bundle/binding changes alone and stacked; the first two can both avoid path and catalog work. Check lookup counts, wall time and RSS, so a change that moves time out of one counter into another doesn't look like a win. Byte-compare output from completed reruns before crediting any stacked changes.

No performance branch was merged or tested in this measurement: the baseline is the exact integration plus meters. Engine code added/removed in the report commit: **0 / 0**. There is no engine implementation to simplify here; the proposed tests favor removing repeat work and duplicate structures before adding caches.

## Reproduction and limits

- Ten selected timeout pins from the final `23628f17e` sweep (48 total timeouts). The `06c07e503` sweep was paused before producing measurements. This is a targeted sample, not an estimate of all 48; don't compare the earlier sweep's machine or timings directly with the Mac.
- Mac16,7, arm64, 14 logical CPUs, 48 GiB RAM. Release `codemod 2.2.2`, integration `06c07e503` plus A0 `9694e1660` (includes `bab02b373`). The local merge `f4a8e1831` preserved the integration's recursive one-hop dataflow fix `4a881c556`. Build head `b4334070f` only corrects the A0 crate version in `Cargo.lock` after the merge. The metered branch was not pushed. Cargo dependency resolution was offline; the ignored report UI assets were generated using the release workflow's pnpm commands.
- Exact `@codemod/pqc-audit@2.0.1` archive, SHA-256 `4b55b254e77f3d56e0efd0c5466dcf310d3234e9924739e50ddfbd64d4463d00`. Used clean depth-one Mac checkouts, admitted smallest first, at most two active audits. Audit wall time excludes clone and registry fetch. `CODEMOD_TRACE=trace.jsonl codemod workflow run -w <unpacked-archive> -t <checkout> --no-interactive --disable-analytics --format jsonl --param name=<owner/repo>`.
- Per-process stacks were captured at 15, 45, 90, 180, 360, 590, 900 and 1,170 s when still running. At 1,200 s the runner sent `SIGTERM`, then `SIGKILL` if needed, only to the exact PIDs it owned. A0 wrote snapshots every five seconds and at completed step ends. TS type checker was unavailable where requested on sampled JS/TS caller paths; these runs do not measure the cost of a configured TS checker. Other work on the Mac was not isolated, so use the totals for ranking, not precise speedup predictions.
