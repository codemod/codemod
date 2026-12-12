# JS/TS callers index follow-up

A **posting** is a list of locations keyed by what they refer to. A **candidate** is a file that could contribute an answer; the existing resolver still decides what it actually contributes. The **catalog** is the list of script paths walked at step setup.

## Before and after

The previous branch stored caller and incoming-call answers under the resolved function, but built both tables by opening every file's value-flow facts. Independently, asking for the workspace file set retried every catalog path even after every path had already been indexed or recorded as unreadable/unparseable.

- The physical workspace catalog is indexed once per provider, not each time a query asks for the workspace files. Later asks still get the live symbol cache's path set, including dependencies discovered after indexing. Other walkers keep their old behavior. The indexing threads are separate from the query pool so callers waiting on the catalog cannot starve the build.
- Files whose value-flow facts are already known get two small flags. A file can be skipped in the caller build only when it has no functions, explicit calls, or implicit getter call sites (JS/TS has no synthetic host-supplied aliases). The incoming build can skip a file only with no non-JSX calls and no stores through bindings. It still records the original snapshot contents of all workspace files because an argument supplied through a different file can land in a skipped file. Files without flow facts can also be proven empty if the original parse sees only static imports, re-exports without a declaration, or empty statements. All other files keep the old resolver path.
- `importers()` was already keyed by the canonical path returned by the module resolver. It now stores pointers into the forward table instead of copying each record into the reverse table. A lookup walks only the postings of its exact resolved target. This saves storage, not a first workspace pass.

## Where names and module edges are not enough

| Case | What the proof does |
| --- | --- |
| Same-file calls and local aliases | Any call keeps the file; the resolver follows lexical bindings. The declaration's file stays in the caller table even if it makes no calls. |
| Named import, renamed import, re-export, default, or barrel | A file with a call stays in both candidate sets regardless of what the local name is. An intermediate barrel without any call sites need not contribute to the tables; it stays indexed for resolution. |
| Namespace or star exports (including cycles) | A namespace property can name any forwarded export. No exclusion based on the property name or text of an import; normal module resolution still runs. |
| CommonJS or dynamic import | The target can come from an exports object, a promise, or a loader function. No exclusion based on the import syntax or specifier text. |
| Object properties and class members | Computed keys, receivers, inheritance, and mutations need the existing resolver. A writer-only file may still change incoming argument projections, so it is never excluded from that table just for having no calls. |

An importer closure alone is not a complete caller candidate set: a callback passed to a function in another module can be called inside the latter, even if the latter has no path of imports back to the original callback's module. Resolving a conditional return can likewise expose a function with a different name from the one invoked. A narrower cold build needs proofs of where the function's value can flow, including out through arguments, returns, and shared objects. This branch therefore does not promise 10× fewer cold call contributors.

The regression fixture compares complete caller, incoming-flow, and importer answers with candidate pruning disabled. It includes alias/barrel, namespace/star, CommonJS, dynamic, default, same-file, property and class cases, deterministic mixed noise, and a parse error.

## Measurement

Three paired runs per repo, alternating which variant runs first. Both use the same locally instrumented macOS release binary of `c717c2895`; the baseline restores repeated catalog traversal and exhaustive candidate selection. This holds the resolver and the importer representation constant, so the measurements do not isolate the effect of importer compaction. Command: `codemod pqc-audit --target <repo> --no-interactive --dry-run --format jsonl` (`@codemod/pqc-audit` 2.0.1).

**Catalog visits** count paths submitted for indexing, including repeated cache hits. **Caller/incoming contributors** count files selected for call-table construction, including the exhaustive variant's empty files. **Importer visits** count files examined to build the import index, not postings returned by a single lookup. These are visit counts, not unique file counts or a census of all semantic work. CPU is user plus system time; peak **RSS** is maximum resident memory from macOS `time -l`. Neither is the wall-clock duration.

Audit parity compares the normalized JSONL step outcomes and final workflow results plus the unified diffs of the generated report files. Event timestamps, ordered-event sequence numbers, run IDs and timing fields are excluded; the bytes of the diff bodies are retained. An empty report is not a passing comparison.

Medians of three runs per mode on each repository (baseline → changed):

| Repository (commit) | Catalog visits | Caller files | Incoming files | Importer files | CPU (s) | Peak RSS (MiB) | Byte parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | :---: |
| zod (`9758cb6`) | 12,480 → 1,040 | 526 → 526 | 526 → 526 | 526 → 526 | 129.66 → 120.72 | 562.2 → 565.8 | 6/6 |
| excalidraw (`0d9da45`) | 1,323,297 → 1,674 | 845 → 842 | 844 → 840 | 1,689 → 1,689 | 924.05 → 900.22 | 878.5 → 881.5 | 6/6 |
| trpc (`a226cdb`) | 162,176 → 2,534 | 1,337 → 1,323 | 1,337 → 1,323 | 2,675 → 2,675 | 80.76 → 88.32 | 625.1 → 626.7 | 6/6 |
| outline (`53015f4`) | 2,471,058 → 5,132 | 2,588 → 2,586 | 5,176 → 5,172 | 5,176 → 5,176 | 351.48 → 444.93 | 1,037.7 → 1,041.5 | 6/6 |

The 10× goal was **not met**: the biggest reduction in call-table contributors was 14/1,337 (1.05%). Catalog visits fell 12×–791×, mostly removing checks on already-indexed files, not call resolution. CPU varied across repeats on the shared Mac (e.g. baseline outline 312.85–543.72 s); these numbers do not establish a broad CPU or memory improvement.

The zod diagnostic sampled the first 20 sorted files in both call tables. At selection time, 320 of 526 files had no cached proof (indexed before value-flow facts were enabled); all 20 sampled files were in that group. After loading their facts, every sample had non-JSX calls (4 to 358 per file), including files without any local function definitions. Four also had object stores. Missing facts explained the absent proof, but treating those files as empty would still be wrong. `21fca813e` takes the narrow safe win outside those blockers: recognize static import/forward-only modules during the original symbol parse, with no additional parse or name-based inference. The parity test preloads actual barrel and star-export fixtures without flow and checks that both still forward callers correctly.

## Stacked pilot

One run per mode on zod and trpc with `38f66b232` merged into the integration-based A2 branch in a disposable worktree. This stack includes bundle optimization, cached file transfers, shared sandbox strings, and the Rust/Python perf changes from that branch. Baseline restores catalog retries and full call-table scans; middle is `c717c2895` behavior; final adds the static-module proof. All modes use the same compact importer representation.

| Repository | Catalog visits | Caller / incoming files (each) | Importer files | CPU (s) | Peak RSS (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| zod | 12,480 → 1,040 → 1,040 | 526 → 526 → 509 | 526 each | 178.13 → 166.06 → 132.91 | 455.6 → 491.9 → 441.1 |
| trpc | 155,841 → 2,534 → 2,534 | 1,337 → 1,323 → 1,275 | 2,675 each | 77.89 → 87.92 → 109.21 | 647.0 → 617.7 → 656.9 |

All six reports matched their original byte-for-byte references after normalization. Static-module pruning compounds with existing pruning (3.2% fewer contributor files on zod, 4.6% on trpc, vs. full scan); it does not reduce catalog or importer counts. The stacked pilot still removed catalog retries, but CPU and peak memory moved in opposite directions on the two repos. A single round on a shared Mac does not establish a CPU/RSS interaction with the other branches.

## Code and checks

Follow-up against the integration merge (`f1901b88e`): **+117 / −12 engine lines**, excluding tests and test-only switches. The catalog has one indexing pass per provider, and importer records have one owner instead of two copies; the two proof flags add code but reuse the existing parse and symbol record, with no additional cache or resolver. The exhaustive path remains for files where the proof is unavailable.

`cargo fmt --all --check`, `cargo-locked test -p language-flow -p language-javascript` (127 unit, 1 integration, 1 doctest passed; 6 ignored), and touched-crate Clippy with `-D warnings` passed after the proof change. Internal only; no product docs or API changes.
