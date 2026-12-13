# Engine performance research (2.2.2)

Base: `dev/2.2.2-integration` at `06c07e503`. Workload: the pqc-audit workflow (`@codemod-models/pqc-audit` 2.0.1, from github.com/devagrawal09/codemod-models at `a1f98378`).

This file has one section per research stream. Section A (the quiet-machine benchmark of the perf branches) is written by the benchmark thread. The other sections are the stream threads' own write-ups, folded in as they landed.

## Words used here

- **CPU time**: user time plus system time, summed over every thread of the process and its children. It counts work done, whatever the number of cores.
- **Wall time**: elapsed time from start to exit, what a person waits for.
- **Peak RSS** (resident set size): the most physical memory the process held at once. Measured with `getrusage(RUSAGE_CHILDREN).ru_maxrss`, since GNU `time` isn't installed on these machines.
- **CPU steal**: time the hypervisor gave one of our virtual CPUs to another guest. High steal means the timings are polluted by neighbours.
- **Median and spread**: each cell is the median of the runs. The spread is half of (max − min) as a percent of the median, shown as ±N%. A ⚠ marks a cell whose full range is over 5%.
- **Interleaved runs**: runs of different binaries alternate (base, A, B, ..., then again in a rotated order) instead of running all of one binary first, so slow drift on the machine hits every binary equally.
- **Byte-identical**: every file under `pqc-report/` and the workflow's final `Output:` line are compared byte for byte with base's run on the same repo. The comparison also strips ISO timestamps and UUIDs, but nothing needed stripping: pqc-audit leaves the date out by default.
- **Engine lines**: lines added and removed in `crates/**/*.rs` against `06c07e503`, leaving out `tests/` folders, `#[cfg(test)]` modules, examples, docs and notes.
- **Step 3**: pqc-audit's main JS/TS step ("library crypto facts by symbols, dataflow, callGraph, entryPoints"). **Step 3-pre** is the step before it ("framework entry points and Koa middleware context flow").
- **Dataflow** (crates/language-flow): answers "where can this value come from?". **Callers**: "who calls this function?". A **provider** is the per-language engine object that answers these questions for one workspace.

## A. Quiet-machine benchmark of the perf branches

### Short version

Every one of the 410 runs (355 on the merged builds, 55 on the old tips) wrote a report byte-identical to base's, before any stripping. Below, "CPU" is the median over 3 to 6 interleaved runs; base's own runs vary by about ±5%, so a change under about 5% is not proven by these numbers.

- **Three clear wins.** bundle-perf takes action-tmate (one bundled `lib/index.js`) from 94 s to 28 s of CPU (−70%). python-definition-perf takes hexstrike-ai from 146 s to 40 s (−73%). jssg-exec-perf takes action-tmate from 94 s to 83 s (−12%), but adds nothing once bundle-perf is in (perf-simplify, which has both, is 28 s like bundle-perf alone). No branch slows any repo outside noise.
- **One medium win with a memory cost.** reverse-postings cuts excalidraw from 225 s to 202 s of CPU and 67 s to 58 s of wall (−13% wall); callers-index on top of it reaches 195 s CPU and 56 s wall (−16% wall). Both raise peak memory by 18 to 25% on every JS repo (zod 332 → 391 MiB, trpc 322 → 400 MiB, excalidraw 553 → 670 MiB), because tables from one step are kept for the next. callers-index's own part on top of reverse-postings is within noise here (−3% CPU on excalidraw).
- **Small, probably real, not proven.** dataflow-fileids' own part on top of bundle-perf: zod 13% less CPU (165 s → 143 s), excalidraw 4% less.
- **No measurable speed change.** rust-view-cache (regex and memchr unchanged; I did not check whether pqc-audit's Rust steps reach the first-lookup path it fixes), py-self-attr-def (a correctness fix), memory-admission (a memory-safety change; memchr may be 5 to 8% slower with it, 420 s vs 388 s, but the run ranges overlap, so that is a lead to check, not a finding).
- **perf-simplify** gets every win above at once: action-tmate 0.30x, hexstrike-ai 0.28x, excalidraw 0.86x CPU (0.84x wall), paramiko 0.86x. On every repo it is within ±4% of the best single branch, so the four merged branches don't get in each other's way. It carries reverse-postings' memory cost (+17 to +25% peak on the JS repos). Its own cleanup commits remove more engine code than they add (+114 −259) with no measurable slowdown.
- **Lines per win.** The best value is python-definition-perf (+72 −28 for −73% on hexstrike-ai) and jssg-exec-perf (a net deletion). bundle-perf costs +367 −67 for −70% on bundled files. reverse-postings is the most code (+1082 −125) for the smallest win (−13% on excalidraw) and the only memory regression, so it is the one where a simpler design is worth looking for first. A guess worth testing, not measured: keep only the reverse "postings" lookup (the part that limits `references()` to files that import the name) and drop the cross-step hand-off that keeps every table alive.
- These match the stacking thread's separate measurements in STACK.md (section F below) on which branch wins where.

### How I measured

- **Machine:** one cloud VM, 4 vCPU (KVM, Intel Xeon @ 2.10 GHz, 1 thread per core), 15 GiB, nothing else running. Load average about 1.0 during runs (the run itself). Steal was 0.1 to 0.3% of CPU per run, recorded per run in `job-a/results.csv`. The VM restarted once (a 14-hour pause for the weekly usage limit); all files and binaries were kept and runs resumed.
- **Binaries:** `cargo build --release --locked -p codemod` (the same command as the release workflow), Rust 1.97.1, one binary per branch.
- **Equal footing:** the first five branches (python-definition-perf, reverse-postings, memory-admission, py-self-attr-def, bundle-perf) and rust-view-cache start at `2ef30c375`, 5 commits before 06c07e503. Those 5 commits include the one-hop dataflow fix `4a881c556`, which alone takes zod from about 550 s to 150 s of CPU. So I merged each of these branches onto 06c07e503 locally (clean merges; memory-admission needed its CHANGELOG.md conflict resolved) and benchmarked the merge, so each table shows only the branch's own change. dataflow-fileids, callers-index, jssg-exec-perf and perf-simplify already contain 06c07e503 and were built at their tips. The merges were not pushed.
- **Command:** `codemod workflow run -w packages/pqc-audit/workflow.ts -t <repo> --allow-dirty`, a real run (not `--dry-run`) that writes `pqc-report/`. Before each run the target is reset with `git checkout -- . && git clean -fdx`. The engine's default compatibility mode applies (pqc-audit 2.0.1 declares no engine, so 2.1 mode).
- **Repos** (shallow clones, Dec 12): action-tmate 7a47031e0b, hexstrike-ai d689933ff5, paramiko e93073265b, memchr 9a179612d1, zod 9758cb66f4, trpc a226cdbe8c, excalidraw 0d9da45cd4, regex fde4946d4a. I used action-tmate rather than ebooks: it is the bundled-JS case (one large `lib/index.js`).
- **Order:** every round runs every binary on one repo before moving to the next repo, and the order of binaries rotates by repo and by round, so no binary always goes first or last.
- **Runs:** 4 interleaved rounds of every binary on every repo (perf-simplify joined from round 2, so it has 3; the old tips have 1 to 2). Then 2 more rounds where a branch claims a small win: the JS branches and perf-simplify on zod, trpc and excalidraw; python-definition-perf, py-self-attr-def and perf-simplify on paramiko; rust-view-cache and perf-simplify on regex, rust-view-cache on memchr; and all 11 binaries on hexstrike-ai. Base ran in every one of those rounds.
- **Noise:** the same binary's CPU time varies about ±5% from run to run, and whole rounds drift: in round 4 every binary was about 12% slower on trpc and 6% on zod. Interleaving spreads that drift over all binaries, but it means a change under about 5% is not proven by these numbers. Nearly every cell is marked ⚠ (full range over 5%) for that reason, base included; rerunning gave more runs, not tighter ones. The summary marks a change in bold only when every branch run lies outside the range of every base run.
- **Identity:** every report file and the final `Output:` line compared byte for byte with base's run on the same repo.
- Telemetry calls to `codemod.gateway.scarf.sh` are refused by this machine's proxy on every run, for every binary, so they cost the same everywhere.

### What each branch changes

Engine lines leave out tests (see "Words used here"). "Simpler?" applies Dev's rule: when things got faster, did the engine code also get simpler?

| branch | tip | engine lines | simpler? |
|---|---|---|---|
| python-definition-perf | 7c6b8959b | +72 −28 | Yes, mostly: two parse-and-search paths become one per-file record read by both, at the price of a small per-provider map. |
| reverse-postings | 72eba118a | +1082 −125 | No: a new layer (kept.rs) that carries analysis between steps, plus stamps that decide when kept tables are still valid. |
| memory-admission | e03006fe4 | +765 −19 | No: new memory accounting (memory.rs) and a shared walk cache (walks.rs). It is about not running out of memory, not speed. |
| py-self-attr-def | 8e51dcf3f | +82 −7 | Not a perf change: a correctness fix (more Python definitions resolve). Included as asked. |
| bundle-perf | 8b7f3dbad | +367 −67 | Partly: linear scans become sorted indexes built on first use, and text comparisons become pointer checks, but the indexes are new code. |
| rust-view-cache | 498731fb1 | +141 −13 | No: keeps unchanged cfg analysis across lookups, which is a new cache. |
| dataflow-fileids | 21adea8b0 | +476 −138 (includes bundle-perf's +367 −67) | Its own part, +109 −71 net of bundle-perf by the branch's notes (+185 −71): one walk state replaces copy-and-discard paths, but an inline set and file numbering add code. |
| callers-index | e9ae5e06f | +1210 −136 (includes reverse-postings) | Its own part on top of reverse-postings is about +128 −11: two skips of repeated scans. |
| jssg-exec-perf | 4d0460275 | +149 −199 | Yes: the only branch with a net deletion. Root text is converted to a QuickJS string once and shared, replacing repeated conversions. |
| perf-simplify | 4d3a64c7a | +1737 −453 (a stack: python-definition-perf, reverse-postings, bundle-perf and rust-view-cache, plus its own commits) | Its own commits on top of that stack are +114 −259: they remove duplicate copies (file records, a second root-text cache, test-only counters), so that part is simpler. The stack underneath keeps the layers listed above. |

Six branches (python-definition-perf, reverse-postings, memory-admission, py-self-attr-def, bundle-perf, rust-view-cache) start at `2ef30c375`, 5 commits before 06c07e503. Those 5 commits include the one-hop dataflow fix `4a881c556` (zod 155 s → 12 s), so timing the tips would credit or blame each branch for that fix. I merged each tip onto 06c07e503 locally (all clean except a CHANGELOG.md conflict on memory-admission, kept as base) and timed those builds. The merges are not pushed. Tip-only timings are in the appendix at the end of this section.

**python-definition-perf.** Before: every Python go-to-definition that ended at an import statement re-parsed the whole importing file with ruff to find the import, and following a re-export chain re-parsed each module on the chain. hexstrike-ai has a 734 KB module, so each of its ~10k lookups paid for a full parse. After: the Python provider keeps, per file, the parsed top-level bindings and every import's bindings, keyed by the file's text (compared by pointer first, then by content). Both lookups read that record. Cleared with the provider.

**reverse-postings.** Before: each pqc-audit step that made a JS semantic provider started from nothing, so every step re-parsed the workspace and rebuilt its tables, and `references()` of an exported symbol searched every file. After: a workspace provider made by the semantic factory hands what it built (symbols, texts, value-flow facts, and the callers, inputs and importers tables) to the next provider for the same root, reused only when the files' text hashes match. References to an exported symbol only search files whose import/re-export "postings" name that export. A second commit lets a provider with types on reuse one with types off.

**memory-admission.** Before: `forEachFile` sized its worker pool by cores only, so a memory-hungry step could run four large isolates at once and exhaust memory. After: the pool is also sized by memory headroom (cgroup limits, `ulimit -v`, MemAvailable) and retires workers when headroom gets short, resource failures (an isolate over its heap budget, a TypeScript checker that dies) fail the step instead of being swallowed, and `forEachFile`/`shard` reuse one walk of the target for the same globs within a step.

**py-self-attr-def.** Before: `self.foo` / `cls.foo` did not resolve to the class's declaration. After: it checks that the receiver really is the method's `self`/`cls` binding and returns the class-body field, method or property. Correctness only.

**bundle-perf.** Before: on large files (bundled JS with ~100k references), each symbol query scanned the whole symbol and reference lists, and each cache check compared the whole file text. After: per-file sorted span indexes, built on first use, find the containing symbol or reference by binary search; the cached text is shared so a later check compares a pointer; the jssg node wrapper reuses text and matchers instead of recomputing them.

**rust-view-cache.** Before: the first Rust callers lookup could build every cfg "view" (rust-analyzer's copy of the workspace for one set of `#[cfg]` flags) to inspect the starting file, then drop them and build them again for the callers table. After: the table build reuses the views it already has and batches callers per view.

**dataflow-fileids.** Built on bundle-perf. Before: an origin walk stored an owned file path plus node number for every visited node and cloned the visited set for sub-walks. After: files get numbers, a visited node is one packed 64-bit key, small sets stay inline, and sub-walks undo their own inserts instead of cloning.

**callers-index.** Built on reverse-postings. Adds: workspace catalog scans done once instead of per lookup, empty call contributions skipped, and "forwarding modules" (files that only re-export, with no calls) recognised before flow indexing.

**jssg-exec-perf.** Before: every jssg call that needed a root's text converted the Rust string into a new QuickJS string. After: a JS-owned cache on the root wrapper converts it once (for roots over 4096 UTF-16 units) and shares it between wrappers.

**perf-simplify.** Dev's stacked branch. It merges python-definition-perf, reverse-postings, bundle-perf and rust-view-cache onto 06c07e503, then: the JS index and the next step's pool share one file record (the file map is moved instead of copied into a temporary list), a whole-file node and `root.source()` share one QuickJS string cache entry, Python parse and Rust view counters compile only in tests, and the jssg-exec-perf change is merged with its second root-text cache removed. Its own SIMPLIFY.md has M4 timings; mine below are on the quiet Linux machine, timed alone against base like every other branch.

### Numbers

#### Summary: branch ÷ base (median)

Below 1.00x means the branch used less. **Bold** marks a change of 3% or more where every branch run is outside the range of every base run; plain numbers are within run-to-run noise.

##### CPU time (user + sys)

| branch | action-tmate | hexstrike-ai | paramiko | memchr | zod | trpc | excalidraw | regex |
|---|---|---|---|---|---|---|---|---|
| python-definition-perf | 1.00x | **0.27x** | 0.90x | 0.99x | 1.00x | 1.03x | 0.99x | 1.00x |
| reverse-postings | 1.00x | 0.99x | 1.08x | 0.99x | 1.00x | 0.95x | 0.90x | 0.99x |
| memory-admission | 1.02x | 0.95x | 1.03x | 1.08x | 0.97x | 1.03x | 0.98x | 1.01x |
| py-self-attr-def | 1.00x | 0.94x | 0.95x | 1.00x | 1.03x | 1.09x | 1.00x | 1.00x |
| bundle-perf | **0.30x** | 0.93x | 0.96x | 0.99x | 1.04x | 0.99x | 0.99x | 0.99x |
| rust-view-cache | 1.00x | 0.97x | 1.04x | 1.03x | 0.94x | 0.98x | 0.95x | 0.99x |
| dataflow-fileids | **0.30x** | 0.94x | 0.96x | 0.99x | 0.91x | 0.96x | 0.95x | 0.99x |
| callers-index | 1.02x | 0.98x | 0.98x | 1.00x | 1.00x | 0.99x | **0.87x** | 1.00x |
| jssg-exec-perf | **0.88x** | 0.99x | 0.99x | 1.03x | 1.02x | 1.03x | 0.97x | 1.00x |
| perf-simplify | **0.30x** | **0.28x** | 0.86x | 0.98x | 0.94x | 0.97x | 0.86x | 0.99x |

##### Wall time

| branch | action-tmate | hexstrike-ai | paramiko | memchr | zod | trpc | excalidraw | regex |
|---|---|---|---|---|---|---|---|---|
| python-definition-perf | 0.99x | **0.27x** | 0.94x | 0.99x | 1.01x | 1.03x | 0.98x | 0.99x |
| reverse-postings | 1.00x | 0.99x | 1.06x | 1.00x | 1.00x | 0.95x | **0.87x** | 1.00x |
| memory-admission | 1.01x | 0.95x | 0.97x | 1.06x | 0.98x | 1.02x | 0.97x | 0.99x |
| py-self-attr-def | 1.00x | 0.94x | 0.96x | 1.00x | 1.03x | 1.10x | 0.99x | 0.98x |
| bundle-perf | **0.29x** | 0.93x | 0.96x | 0.99x | 1.09x | 0.99x | 0.98x | 0.97x |
| rust-view-cache | 1.00x | 0.97x | 1.03x | 1.03x | 0.97x | 0.98x | 0.95x | 0.99x |
| dataflow-fileids | **0.29x** | 0.94x | 0.96x | 1.00x | 0.93x | 0.97x | 0.95x | 0.99x |
| callers-index | 1.02x | 0.98x | 0.97x | 1.00x | 1.04x | 1.00x | **0.84x** | 0.99x |
| jssg-exec-perf | **0.87x** | 0.99x | 0.94x | 1.03x | 1.01x | 1.02x | 0.97x | 1.00x |
| perf-simplify | **0.29x** | **0.28x** | 0.90x | 0.99x | 0.96x | 0.96x | 0.84x | 0.99x |

##### Peak RSS

| branch | action-tmate | hexstrike-ai | paramiko | memchr | zod | trpc | excalidraw | regex |
|---|---|---|---|---|---|---|---|---|
| python-definition-perf | 1.01x | 0.99x | 1.00x | 1.00x | 1.00x | 1.00x | 1.01x | 0.99x |
| reverse-postings | 1.09x | 1.02x | 1.00x | 1.00x | **1.18x** | **1.24x** | **1.21x** | 1.02x |
| memory-admission | 1.05x | 1.02x | 1.00x | 1.00x | 1.01x | 1.00x | 1.01x | 0.99x |
| py-self-attr-def | 1.08x | 1.02x | 1.00x | 1.00x | 1.00x | 1.00x | 1.02x | 1.01x |
| bundle-perf | 1.06x | 1.03x | 1.00x | 1.00x | 1.00x | 1.00x | 0.98x | 0.99x |
| rust-view-cache | 1.05x | 1.02x | 1.00x | 1.00x | 1.00x | 1.00x | 0.99x | 0.99x |
| dataflow-fileids | 0.99x | 1.02x | 1.00x | 1.00x | 0.99x | 1.00x | 0.99x | 1.00x |
| callers-index | 1.07x | 1.02x | 1.00x | 1.00x | **1.15x** | **1.24x** | **1.21x** | 0.99x |
| jssg-exec-perf | 0.93x | 1.02x | 1.00x | 1.00x | 0.99x | 1.00x | 1.00x | 1.01x |
| perf-simplify | **1.13x** | 1.00x | 1.00x | 1.00x | **1.17x** | **1.25x** | **1.20x** | 1.01x |

#### Built-on branches: own part only

dataflow-fileids is built on bundle-perf and callers-index on reverse-postings, so these rows divide by the branch underneath instead of by base. perf-simplify is compared with base above; here it is also divided by the best single branch on each repo.

| comparison | measure | action-tmate | hexstrike-ai | paramiko | memchr | zod | trpc | excalidraw | regex |
|---|---|---|---|---|---|---|---|---|---|
| dataflow-fileids ÷ bundle-perf | CPU | 0.98x | 1.01x | 1.00x | 0.99x | 0.87x | 0.98x | 0.96x | 1.00x |
| dataflow-fileids ÷ bundle-perf | wall | 0.98x | 1.01x | 1.01x | 1.00x | 0.85x | 0.99x | 0.96x | 1.02x |
| dataflow-fileids ÷ bundle-perf | RSS | **0.94x** | 1.00x | 1.00x | 1.00x | 1.00x | 1.00x | 1.01x | 1.01x |
| callers-index ÷ reverse-postings | CPU | 1.02x | 0.98x | 0.91x | 1.01x | 1.00x | 1.04x | 0.97x | 1.01x |
| callers-index ÷ reverse-postings | wall | 1.02x | 0.99x | 0.91x | 1.01x | 1.03x | 1.05x | 0.96x | 0.99x |
| callers-index ÷ reverse-postings | RSS | 0.99x | 1.00x | 1.00x | 1.00x | 0.97x | 1.00x | 1.00x | 0.98x |
| perf-simplify ÷ best single branch | CPU | 1.01x (vs dataflow-fileids) | 1.03x (vs python-definition-perf) | 0.96x (vs python-definition-perf) | 1.00x (vs dataflow-fileids) | 1.04x (vs dataflow-fileids) | 1.03x (vs reverse-postings) | 0.99x (vs callers-index) | 1.00x (vs dataflow-fileids) |
| perf-simplify ÷ best single branch | wall | 1.02x (vs dataflow-fileids) | 1.03x (vs python-definition-perf) | 0.96x (vs python-definition-perf) | 1.00x (vs python-definition-perf) | 1.04x (vs dataflow-fileids) | 1.01x (vs reverse-postings) | 1.00x (vs callers-index) | 1.02x (vs bundle-perf) |

#### Per-branch tables

Each cell: median, then ± half the range as a percent of the median (⚠ when the full range is over 5%). n is runs for base/branch.

##### python-definition-perf vs base

| repo | n | CPU s base | CPU s branch | wall s base | wall s branch | peak RSS MiB base | peak RSS MiB branch |
|---|---|---|---|---|---|---|---|
| action-tmate | 5/3 | 94.1 ±3% ⚠ | 93.9 (1.00x) ±1% | 94.7 ±3% ⚠ | 93.7 (0.99x) ±2% | 161.6 ±10% ⚠ | 163.6 (1.01x) ±8% ⚠ |
| hexstrike-ai | 6/5 | 145.9 ±12% ⚠ | 40.0 (0.27x) ±13% ⚠ | 130.7 ±13% ⚠ | 35.5 (0.27x) ±12% ⚠ | 343.9 ±2% | 340.6 (0.99x) ±1% |
| paramiko | 6/5 | 25.5 ±11% ⚠ | 23.0 (0.90x) ±9% ⚠ | 11.9 ±10% ⚠ | 11.1 (0.94x) ±7% ⚠ | 339.1 ±1% | 337.9 (1.00x) ±1% |
| memchr | 6/3 | 387.8 ±4% ⚠ | 383.5 (0.99x) ±3% ⚠ | 351.8 ±3% ⚠ | 348.6 (0.99x) ±2% | 4565.6 ±0% | 4565.0 (1.00x) ±0% |
| zod | 6/3 | 157.8 ±8% ⚠ | 158.4 (1.00x) ±4% ⚠ | 64.2 ±12% ⚠ | 64.7 (1.01x) ±3% ⚠ | 332.3 ±1% | 331.9 (1.00x) ±3% ⚠ |
| trpc | 6/3 | 63.0 ±8% ⚠ | 65.0 (1.03x) ±11% ⚠ | 20.4 ±7% ⚠ | 20.9 (1.03x) ±10% ⚠ | 321.5 ±1% | 321.4 (1.00x) ±2% |
| excalidraw | 6/3 | 224.9 ±6% ⚠ | 222.2 (0.99x) ±11% ⚠ | 67.0 ±6% ⚠ | 65.8 (0.98x) ±10% ⚠ | 553.1 ±2% | 557.2 (1.01x) ±1% |
| regex | 6/3 | 81.6 ±2% | 81.2 (1.00x) ±1% | 30.0 ±4% ⚠ | 29.6 (0.99x) ±1% | 1469.0 ±2% | 1459.2 (0.99x) ±1% |

##### reverse-postings vs base

| repo | n | CPU s base | CPU s branch | wall s base | wall s branch | peak RSS MiB base | peak RSS MiB branch |
|---|---|---|---|---|---|---|---|
| action-tmate | 5/3 | 94.1 ±3% ⚠ | 94.1 (1.00x) ±3% ⚠ | 94.7 ±3% ⚠ | 94.5 (1.00x) ±2% | 161.6 ±10% ⚠ | 175.5 (1.09x) ±4% ⚠ |
| hexstrike-ai | 6/5 | 145.9 ±12% ⚠ | 144.9 (0.99x) ±6% ⚠ | 130.7 ±13% ⚠ | 129.7 (0.99x) ±6% ⚠ | 343.9 ±2% | 351.4 (1.02x) ±2% |
| paramiko | 6/3 | 25.5 ±11% ⚠ | 27.4 (1.08x) ±7% ⚠ | 11.9 ±10% ⚠ | 12.6 (1.06x) ±6% ⚠ | 339.1 ±1% | 338.6 (1.00x) ±2% |
| memchr | 6/3 | 387.8 ±4% ⚠ | 385.7 (0.99x) ±4% ⚠ | 351.8 ±3% ⚠ | 350.7 (1.00x) ±4% ⚠ | 4565.6 ±0% | 4565.9 (1.00x) ±0% |
| zod | 6/5 | 157.8 ±8% ⚠ | 157.1 (1.00x) ±5% ⚠ | 64.2 ±12% ⚠ | 64.5 (1.00x) ±5% ⚠ | 332.3 ±1% | 391.4 (1.18x) ±3% ⚠ |
| trpc | 6/5 | 63.0 ±8% ⚠ | 59.6 (0.95x) ±13% ⚠ | 20.4 ±7% ⚠ | 19.4 (0.95x) ±13% ⚠ | 321.5 ±1% | 399.5 (1.24x) ±2% |
| excalidraw | 6/5 | 224.9 ±6% ⚠ | 201.6 (0.90x) ±6% ⚠ | 67.0 ±6% ⚠ | 58.5 (0.87x) ±6% ⚠ | 553.1 ±2% | 669.5 (1.21x) ±1% |
| regex | 6/3 | 81.6 ±2% | 81.1 (0.99x) ±2% | 30.0 ±4% ⚠ | 29.9 (1.00x) ±1% | 1469.0 ±2% | 1492.6 (1.02x) ±1% |

##### memory-admission vs base

| repo | n | CPU s base | CPU s branch | wall s base | wall s branch | peak RSS MiB base | peak RSS MiB branch |
|---|---|---|---|---|---|---|---|
| action-tmate | 5/3 | 94.1 ±3% ⚠ | 96.2 (1.02x) ±5% ⚠ | 94.7 ±3% ⚠ | 96.0 (1.01x) ±5% ⚠ | 161.6 ±10% ⚠ | 170.1 (1.05x) ±7% ⚠ |
| hexstrike-ai | 6/5 | 145.9 ±12% ⚠ | 139.1 (0.95x) ±8% ⚠ | 130.7 ±13% ⚠ | 124.4 (0.95x) ±7% ⚠ | 343.9 ±2% | 349.2 (1.02x) ±4% ⚠ |
| paramiko | 6/3 | 25.5 ±11% ⚠ | 26.3 (1.03x) ±7% ⚠ | 11.9 ±10% ⚠ | 11.5 (0.97x) ±2% | 339.1 ±1% | 340.1 (1.00x) ±1% |
| memchr | 6/3 | 387.8 ±4% ⚠ | 420.0 (1.08x) ±3% ⚠ | 351.8 ±3% ⚠ | 373.3 (1.06x) ±3% ⚠ | 4565.6 ±0% | 4565.8 (1.00x) ±0% |
| zod | 6/3 | 157.8 ±8% ⚠ | 152.9 (0.97x) ±6% ⚠ | 64.2 ±12% ⚠ | 62.9 (0.98x) ±6% ⚠ | 332.3 ±1% | 336.1 (1.01x) ±2% |
| trpc | 6/3 | 63.0 ±8% ⚠ | 64.8 (1.03x) ±9% ⚠ | 20.4 ±7% ⚠ | 20.7 (1.02x) ±9% ⚠ | 321.5 ±1% | 321.8 (1.00x) ±2% |
| excalidraw | 6/3 | 224.9 ±6% ⚠ | 221.2 (0.98x) ±3% ⚠ | 67.0 ±6% ⚠ | 65.2 (0.97x) ±3% ⚠ | 553.1 ±2% | 557.6 (1.01x) ±1% |
| regex | 6/3 | 81.6 ±2% | 82.1 (1.01x) ±1% | 30.0 ±4% ⚠ | 29.7 (0.99x) ±1% | 1469.0 ±2% | 1460.6 (0.99x) ±1% |

##### py-self-attr-def vs base

| repo | n | CPU s base | CPU s branch | wall s base | wall s branch | peak RSS MiB base | peak RSS MiB branch |
|---|---|---|---|---|---|---|---|
| action-tmate | 5/3 | 94.1 ±3% ⚠ | 94.5 (1.00x) ±2% | 94.7 ±3% ⚠ | 94.4 (1.00x) ±2% | 161.6 ±10% ⚠ | 174.2 (1.08x) ±10% ⚠ |
| hexstrike-ai | 6/5 | 145.9 ±12% ⚠ | 136.9 (0.94x) ±4% ⚠ | 130.7 ±13% ⚠ | 122.6 (0.94x) ±4% ⚠ | 343.9 ±2% | 349.5 (1.02x) ±3% ⚠ |
| paramiko | 6/5 | 25.5 ±11% ⚠ | 24.2 (0.95x) ±14% ⚠ | 11.9 ±10% ⚠ | 11.4 (0.96x) ±10% ⚠ | 339.1 ±1% | 338.9 (1.00x) ±2% |
| memchr | 6/3 | 387.8 ±4% ⚠ | 387.9 (1.00x) ±8% ⚠ | 351.8 ±3% ⚠ | 353.0 (1.00x) ±8% ⚠ | 4565.6 ±0% | 4567.2 (1.00x) ±0% |
| zod | 6/3 | 157.8 ±8% ⚠ | 162.7 (1.03x) ±11% ⚠ | 64.2 ±12% ⚠ | 66.2 (1.03x) ±24% ⚠ | 332.3 ±1% | 333.9 (1.00x) ±3% ⚠ |
| trpc | 6/3 | 63.0 ±8% ⚠ | 68.8 (1.09x) ±11% ⚠ | 20.4 ±7% ⚠ | 22.3 (1.10x) ±9% ⚠ | 321.5 ±1% | 320.9 (1.00x) ±2% |
| excalidraw | 6/3 | 224.9 ±6% ⚠ | 224.7 (1.00x) ±3% ⚠ | 67.0 ±6% ⚠ | 66.6 (0.99x) ±3% ⚠ | 553.1 ±2% | 564.9 (1.02x) ±1% |
| regex | 6/3 | 81.6 ±2% | 81.5 (1.00x) ±2% | 30.0 ±4% ⚠ | 29.4 (0.98x) ±2% | 1469.0 ±2% | 1481.5 (1.01x) ±0% |

##### bundle-perf vs base

| repo | n | CPU s base | CPU s branch | wall s base | wall s branch | peak RSS MiB base | peak RSS MiB branch |
|---|---|---|---|---|---|---|---|
| action-tmate | 5/3 | 94.1 ±3% ⚠ | 28.6 (0.30x) ±4% ⚠ | 94.7 ±3% ⚠ | 27.8 (0.29x) ±3% ⚠ | 161.6 ±10% ⚠ | 171.2 (1.06x) ±5% ⚠ |
| hexstrike-ai | 6/5 | 145.9 ±12% ⚠ | 135.9 (0.93x) ±5% ⚠ | 130.7 ±13% ⚠ | 122.0 (0.93x) ±5% ⚠ | 343.9 ±2% | 354.0 (1.03x) ±4% ⚠ |
| paramiko | 6/3 | 25.5 ±11% ⚠ | 24.5 (0.96x) ±1% | 11.9 ±10% ⚠ | 11.3 (0.96x) ±0% | 339.1 ±1% | 339.2 (1.00x) ±1% |
| memchr | 6/3 | 387.8 ±4% ⚠ | 385.2 (0.99x) ±4% ⚠ | 351.8 ±3% ⚠ | 349.6 (0.99x) ±4% ⚠ | 4565.6 ±0% | 4563.4 (1.00x) ±0% |
| zod | 6/5 | 157.8 ±8% ⚠ | 164.8 (1.04x) ±11% ⚠ | 64.2 ±12% ⚠ | 69.8 (1.09x) ±19% ⚠ | 332.3 ±1% | 330.7 (1.00x) ±2% |
| trpc | 6/5 | 63.0 ±8% ⚠ | 62.1 (0.99x) ±9% ⚠ | 20.4 ±7% ⚠ | 20.1 (0.99x) ±9% ⚠ | 321.5 ±1% | 321.2 (1.00x) ±2% |
| excalidraw | 6/5 | 224.9 ±6% ⚠ | 221.9 (0.99x) ±4% ⚠ | 67.0 ±6% ⚠ | 65.8 (0.98x) ±4% ⚠ | 553.1 ±2% | 542.3 (0.98x) ±1% |
| regex | 6/3 | 81.6 ±2% | 80.6 (0.99x) ±2% | 30.0 ±4% ⚠ | 29.1 (0.97x) ±2% | 1469.0 ±2% | 1458.8 (0.99x) ±0% |

##### rust-view-cache vs base

| repo | n | CPU s base | CPU s branch | wall s base | wall s branch | peak RSS MiB base | peak RSS MiB branch |
|---|---|---|---|---|---|---|---|
| action-tmate | 5/3 | 94.1 ±3% ⚠ | 94.4 (1.00x) ±3% ⚠ | 94.7 ±3% ⚠ | 94.4 (1.00x) ±3% ⚠ | 161.6 ±10% ⚠ | 170.1 (1.05x) ±3% ⚠ |
| hexstrike-ai | 6/5 | 145.9 ±12% ⚠ | 141.7 (0.97x) ±6% ⚠ | 130.7 ±13% ⚠ | 126.9 (0.97x) ±7% ⚠ | 343.9 ±2% | 352.0 (1.02x) ±2% |
| paramiko | 6/3 | 25.5 ±11% ⚠ | 26.5 (1.04x) ±5% ⚠ | 11.9 ±10% ⚠ | 12.2 (1.03x) ±5% ⚠ | 339.1 ±1% | 338.5 (1.00x) ±0% |
| memchr | 6/5 | 387.8 ±4% ⚠ | 400.1 (1.03x) ±9% ⚠ | 351.8 ±3% ⚠ | 361.4 (1.03x) ±9% ⚠ | 4565.6 ±0% | 4565.3 (1.00x) ±0% |
| zod | 6/3 | 157.8 ±8% ⚠ | 148.1 (0.94x) ±8% ⚠ | 64.2 ±12% ⚠ | 62.5 (0.97x) ±8% ⚠ | 332.3 ±1% | 331.3 (1.00x) ±1% |
| trpc | 6/3 | 63.0 ±8% ⚠ | 62.0 (0.98x) ±13% ⚠ | 20.4 ±7% ⚠ | 19.9 (0.98x) ±12% ⚠ | 321.5 ±1% | 322.0 (1.00x) ±1% |
| excalidraw | 6/3 | 224.9 ±6% ⚠ | 212.9 (0.95x) ±6% ⚠ | 67.0 ±6% ⚠ | 63.5 (0.95x) ±5% ⚠ | 553.1 ±2% | 550.2 (0.99x) ±0% |
| regex | 6/5 | 81.6 ±2% | 80.9 (0.99x) ±3% ⚠ | 30.0 ±4% ⚠ | 29.8 (0.99x) ±3% ⚠ | 1469.0 ±2% | 1460.6 (0.99x) ±1% |

##### dataflow-fileids vs base

| repo | n | CPU s base | CPU s branch | wall s base | wall s branch | peak RSS MiB base | peak RSS MiB branch |
|---|---|---|---|---|---|---|---|
| action-tmate | 5/3 | 94.1 ±3% ⚠ | 28.0 (0.30x) ±2% | 94.7 ±3% ⚠ | 27.2 (0.29x) ±2% | 161.6 ±10% ⚠ | 160.6 (0.99x) ±3% ⚠ |
| hexstrike-ai | 6/5 | 145.9 ±12% ⚠ | 137.4 (0.94x) ±8% ⚠ | 130.7 ±13% ⚠ | 123.4 (0.94x) ±8% ⚠ | 343.9 ±2% | 352.4 (1.02x) ±2% |
| paramiko | 6/3 | 25.5 ±11% ⚠ | 24.5 (0.96x) ±6% ⚠ | 11.9 ±10% ⚠ | 11.4 (0.96x) ±6% ⚠ | 339.1 ±1% | 339.5 (1.00x) ±0% |
| memchr | 6/3 | 387.8 ±4% ⚠ | 382.4 (0.99x) ±0% | 351.8 ±3% ⚠ | 350.5 (1.00x) ±1% | 4565.6 ±0% | 4566.5 (1.00x) ±0% |
| zod | 6/5 | 157.8 ±8% ⚠ | 143.0 (0.91x) ±4% ⚠ | 64.2 ±12% ⚠ | 59.6 (0.93x) ±4% ⚠ | 332.3 ±1% | 329.9 (0.99x) ±3% ⚠ |
| trpc | 6/5 | 63.0 ±8% ⚠ | 60.7 (0.96x) ±9% ⚠ | 20.4 ±7% ⚠ | 19.8 (0.97x) ±8% ⚠ | 321.5 ±1% | 320.3 (1.00x) ±0% |
| excalidraw | 6/5 | 224.9 ±6% ⚠ | 212.7 (0.95x) ±5% ⚠ | 67.0 ±6% ⚠ | 63.3 (0.95x) ±5% ⚠ | 553.1 ±2% | 549.9 (0.99x) ±1% |
| regex | 6/3 | 81.6 ±2% | 80.6 (0.99x) ±5% ⚠ | 30.0 ±4% ⚠ | 29.5 (0.99x) ±4% ⚠ | 1469.0 ±2% | 1468.8 (1.00x) ±1% |

##### callers-index vs base

| repo | n | CPU s base | CPU s branch | wall s base | wall s branch | peak RSS MiB base | peak RSS MiB branch |
|---|---|---|---|---|---|---|---|
| action-tmate | 5/3 | 94.1 ±3% ⚠ | 96.3 (1.02x) ±3% ⚠ | 94.7 ±3% ⚠ | 96.1 (1.02x) ±3% ⚠ | 161.6 ±10% ⚠ | 172.9 (1.07x) ±0% |
| hexstrike-ai | 6/5 | 145.9 ±12% ⚠ | 142.5 (0.98x) ±16% ⚠ | 130.7 ±13% ⚠ | 128.6 (0.98x) ±16% ⚠ | 343.9 ±2% | 350.0 (1.02x) ±2% |
| paramiko | 6/3 | 25.5 ±11% ⚠ | 25.0 (0.98x) ±2% | 11.9 ±10% ⚠ | 11.5 (0.97x) ±3% ⚠ | 339.1 ±1% | 338.7 (1.00x) ±0% |
| memchr | 6/3 | 387.8 ±4% ⚠ | 388.1 (1.00x) ±1% | 351.8 ±3% ⚠ | 352.7 (1.00x) ±1% | 4565.6 ±0% | 4565.3 (1.00x) ±0% |
| zod | 6/5 | 157.8 ±8% ⚠ | 157.2 (1.00x) ±7% ⚠ | 64.2 ±12% ⚠ | 66.8 (1.04x) ±9% ⚠ | 332.3 ±1% | 381.4 (1.15x) ±1% |
| trpc | 6/5 | 63.0 ±8% ⚠ | 62.1 (0.99x) ±8% ⚠ | 20.4 ±7% ⚠ | 20.5 (1.00x) ±9% ⚠ | 321.5 ±1% | 398.1 (1.24x) ±1% |
| excalidraw | 6/5 | 224.9 ±6% ⚠ | 194.8 (0.87x) ±5% ⚠ | 67.0 ±6% ⚠ | 56.1 (0.84x) ±6% ⚠ | 553.1 ±2% | 667.2 (1.21x) ±1% |
| regex | 6/3 | 81.6 ±2% | 81.5 (1.00x) ±8% ⚠ | 30.0 ±4% ⚠ | 29.7 (0.99x) ±7% ⚠ | 1469.0 ±2% | 1457.5 (0.99x) ±2% |

##### jssg-exec-perf vs base

| repo | n | CPU s base | CPU s branch | wall s base | wall s branch | peak RSS MiB base | peak RSS MiB branch |
|---|---|---|---|---|---|---|---|
| action-tmate | 5/3 | 94.1 ±3% ⚠ | 83.2 (0.88x) ±2% | 94.7 ±3% ⚠ | 82.8 (0.87x) ±2% | 161.6 ±10% ⚠ | 149.9 (0.93x) ±5% ⚠ |
| hexstrike-ai | 6/5 | 145.9 ±12% ⚠ | 143.7 (0.99x) ±8% ⚠ | 130.7 ±13% ⚠ | 129.6 (0.99x) ±8% ⚠ | 343.9 ±2% | 349.8 (1.02x) ±1% |
| paramiko | 6/3 | 25.5 ±11% ⚠ | 25.3 (0.99x) ±5% ⚠ | 11.9 ±10% ⚠ | 11.1 (0.94x) ±2% | 339.1 ±1% | 339.2 (1.00x) ±0% |
| memchr | 6/3 | 387.8 ±4% ⚠ | 398.3 (1.03x) ±3% ⚠ | 351.8 ±3% ⚠ | 360.7 (1.03x) ±2% | 4565.6 ±0% | 4562.7 (1.00x) ±0% |
| zod | 6/5 | 157.8 ±8% ⚠ | 160.3 (1.02x) ±4% ⚠ | 64.2 ±12% ⚠ | 64.8 (1.01x) ±3% ⚠ | 332.3 ±1% | 327.5 (0.99x) ±2% |
| trpc | 6/5 | 63.0 ±8% ⚠ | 65.0 (1.03x) ±6% ⚠ | 20.4 ±7% ⚠ | 20.8 (1.02x) ±6% ⚠ | 321.5 ±1% | 321.7 (1.00x) ±0% |
| excalidraw | 6/5 | 224.9 ±6% ⚠ | 218.2 (0.97x) ±4% ⚠ | 67.0 ±6% ⚠ | 65.1 (0.97x) ±4% ⚠ | 553.1 ±2% | 551.5 (1.00x) ±1% |
| regex | 6/3 | 81.6 ±2% | 81.7 (1.00x) ±2% | 30.0 ±4% ⚠ | 30.1 (1.00x) ±1% | 1469.0 ±2% | 1484.7 (1.01x) ±0% |

##### perf-simplify vs base

| repo | n | CPU s base | CPU s branch | wall s base | wall s branch | peak RSS MiB base | peak RSS MiB branch |
|---|---|---|---|---|---|---|---|
| action-tmate | 5/3 | 94.1 ±3% ⚠ | 28.1 (0.30x) ±2% | 94.7 ±3% ⚠ | 27.7 (0.29x) ±1% | 161.6 ±10% ⚠ | 182.6 (1.13x) ±1% |
| hexstrike-ai | 6/5 | 145.9 ±12% ⚠ | 41.3 (0.28x) ±9% ⚠ | 130.7 ±13% ⚠ | 36.5 (0.28x) ±9% ⚠ | 343.9 ±2% | 342.7 (1.00x) ±1% |
| paramiko | 6/5 | 25.5 ±11% ⚠ | 22.0 (0.86x) ±9% ⚠ | 11.9 ±10% ⚠ | 10.7 (0.90x) ±9% ⚠ | 339.1 ±1% | 337.9 (1.00x) ±0% |
| memchr | 6/3 | 387.8 ±4% ⚠ | 381.9 (0.98x) ±1% | 351.8 ±3% ⚠ | 347.0 (0.99x) ±1% | 4565.6 ±0% | 4565.5 (1.00x) ±0% |
| zod | 6/5 | 157.8 ±8% ⚠ | 148.4 (0.94x) ±10% ⚠ | 64.2 ±12% ⚠ | 61.9 (0.96x) ±18% ⚠ | 332.3 ±1% | 387.5 (1.17x) ±2% |
| trpc | 6/5 | 63.0 ±8% ⚠ | 61.3 (0.97x) ±6% ⚠ | 20.4 ±7% ⚠ | 19.5 (0.96x) ±6% ⚠ | 321.5 ±1% | 403.1 (1.25x) ±0% |
| excalidraw | 6/5 | 224.9 ±6% ⚠ | 193.0 (0.86x) ±9% ⚠ | 67.0 ±6% ⚠ | 56.3 (0.84x) ±8% ⚠ | 553.1 ±2% | 665.3 (1.20x) ±1% |
| regex | 6/5 | 81.6 ±2% | 80.5 (0.99x) ±3% ⚠ | 30.0 ±4% ⚠ | 29.7 (0.99x) ±2% | 1469.0 ±2% | 1480.9 (1.01x) ±1% |

#### Appendix: branch tips without the 06c07e503 merge

Round-1 and round-2 runs of five of those branches built at their own tips (rust-view-cache was only timed merged) (based on `2ef30c375`). CPU seconds, median. The zod column shows the dataflow fix `4a881c556` that these tips lack, not the branches' own work.

| binary | action-tmate | hexstrike-ai | paramiko | memchr | zod | trpc | excalidraw | regex |
|---|---|---|---|---|---|---|---|---|
| base (06c07e503) | 94 | 146 | 26 | 388 | 158 | 63 | 225 | 82 |
| tip of python-definition-perf | 95 | 44 | 28 | 430 | 554 | 67 | 242 | 84 |
| tip of reverse-postings | 95 | 146 | 30 | 397 | 552 | 62 | 216 | 90 |
| tip of memory-admission | 93 | 158 | 30 | 419 | 568 | 63 | 232 | 85 |
| tip of py-self-attr-def | 93 | 165 | 28 | 426 | 550 | 66 | 231 | 81 |
| tip of bundle-perf | 29 | 158 | 28 | 414 | 549 | 68 | 224 | 85 |

---

## B. Warm second run (stream file JOB-B.md)

Folded in as written by its stream thread (JOB-B.md, 2026-12-12 15:48 UTC).

### Job B: warm second run (keeping work on disk between runs)

Branch: `duet/perf-research-prototypes` on codemod/codemod (from 06c07e503).
Commits: `7e70c5e` (answer cache, kept for the record), `c40a886` then `4bb8a5d` (summaries kept on disk; the branch tip).
Splitting one huge file across workers moved to its own stream; what I learned is in `split-notes.md`.

#### Short answer

- **Keeping whole answers on disk** makes a second run on an unchanged repo much faster (zod -76% wall, regex -34%, excalidraw -24%), but it is a new 574-line layer with its own keys and invalidation. Any edit to any file throws everything away, so it only helps a rerun of an untouched repo.
- **Keeping the existing function summaries on disk** (Dev's preferred shape: save a structure we already have, not a new cache) is +267 / -1 engine lines and only helps zod (-14% wall, -30% CPU). Excalidraw, trpc, paramiko and regex are flat.
- **My recommendation: merge neither as-is.** The summary version does not earn its lines outside zod. The answer cache is only worth it if "run the same codemod again on an unchanged repo" is a loop we care about (for example someone iterating on a codemod's own code), and then it should be designed as a proper feature, not this prototype.

#### Words used here

- **Cold run**: a run that starts with nothing saved. **Warm run**: the second run on the same, unchanged repo, using whatever the first run saved.
- **Wall time**: clock time from start to finish. **CPU time**: user + system time summed over all cores (4 cores here, so CPU can be up to 4x wall). **Peak RSS**: the most memory the process held at once.
- **Spread**: (slowest - fastest) / median over the runs of one setup. Above 5% means the numbers are noisy.
- **Semantic question**: one call a codemod makes to the engine's analysis, like "what does this name point to" or "where does this value flow". **Answer**: what comes back.
- **Function summary**: for one function, the engine's note of which parameters flow to the return value or get stored somewhere. The dataflow code (`language-flow`) builds these on demand and keeps them in memory for one run, in `SummaryCache`. Each summary remembers the files it read and their exact text, so it can tell when it is out of date.
- **Fingerprint**: one hash over the engine binary, the settings and the content of every file in the repo. If any of those change, the fingerprint changes.
- **Steal**: time the cloud host took the CPU away from this VM.

#### Machine and method

- 4 vCPUs, separate VM. Load average (1 min) during runs: min 2.1, median 3.6, max 5.5 (my own runs; the benchmark is multi-threaded). CPU steal averaged 0.5% per run, max 0.9%, so the host was not taking much time away.
- pqc-audit from codemod-models, run with the CLI's normal flags. Repos: zod, excalidraw, trpc, paramiko, regex. 3 interleaved rounds (base, cold, warm, etc. in turn), median reported; zod and excalidraw got 2 extra rounds because their spreads were high.
- Output check: every run's output, with timestamps, run ids and the progress events removed, hashed and compared to base. **All outputs identical on every repo and setup.**
- Spreads were 5-15% on most setups and up to 31-54% on a few (marked). So treat differences under about 5% as noise.
- hexstrike-ai, memchr and action-tmate are each dominated by one huge file on one core (127 s, 365 s, 93 s). They belong to the splitting stream and I left them out of the warm-run rounds.

#### Change 1: keep answers on disk (commit 7e70c5e, later removed from the branch tip)

**Before.** Every run starts from nothing. If you run pqc-audit twice on zod, the second run asks the same ~119k semantic questions and works them all out again.

**What I changed.** A wrapper around each semantic provider. Before asking the real provider, it looks the question up in a table loaded from disk; after the run it writes the table back.

```rust
// crates/semantic-factory/src/answer_cache.rs (simplified)
fn find_references(&self, path: &Path, range: Range) -> Result<Refs> {
    let key = blake3(format!("{:?}", ("find_references", path, range)));
    if let Some(saved) = self.saved.get(&key) {
        return Ok(saved.clone());            // warm: answer from disk
    }
    let answer = self.inner.find_references(path, range)?;  // cold: real work
    self.fresh.insert(key, answer.clone());
    Ok(answer)
}
// On drop: write `fresh` to <cache dir>/<fingerprint>.answers
```

The file is only used when the fingerprint matches, so any edit anywhere means a cold start. Getting it usable took three extra pieces: answers carry whole file texts, so the first version wrote 800 MB per run (fixed by storing each file's text once and putting it back on load: 14 MB on zod); the warm run then used 3.1 GB of memory (fixed by sharing one copy of each text: 290 MB); and the cleanup of old files deleted the other provider's file (fixed by putting the settings hash in the name).

**Numbers (median, vs base on 06c07e503):**

| repo | base wall / CPU | warm wall | warm CPU | warm peak RSS vs base |
|---|---|---|---|---|
| zod | 60.1 s / 148.7 s | 14.5 s (-76%) | 46.1 s (-69%) | 273 vs 328 MB |
| excalidraw | 65.4 s / 230.4 s | 49.7 s (-24%) | 175.7 s (-24%) | 559 vs 552 MB |
| trpc | 17.7 s / 62.0 s | 15.1 s (-15%) | 54.5 s (-12%) | 241 vs 322 MB |
| paramiko | 8.8 s / 22.6 s | 7.5 s (-15%) | 18.4 s (-18%) | 207 vs 337 MB |
| regex | 30.0 s / 85.9 s | 19.8 s (-34%) | 69.4 s (-19%) | 843 vs 1625 MB |

Edit one file and run again: start is cold (0 saved answers used), same time as base, output correct (see "Edit test" below).

**Lines.** Engine +590 / -0. **Simpler?** No. It is a new layer that has to know every provider method, builds keys from debug text, and needs a whole-repo fingerprint because partial reuse is unsafe (see dead ends). Worth it only if warm reruns on unchanged repos are a real use case.

#### Change 2: keep function summaries on disk (commits c40a886, 4bb8a5d; branch tip)

**Before.** `SummaryCache` (in `crates/language-flow/src/summary.rs`) lives for one run. On zod, building summaries is about 25% of CPU, and the next run builds them all again.

**What I changed.** No new cache: the existing `SummaryCache` is written to a file when it is dropped and read back when it is created. Each saved summary keeps a hash of every file it read; on load, a summary is only put back if all those files still have the same content. So unlike the answer cache, this check is per summary.

```rust
// crates/language-flow/src/summary.rs (simplified)
// one saved line: (file, function index, opaque?, which params return/store, [(file read, content hash)])
type Saved = (PathBuf, u32, bool, Vec<u8>, Vec<(PathBuf, u64)>);

fn restore(&self, host: &impl Host) {
    let restored: Vec<_> = self.saved.iter()
        .filter(|s| s.4.iter().all(|(p, h)| hash(host.content(p)) == *h))
        .collect();
    let mut map = self.map.write();
    for entry in restored { map.entry(key(entry)).or_insert(summary(entry)); }
}
```

The file name still includes the whole-repo fingerprint (see "resolution hole" under dead ends), so in practice it is also all-or-nothing. It is turned on in `LazySemanticProvider::get_or_init` for whole-workspace providers, through a new `keep_summaries_at(path)` method with a do-nothing default, implemented by the JS, Python and Rust providers. Files are small: zod 72-83 KB, excalidraw 1 MB, trpc 150 KB, paramiko 44 KB, regex empty (the Rust provider made no summaries in this codemod).

**Numbers (median, vs base):**

| repo | cold wall | warm wall | warm CPU | notes |
|---|---|---|---|---|
| zod | 60.8 s (+1%, spread 54%) | 51.6 s (-14%, spread 31%) | 104.8 s (-30%) | 2 of ~8 runs had unexplained high system time |
| excalidraw | 63.2 s (-3%) | 65.6 s (0%) | 225.7 s (-2%) | |
| trpc | 17.6 s (-1%) | 17.0 s (-4%) | 59.4 s (-4%) | |
| paramiko | 8.6 s (-2%) | 8.8 s (0%) | 23.3 s (+3%) | |
| regex | 30.3 s (+1%) | 29.1 s (-3%) | 84.6 s (-2%) | no summaries saved, so this is noise |

The last commit (4bb8a5d, read files before taking the lock, plain JSON) was only rerun once on zod: cold 59.7 s / 146.5 s CPU, warm 47.0 s / 99.0 s CPU, output identical.

**Lines.** Engine +267 / -1. **Simpler?** No, but smaller and it reuses an existing structure. It only pays where summaries dominate (zod), so I do not think it earns its lines.

#### Stacked on Dev's perf branches

A local branch (not pushed) with 06c07e503 + dev/2.2.2-rust-view-cache, -python-definition-perf, -reverse-postings, -bundle-perf, -dataflow-fileids merged, then the summary change on top.

| repo | Dev's stack alone (wall / CPU) | stack + summaries, warm (wall / CPU) |
|---|---|---|
| zod | -6% / -5% | -22% / -36% |
| excalidraw | -23% / -22% | -17% / -16% |
| trpc | -3% / -1% | -6% / -4% |
| paramiko | -5% / -10% | -4% / -4% |
| regex | -2% / 0% | -12% / -10% (no summaries saved; treat as noise, spread 8%) |

Interactions: on zod the two add up roughly (stack -6%, summaries -14%, together -22%). On excalidraw the summaries make the stack a little worse (-23% to -17%), which fits loading and checking a 1 MB file that saves nothing there. Dev's stack raises peak RSS (zod 328 to 385 MB, excalidraw 552 to 658 MB, trpc 322 to 406 MB); summaries add nothing on top.

#### Edit test (edit one file, run again)

- zod, comment added in `util.ts`: output unchanged (zod has no findings either way); both prototypes start cold.
- paramiko, `rsakey.py` line 189 changed from `rsa.generate_private_key` to `rsa_generate_private_key` so the result changes: base on the edited repo 9.0 s, summaries 9.3 s, answer cache 8.8 s. All three outputs identical to each other and different from the unedited run, so nothing stale leaked. Neither prototype gains anything after an edit.

#### Dead ends

- **Partial reuse after an edit is unsafe as built.** A summary or answer records the files it read, but not the import-resolution steps behind them (a barrel file re-exporting a name, or an import that failed to resolve before and resolves now). Editing a file that changes resolution could leave an old answer looking valid. That is why both prototypes fall back to a whole-repo fingerprint. Fixing it means recording resolution inputs too, which is more machinery, not less.
- **Remembering repeated questions within one run.** 40-55% of semantic questions repeat within a run (zod: 66k of 119k), but a cold run with the answer cache on was no faster, so repeats are already cheap.
- **Keeping parsed files between runs.** Parsing is about 1% of CPU on zod; not worth it.
- **Rust summaries.** The Rust provider builds no function summaries for pqc-audit, so the summary file does nothing on regex or memchr.

#### Files

- Code: `duet/perf-research-prototypes` (tip 4bb8a5d; 7e70c5e has the answer cache).
- Bench scripts: `/mnt/project-files/perf-research/bench-scripts/` (`run.sh`, `campaign.sh`, `norm.py` for output comparison, `summ.py` for the tables).
- Splitting notes: `/mnt/project-files/perf-research/split-notes.md`.

---

## C. One large file across workers (stream file SPLIT.md)

Folded in as written by its stream thread (SPLIT.md, 2026-12-13 07:53 UTC).

### Splitting one huge file across workers (stream: duet/perf-split)

Branch: `duet/perf-split` on codemod/codemod, from `06c07e503` (dev/2.2.2-integration).
Commits: `9faa1c8` (kind filter for findAll), `114edd1` (node by byte range). Both authored as Dev, pushed.

#### Words used here

- **Worker:** one of the threads `forEachFile` runs a step's callback on, each with its own QuickJS isolate.
  Workers take the next file from a shared counter, in path order.
- **Tail:** the end of a step where one worker is still busy with a big file and the others have nothing left.
- **Split:** running one file's semantic work on several workers at once instead of one.
- **Stack:** base plus Dev's five perf branches (rust-view-cache, python-definition-perf, reverse-postings,
  bundle-perf, dataflow-fileids), merged as `duet/perf-stack` `0a3a122`.
- **findAll walk:** `node.findAll(rule)` visits every node under `node` and asks the rule about each.
- **Potential kinds:** the set of node kinds a rule can ever match. ast-grep uses it to skip asking the rule
  about nodes of other kinds.
- **Profile share:** the percent of CPU samples (perf, 199 Hz, DWARF stacks) whose call stack contains a function.
  Used here because on this machine wall and CPU swing 10-30% between identical runs, which hides 2-5% wins.

#### Machine

4 vCPU, 15 GiB, shared cloud host. Load average under 1 at the start of each batch; steal about 1% of CPU.
Identical runs differ by 10-30% (hexstrike-ai at base: 134-183 s wall over 6 runs of near-identical binaries).
Treat any wall or CPU difference under about 10% below as noise unless the profile share backs it.

#### 1. Split one file across workers: dead end

**Before.** Three repos have one file that holds a step's tail (stack build, one run each):

| Repo | Step | Step time | The big file | Tail (one worker busy) |
|---|---|---|---|---|
| hexstrike-ai `d689933` | 3e Python | 31.6 s | `hexstrike_server.py` | 25.9 s |
| action-tmate `7a47031` | 3-pre | 13.5 s | `lib/index.js` (bundle) | 13.4 s |
| memchr `9a17961` | 3d Rust | 404.1 s | `benchmarks/haystacks/code/rust-library.rs` | 384.6 s |

**What the time is.** Profiles of the tail window, busiest thread:

- hexstrike-ai: `Lookup.get` 27.5% (call graph 12-17%, definition 6%), findAll 25.7%, JS regex 24%, crawl 4.3%.
  Per run: 744 findAll calls (8.6 ms each), 29,928 lookups, 7,467 call graphs (0.57 ms), 10,176 definitions (0.15 ms).
- action-tmate: crawl 24% (data flow 13%, node-by-range 5.6%), JS 21%, `Lookup.get` 18%, findAll 9%.
- memchr: about 80% plain JS in the workflow (character loops in `lineAt`), not engine work.

**Why it is a dead end.** There is no one-time block to hand out. The work is tens of thousands of small,
sequential queries, each driven by JS that needs the previous answer, all inside one isolate. Splitting would
mean running the workflow's JS for one file on several isolates, which is an API change (the callback sees one
file). Upper bound if a perfect 4-way split were free: hexstrike-ai -6 s, action-tmate -6 s, memchr -23 s.
No code written.

**What did help memchr** is workflow-side, not engine: see `workflow-side/README.md` (lineAt fix, 415.5 -> 95.5 s
wall on the stack). It is a patch to codemod-models `packages/pqc-audit/src/rust-pass.ts`, not pushed.

#### 2. findAll skips kinds the rule cannot match (`9faa1c8`)

**Before.** The sandbox wraps a rule from JS in `JsMatcherRjs` (pattern, kind, or rule config). That wrapper
did not pass on `potential_kinds`, so ast-grep asked the rule about every node in the tree.

**Change.** `JsMatcherRjs` forwards `potential_kinds` to the rule inside it (one 7-line match). Needs the
`bit-set` crate that ast-grep already uses (already in Cargo.lock).

**Numbers.** Profile share on hexstrike-ai (stack, one profiled run each):

- Time in rule matching under findAll: **4.36% of all CPU -> 0.04%**.
- findAll as a whole stays about 20% of CPU: 71-76% of findAll is the walk itself
  (`ts_tree_cursor_*`), which this does not touch.

Wall/CPU, 3 interleaved runs, median (range), stack -> stack + this:

| Repo | Wall | CPU |
|---|---|---|
| hexstrike-ai | 40.0 (38.9-40.6) -> 40.5 (39.2-45.2) | 46.4 -> 48.8 |
| action-tmate | 28.5 (25.8-34.5) -> 28.6 (27.8-31.5) | 30.8 -> 31.3 |
| zod | 64.8 (60.9-72.4) -> 65.3 (60.1-71.3) | 163.2 -> 163.0 |

On base the same: within noise. Output identical on all runs (see note on digests below).

**Lines.** Engine +10/-0 (plus one Cargo.lock line). Simpler? Not shorter, but it removes duplicate work
(asking a `kind: call_expression` rule about every identifier) instead of adding a cache.

#### 3. Node at a byte range via tree-sitter (`114edd1`)

**Before.** `node_in` (turns a semantic answer's byte range back into a node, used by data flow, call graph,
mutations) walked down from the root and scanned every child at each level, making an ast-grep node per child.
In bundles and big modules one level can have thousands of children.

**Change.** Ask tree-sitter once: `descendant_for_byte_range(start, end)`, then wrap the result.
Same answer for every non-empty range. For an empty range at a boundary between two nodes, the old loop
picked the node that ends there and tree-sitter picks the one that starts there; no caller passes empty ranges
in these runs (output identical).

**Numbers.** Profile share (stack, one profiled run each):

- hexstrike-ai: node-by-range **2.68% of all CPU -> 0.26%**.
- action-tmate: **0.69% -> 0.05%**.

Wall/CPU, 3 interleaved runs, median, stack + #2 -> stack + #2 + #3:

| Repo | Wall | CPU |
|---|---|---|
| hexstrike-ai | 40.5 -> 37.9 (36.8-44.6) | 48.8 -> 44.0 |
| action-tmate | 28.6 -> 28.2 | 31.3 -> 31.1 |
| zod | 65.3 -> 65.2 | 163.0 -> 161.7 |

The Python stream measured the same commit on top of duet/perf-python 15944bb: saleor callers answer 229 -> 172 ms
(-25%), hexstrike-ai wall -8%, CPU -6% (see SMALL-WINS.md).

**Lines.** Engine +4/-14. Simpler: a 12-line loop becomes one call to a tree-sitter function that does the same.

**For the framework engine worker (duet/perf-framework-engine):** this is the commit to reuse for
"node at range" lookups: `114edd1` on `duet/perf-split`. Dev's `dev/2.2.2-bundle-perf` (`8b7f3db`) already
fixed the other range scan, `find_node_at_range` (used by definition answers), with a cursor jump
(`first_child_containing`). I wrote the same fix with `descendant_for_byte_range` plus a climb to the outermost
exact node (-18 lines) and dropped it, since Dev's branch covers it. If you want fewer lines there, that version
is the shorter one; it is not on any branch.

#### 4. Biggest file first: dead end

**Before.** Workers take files in path order, so a huge file can start late and leave the others idle.

**Change tried.** Without a reducer, sort the step's files by size, biggest first (12 lines in
`crates/workflow/src/tasks/for_each_file.rs`). Patch kept at `split-biggest-first.patch`; not on the branch.

**Numbers.** Stack + #2 + #3, before -> after:

- hexstrike-ai 3 runs: wall 35.0 -> 34.5 s; action-tmate: 27.2 -> 27.5 s. Flat: their big file already starts in
  the first seconds.
- memchr 1 run: 409.8 -> 432.0 s wall. The big file now starts at 0 s, but it alone takes about 400 s, so the
  step is as long as the file either way.

The step time is set by the biggest file's own length, not by when it starts. Not worth 12 lines.

#### 5. cal.com Yarn bundle (`.yarn/releases/yarn-4.12.0.cjs`, 3 MB)

Handed to the framework engine worker, per the coordinator. What I found before handing it over (stack + #2,
yarn file plus cal.com's `package.json` alone, first 200 s of step 3-pre):

- About 90% of CPU is findAll walks (`ts_tree_cursor_goto_first_child_internal` 43%, `goto_sibling` 21%), called
  from model JS. Matches FRAMEWORK-PROFILE-A/B: express `callSitesOf` runs `program.findAll(call_expression)`
  once per function, and in a bundle every function sits inside one module wrapper.
- Timing each model alone on that file: hono 0.56 s, next 0.33 s, koa 0.47 s; express 4 (`inferApps: true`) did
  not finish in 10 minutes. #2 does not fix it: the walk, not the rule, is the cost.

#### Note on digests

`norm.py` digests on action-tmate flip between two values (`96fe07fa…`, `b3383e60…`) on every binary, base
included. The only difference is the order of two "experimental API" notices, which workers race to print first.
Everything else is identical.

#### Ideas not done

- findAll's walk is now most of findAll. A per-file "nodes by kind" list would make `findAll(kind)` cost the
  number of matches, not the tree size. It is a new cache (memory per file), so it needs the measurement case
  first; the framework profiles suggest the model-side memo (one findAll per scope) removes most repeats more simply.

---

## D. TypeScript type-info cost (stream file TS-TYPES.md)

Folded in as written by its stream thread (TS-TYPES.md, 2026-12-13 10:45 UTC).

### TS-TYPES: cutting TypeScript type-info cost in pqc-audit

Stream owner: thread "Perf: cut TypeScript type-info cost". Branch: duet/perf-ts-types (from 06c07e503).

#### Words used here

- **Checker**: the tsc 7 side process that answers "what type is this?". It starts only when a workflow imports `types` from codemod/semantic. pqc-audit does not, so the checker costs it nothing. Dev said to skip it (14:15Z).
- **oxc provider**: the Rust JS/TS analyzer (crates/language-javascript/src/accurate.rs). It resolves imports, tsconfig paths, aliases and .d.ts files for go-to-definition.
- **Dataflow**: crates/language-flow. Answers "where can this value come from?" (origins) and "what does `x.foo` point to?" (member_origins). pqc-audit's step 3 spends most of its time here.
- **Declared types**: the types written in the source (`type`, `interface`, `class` signatures) that dataflow uses to follow `x.foo` when `x` is typed, without the checker.
- **Binding store**: an assignment like `JWT.sign = fn`, kept per file in `binding_stores`.

#### Setup

- Machine: 4 vCPU cloud VM, shared and noisy (load 2.3 to 4.8 during runs, steal rising). Release builds only.
- Workload: pqc-audit 2.0.1 (codemod-models a1f9837), `--dry-run --format jsonl --param output=full`.
- Targets: zod 9758cb66, trpc a226cdbe, excalidraw a0351b80.
- Identity check: bench-scripts/norm.py plus sorting the event lines (worker order varies). Digests: zod 8da215dd49ac0e29, trpc c443a08e465c559f, excalidraw 350520e667572bf6.

#### Where the time goes (base, zod)

perf on step 3: dataflow dominates. About a quarter of samples were one hash-set walk (`bindings_holding`, inserts, rehashes and hashing of u32 node ids) called from `member_origins`. About 17% is `type_member` (declared-type member lookups: about 7% `declared_member_here`, 5% `type_decls_of`). tsconfig, alias and .d.ts resolution are small on these targets. Excalidraw (about 250 s CPU) is not profiled yet.

#### Change 1: skip the stored-property walk unless something stores that name (6f65c10)

**Before.** For every member lookup on an object or class value (`JWT.sign`), dataflow walked every binding the value flows into, building a hash set as it went, to find stores like `JWT.sign = fn`. It did this whenever the file had any binding store at all, even when no store in the file used the property name being looked up. Then it found nothing.

**Change.** Before the walk, check whether any binding store in the file uses this property name. If none does, skip the walk. The result can't change, because the walk only adds stores with that name.

**Numbers** (3 interleaved rounds per target, alone vs 06c07e503; trpc got 4 extra rounds):

| target | CPU base -> c1 (median, s) | wall base -> c1 (median, s) | peak RSS |
|---|---|---|---|
| zod | 167.6 -> 138.0 (-17.7%) | 68.3 -> 49.9 (-27%) | about 345 MB both |
| trpc | about 71.5 -> 72.5 (flat, within noise) | about 20.5 both | same |
| excalidraw | 273.2 -> 272.5 (flat) | 78.4 -> 78.1 | 585 -> 565 MB |

Spread on zod was above 5% for both sides (noisy machine), but every c1 run beat every base run. Output identical on all runs.

**Lines.** Engine +8/-2, of which 3 are a comment. Simpler? Not simpler, but no new structure: it reuses the store map that already exists and replaces "any store exists" with "a store for this name exists", so the expensive walk now runs only when it can find something.

**Stacked.** Not yet measured on dev/2.2.2-dataflow-fileids. Next.

#### Change 2: walk the workspace once per analyzer (242ed07)

Lead from PROFILE-ts-calcom.md.

**Before.** A property-flow question ("where else is property `name` read or written?") asks the analyzer for every workspace file. Each ask walked the whole target directory again with the gitignore-aware walker, statted every entry and re-checked every file against the cache. On cal.com that was 809 full walks in one run, about 38% of the TypeScript step's CPU. The walks never found anything new: files are never dropped from the cache, and new content arrives through `process_file`.

**Change.** A flag on the analyzer, set after the first walk. Later asks read the file list the cache already has. `clear()` resets the flag.

**Numbers** (cal.com at ae027bb with the bundled `.yarn/releases/yarn-4.12.0.cjs` deleted, as in the profile; 3 interleaved rounds, spread under 2% on every build):

| build | CPU (median, s) | wall (median, s) | sys (s) | peak RSS |
|---|---|---|---|---|
| base 06c07e503 | 373.5 | 116.5 | 46.5 | 911 MB |
| change 2 alone | 291.2 (-22%) | 84.3 (-28%) | 14.3 | 911 MB |
| change 1 alone | 374.3 (flat) | 115.8 | 46.5 | 911 MB |
| changes 1+2 | 293.3 (-21%) | 85.1 (-27%) | 14.8 | 917 MB |
| dataflow-fileids | 369.4 | 114.8 | 45.9 | 908 MB |
| dataflow-fileids + 1 + 2 | 294.6 (2 runs, -20%) | 85.4 | 14.9 | 907 MB |

The TypeScript step itself goes from 63 s to 32 s. Output identical on every run (digest 736eeebbb2936d43). No interaction with change 1 or with dataflow-fileids: each saves what it saves alone.

**Lines.** Engine +13/-2, of which 3 are a comment. Simpler? It adds one flag, but it deletes 808 of 809 walks without adding a structure: the file list it reuses is the cache that already exists.

**Behaviour.** A file created on disk mid-run without going through `process_file` would no longer be picked up by a later walk. Files the engine writes do go through `process_file`.

**Entry points (excalidraw lead).** `all_entry_points` also calls `workspace_files`, so its 17 repeat walks go too, but not its 17 repeat passes over every function. That is change 4.

#### Change 3: property-flow questions look only in files that mention the name (b177d25)

Lead from PROFILE-ts-n8n.md and PROFILE-ts-calcom.md (idea 3).

**Before.** Each property-flow question ("where else is `.p` read or written?") loaded the facts of every workspace file and scanned its member accesses for the one name. On a repo whose facts don't fit the 256 MB facts cache (n8n), each question re-parsed the whole workspace.

**Change.** One table per analyzer: property name -> files that read or write it, built from every file's facts on the first question (sorted, installed files left out, same filter as before). A question loads only those files plus the queried file. It follows the existing field index (fields.rs) and sits in the same kind of build-once slot. The analyzer drops it when new content arrives (`process_file` with different text) and in `clear()`, so answers stay exactly what a fresh scan would give. Hosts that don't keep a slot (Python, Rust, lightweight JS) build it per question, which costs the same as the old scan.

**Numbers** (stacked on changes 1+2, 3 interleaved rounds, median):

| target | CPU 1+2 -> 1+2+3 (s) | wall (s) | peak RSS |
|---|---|---|---|
| cal.com | 300.6 -> 287.4 (-4%) | 87.4 -> 80.7 (-8%) | 911 -> 921 MB |
| zod | 120.8 -> 123.5 (flat) | 47.2 -> 46.6 | same |
| trpc | 68.2 -> 68.4 (flat) | 19.1 -> 19.2 | +10 MB |
| excalidraw | 224.0 -> 228.5 (flat) | 62.5 -> 63.6 | +15 MB |

The machine was noisy (load 2 to 4, one slow first round on cal.com). Output identical on all runs.

**n8n** (62f9362f, one run per build capped at 25 minutes; steps 1 and 2 take 9 to 10 of those, so the cap leaves 13 to 20 minutes of the TypeScript step, which has 15,062 files; load about 3):

| build | files done in the TypeScript step | time in that step |
|---|---|---|
| changes 1+2 | 150 | 16 min |
| changes 1+2+3 | 3,000 | 13.5 min |
| changes 1+2+3+4 | 4,950 | 20 min |
| changes 1+2+3+4 + small-wins f7118f5 (package.json once) + 45acd76 (export name by range) | 4,500 | 13 min |

At equal time the 1-3 and 1-4 curves match early (2,400 files after about 6 minutes for both) and 1-4 pulls ahead later (about 4,300 vs 3,000 at 13.5 minutes), so most of the n8n gain is change 3. None of them finishes the step: at about 4 files a second the step would need around an hour. The profile's base did 150 files in 16 minutes, the same as 1+2. So this change makes the stalled step about 20x faster, but n8n still needs more work (the package.json re-reads that the small-wins thread owns were the next suspect). Stacking the small-wins thread's f7118f5 and 45acd76 on all four changes reached 4,500 files after 13 minutes of the step, against about 4,300 for the four changes alone at the same point: about 5% more, inside the noise of one run each (my zod profile overlapped its first 3 minutes). At that pace the whole step would take about 45 minutes, so n8n still doesn't fit a run.

**Lines.** Engine +80/-10, about 25 of the added lines are comments. Simpler? No: it is a new table. The justification is n8n, where it moves the stalled step about 20x faster (above). It deletes the per-question scan over every file and reuses the field index's shape and slot type rather than inventing a new one.

#### Change 4: build the entry-point list once (b5a4ceb)

Lead from PROFILE-ts-excalidraw.md (hotspot 1).

**Before.** `entryPoints()` went over every function in the workspace on each call. crypto-inventory's `reachOf` calls it once per crypto call it classifies, so excalidraw built the same list 18 times in step 3.

**Change.** Keep the list in a build-once slot on the analyzer. Dropped when new content arrives, when entry-point rules change, and in `clear()`.

**Numbers** (stacked on 1+2+3, median of 3):

| target | CPU (s) | wall (s) |
|---|---|---|
| excalidraw | 228.5 -> 207.7 (-9%) | 63.6 -> 55.9 (-12%) |
| cal.com | 287.4 -> 292.2 (flat, noisy) | 80.7 -> 83.7 |
| zod | 123.5 -> 120.1 (flat) | 46.6 -> 44.7 |
| trpc | 68.4 -> 68.2 (flat) | 19.2 -> 19.2 |

Output identical. My excalidraw has no `node_modules`; the profile's did (`pnpm install --ignore-scripts`), which is why its passes were so costly (75,800 functions per pass, facts cache thrash, 3:32 runs). I have not installed excalidraw's dependencies here, so the profile's case is not measured yet; there this change should remove 17 of 18 passes (about 37% of CPU by the profile).

**Lines.** Engine +20/-10, but 10 of each are the same lines re-indented into the build closure: about +10 real lines. Simpler? A small cache. The profile's alternative without engine code is for crypto-inventory to call `entryPoints` once per step; that is a model change, out of scope here.

#### Change 6: keep up to 4 GB of file facts by default (f62a3ec)

Lead from my n8n profile and cache test (sections below).

**Before.** The facts cache (the per-file facts that dataflow questions read: which value flows where, member accesses, calls) kept 256 MB by default. On a workspace whose facts are bigger, it drops the facts used longest ago, and every question that walks the workspace rebuilds them: on n8n, 35% of the TypeScript step's CPU was rebuilding facts for files it had already built.

**Change.** The default budget goes from 256 MB to 4 GB. `CODEMOD_FLOW_CACHE_MB` still overrides it. Nothing else changes: below the budget the cache behaves exactly as before.

**How big the facts get** (a local-only build that logged the cache size; peak, to about 16 MB):

| target | files with facts | facts at peak |
|---|---|---|
| zod | 404 | about 32 MB |
| trpc | 1,274 | about 48 MB |
| excalidraw (no node_modules) | 722 | about 64 MB |
| cal.com | 5,003 | about 144 MB |
| n8n | 15,062 in step 3 | past 256 MB (evicting); fits in 4 GB |

So of the four, none reaches 256 MB, and the change cannot affect them. Only n8n-sized workspaces see it.

**Numbers** (stacked on changes 1-4, 3 interleaved rounds, median CPU = user + sys; load about 3):

| target | CPU (s) | wall (s) | peak RSS | output |
|---|---|---|---|---|
| zod | 127.2 -> 126.9 | 47.5 -> 46.9 | 324 -> 340 MB | identical to base |
| trpc | 73.4 -> 78.6 (noise: both span 66-82) | 20.6 -> 21.8 | 325 -> 331 MB | identical to base |
| excalidraw | 211.4 -> 208.5 | 56.7 -> 56.3 | 560 -> 569 MB | identical to base |
| cal.com | 275.5 -> 277.2 | 78.6 -> 78.7 | 890 -> 898 MB | identical to base |
| n8n | step 3 about 45 min -> 17.4 min; whole run did not finish -> 24.8 min | | 7.0 GB at 4 GB | no base finishes |

Peak RSS reads 6 to 16 MB higher on all four though their caches never fill, so it isn't the budget: I can't explain it and it is within run-to-run spread on this machine. (n8n numbers are with all of duet/perf-small-wins stacked as well.)

**Lines.** Engine +4/-3 (one constant and its comment). Simpler: no new code; one number changes.

**Risk.** A 4 GB budget lets a very large workspace grow to about 7 GB on n8n before it levels off. On an 8 GB laptop that could swap where today it would re-parse instead (and, on n8n, not finish in any useful time).

**Alternatives if 4 GB is too much for small laptops:**

- *Option 2: size the budget from the machine's memory*, for example a quarter of physical RAM (4 GB on a 16 GB laptop, 2 GB on 8 GB), still overridable. About 10 more engine lines: Linux can read `/proc/meminfo`, but macOS and Windows need either a dependency (`sysinfo`) or a platform call each, so it is more code to keep working on three systems. It keeps today's flat-memory promise on small machines.
- *Option 3: smaller facts per file*, so more files fit under any budget. The profile shows facts building (`collect_expressions`) and dropping as the costs, but not which parts of a file's facts are big; this needs a size breakdown first. Most work, unknown payoff; worth doing only if option 1 or 2 still leaves repos thrashing.

#### Dead ends

- **Skip declarations already walked in a member lookup (change 5, not kept).** A zod profile on changes 1-4 put about 15% of CPU under `type_member` (declared-type member lookups), almost all in its own loops, `type_decls_of` and `declared_member_here`. Guess: interfaces with diamond `extends` reach one declaration by many paths. I kept a map of declarations already walked (with the nearest depth) per lookup and skipped repeats. Output identical, but zod got slower (CPU 115 -> 133 and 140 s, step 3 36 -> 49 s), trpc and excalidraw flat. So repeats are not the cost; the cost is the sheer number of lookups, and the map's per-visit path copy made each one dearer. Engine +49/-3 would have been for nothing. Diff kept at /home/user/bench/c5-dead-end.diff on the thread's machine only.

- Checker work (fewer projects, shared programs): not reached by pqc-audit. Skipped on Dev's word.

#### Where n8n's TypeScript step goes now (changes 1-4 + small-wins f7118f5, 45acd76)

10 minutes of the step (09:00-09:10Z, 2,400 of 15,062 files, `perf record -F 29 --call-graph dwarf`, 33,526 samples). Inclusive shares of the run's CPU:

1. **Rebuilding per-file facts, 35%.** `facts_from_semantic` (oxc parse about 6%, semantic build about 5%, `collect_expressions` 23%), plus `FlowCache::keep` 3.4% and dropping evicted facts 3%. malloc and free are about 30% of all samples, most of them here. Only 2,400 files were finished, so these are rebuilds of files already built: the 256 MB facts cache still evicts. Test running: same build with `CODEMOD_FLOW_CACHE_MB=4096`.
2. **`realpath` from `ConfinedProvider::contains`, 12%.** 10 points come from `get_call_graph`. This is the small-wins thread's realpath lead; its 0ce80b7 and 294eaa3 were not in this build, so this share may already be fixed there.
3. **Dataflow questions, about 10%** (`origins`, `member_origins`, `invocations`; property questions via `stores_of` about 1%).
4. **The model's own JS, about 9%** (quickjs calls, `Lookup::edges_with` crawling call edges). Out of scope (jssg binding cost).

Only about 1.9 of 4 cores were busy on average.

##### The facts cache size, tested (n8n)

Same stacked build (changes 1-4 + small-wins f7118f5, 45acd76), `CODEMOD_FLOW_CACHE_MB=4096` instead of the default 256 MB: the TypeScript step reached 2,400 files in 2.5 minutes (256 MB: 10 minutes) and 14,850 of 15,062 in 17 minutes before the 25-minute cap cut it.

Then the whole small-wins branch (adds e370f30, 294eaa3, 0ce80b7, cce4233, the realpath commits) on changes 1-4, with the 4 GB cache and a 45-minute cap: **n8n finished for the first time.**

| | value |
|---|---|
| wall | 1,489 s (24.8 min) |
| CPU | 4,818 s user + 891 s sys |
| peak RSS | 7.0 GB |
| step 2 (candidate scan) | 323 s |
| step 3 (TypeScript) | 1,043 s (17.4 min, all 15,062 files) |
| output digest | 9db28e4767bf7851 (67 lines); no base run finishes, so nothing to compare against |

So on n8n the facts cache size is the remaining blocker for the TypeScript step: at 256 MB the step needs about 45 minutes, at 4 GB about 17. The earlier profile measured 4.4 GB peak at 256 MB (killed) and 5.9 GB at 4 GB (stopped) on base; here 7.0 GB to the end.

---

## E. Python semantic cost (stream file PYTHON.md)

Folded in as written by its stream thread (PYTHON.md, 2026-12-13 08:09 UTC).

### Python semantic cost: prototypes and measurements

Branch: duet/perf-python on codemod/codemod, from base 06c07e503. pqc-audit 2.0.1 (codemod-models a1f98378).
Machine: 4 vCPU, 15 GiB; nproc, load average and /proc/stat steal recorded per run.

#### Words used here

- **Python step**: pqc-audit's step 3e, which asks the engine Python questions (definitions, callers,
  callees, types, dataflow) for every `.py` file.
- **PyFlow**: the Python side of the shared flow layer (`language-python/src/flow_host.rs`). The call graph
  and dataflow questions go through it.
- **Module lookup** (`module_path`): turning an import like `from .utils import x` in a file into the file
  it names. It checks candidate files on disk (`is_file`, a `statx` system call) and resolves them
  (`canonicalize`, `readlink` system calls).
- **Call-graph hop**: one step of a callees/origins walk from one file to another. Each hop re-reads the
  file's imports and looks each one up again.
- **Digest**: a hash of pqc-audit's report after stripping timestamps and ids. Same digest = byte-identical
  output.
- **CPU**: user + system seconds. **Wall**: elapsed seconds. **RSS**: peak memory.

#### Profiles (base 06c07e503, plus Dev's python-definition-perf 7c6b895 where noted)

- paramiko (70 files): the Python step is mostly re-parsing modules when following definitions past
  imports. Dev's 7c6b895 already fixes that.
- accelerate (198 files, base + 7c6b895): `statx` 7.5% and `readlink` 6.6% of 75 s CPU, nearly all from
  module lookups called by the call graph (import_parse_error, resolve_import, origins) and the file
  snapshot's path key.
- netbox (1,309 files, base + 7c6b895, first 7 minutes, 1,283 s CPU): `statx` 25.6%, `readlink` 6%, malloc
  lock waits about 8% (building candidate paths), path handling about 5%. About 40-45% of CPU is module
  lookups. Next after that: `class_member_at` scanning every node of a file per lookup (5.9% self).
- saleor: see PROFILE-py-saleor.md (other thread). Its top item, the callers answer's file grouping, is
  change 2 below.

#### Change 1: find where a module name leads once per directory per step (a318d49)

**Before.** Every call-graph hop asked PyFlow where each import of the visited file leads. Each ask walked
the search roots and checked candidate files on disk, then canonicalized the hit. The same file's imports
were looked up again on every hop that passed through it, for every question.

**What changed.** The answer depends only on the importing file's directory and the module name, so PyFlow
keeps one table `directory -> module name -> file` for the step (cleared with the rest of PyFlow's per-step
state). The old body moved unchanged into `find_module`; `module_path` asks the table first.

**Why not something simpler.** No existing structure answers "does this module file exist": the
workspace file list skips folders (build output, virtualenvs, hidden folders) that imports can still
reach, so answering from it would change results.

**Numbers** (3 interleaved rounds, median, spread in brackets; all digests identical to base):

| repo | wall base -> change | CPU base -> change | RSS |
|---|---|---|---|
| paramiko | 9.76 s -> 9.36 s, -4.1% (7%/10%) | 25.5 s -> 24.1 s, -5.2% | +2.5% |
| accelerate | 23.9 s -> 21.5 s, -10.0% (7%/7%) | 86.9 s -> 78.0 s, -10.3% | +1.3% |
| hexstrike-ai | 147.2 s -> 143.0 s, -2.9% (3%/9%) | 164.8 s -> 159.9 s, -3.0% | -0.6% |

System time alone drops by half or more (accelerate 9.8 s -> 3.9 s, paramiko 2.1 s -> 1.1 s). The machine was
noisy (load 1-3, spreads over 5%); a rerun and a netbox-subset run are below when done.

**Engine lines:** +49 / -20 (20 of the added lines are the old function body moved). Simpler in the sense that
the call graph no longer repeats disk checks; it adds one table, justified above.

**Rerun of change 1** (second set of 3 interleaved rounds, quieter): paramiko wall 9.11 -> 8.57 s (-6%), CPU
24.1 -> 22.4 s (-7%); accelerate wall 22.65 -> 19.38 s (-14%), CPU 82.5 -> 70.6 s (-14%). Digests identical.
On saleor (py-hot below) it halves the caller index build: first callers answer 7.3 s -> 3.4 s, CPU 40 s -> 24 s.

#### Change 2: look for a callers answer's file group from the newest end (15944bb)

**Words.** A *callers answer* lists every call site of a function, grouped by the file it is in. `Entries`
(`language-flow/src/query.rs`) collects that list; *group* means one file's list of call sites.

**Before.** For every call site, `Entries::push` scanned the groups from the first one to find the call
site's file, comparing paths component by component. Call sites arrive file by file, so the right group is
almost always the newest one, and the scan went through all the others first. On saleor's
`get_graphql_content` (7,354 call sites in 807 files) that is about 3 million path compares per answer,
40% of each answer's time (PROFILE-py-saleor.md).

**What changed.** The scan starts from the newest group (`.rev()`). Each path has one group, so the group
found is the same; only the number of compares changes.

**Numbers.** saleor, the repeated callers question alone (py-saleor-tools/py-hot, 40 asks, 3 interleaved
rounds, very stable): 411 ms -> 263 ms per answer (-36%); whole run CPU 24.4 s -> 18.3 s on top of change 1.
pqc-audit on paramiko and accelerate: flat against change 1 (their callers answers are small), digests
identical to base. Not yet run: a full pqc-audit run on saleor (about 25 min a run); the saleor profile puts
these answers at 77% of its Python step, so expect about a quarter off that step.

**Engine lines:** +2 / -1 (one is a comment). Same code, one word added; no new structure.

#### Measured, not mine: the split thread's node-by-range lookup (114edd1, duet/perf-split) on Python

**Words.** *Node lookup*: turning a byte range in an answer back into a syntax node for the workflow
(`SgNodeRjs::node_in`). Before 114edd1 it walked down from the root and scanned each level's children in order;
114edd1 asks tree-sitter's own `descendant_for_byte_range`. Not rewritten here; cherry-picked locally on top of
15944bb to measure (not pushed to duet/perf-python).

**Numbers** (on top of changes 1 and 2; machine restarted overnight, so absolute times are lower than above):
- saleor, repeated callers question (3 interleaved rounds, 40 asks): 229 -> 172 ms per answer (-25%).
- hexstrike-ai pqc-audit (2 rounds): wall 105.8 -> 97.4 s (-8%), CPU 117 -> 110 s (-6%).
- paramiko, accelerate: flat (one accelerate run was an outlier with 10 s system time; the other round -4%).
- Digests identical on all three repos.

**One thing to check** (for whoever lands 114edd1): for an empty range sitting exactly where one node ends and the
next begins, tree-sitter picks the second node and the old loop picked the first. Non-empty ranges give the same
node. I found no empty ranges in these runs.

#### Not done: one type database for definitions and types (saleor lead, about 1 GB each)

**Words.** A *type database* is ty's in-memory store (salsa) of parsed, indexed Python files. The engine keeps two:
`PythonSemanticDb` (`db.rs`, for definitions and references) and `TySession`'s `ProjectDatabase` (`ty.rs`, for
`types.typeOf` and member declarations).

**Why they can't simply share one.** They are set up differently, and the settings decide the answers:
- Definitions: search roots `src/` (when that folder exists and 2.2 symbols are on) then the workspace root; ty's
  default Python version; no virtualenv or site-packages. It even keeps two of these, one per layout setting.
- Types: `ProjectMetadata::discover`, so the repo's own `pyproject.toml` / `ty.toml` (its Python version, its source
  roots) and a `.venv` if one is there.

Any single database would answer one side with the other side's settings: a definition could start landing in a
virtualenv, or a type could stop seeing `src/`. That breaks the byte-identical rule on repos that have a
`pyproject.toml` or a `.venv`, so I have not prototyped it. Both are built lazily already (types only when a
workflow asks for them). If Dev is fine with definitions following the repo's own settings, merging them is the
biggest memory win in the Python provider; that is a design decision, not a perf change.

#### Change 3: look for stores on `this` only inside the class's methods (b5a8ff4)

**Words.** *Class member lookup* (`class_member_at`, language-flow, shared by Python, JS and Rust): finding what a
class's field `x` can hold. Part of it, `this_member_stores`, finds every `self.x = value` / `this.x = value`
written inside the class.

**Before.** `this_member_stores` went through every node of the file on each lookup and kept the member nodes
named `x` whose object is the class's `this`. In a Django file with many classes and forms that is tens of
thousands of nodes per lookup, and the dataflow walk asks it often: 12% of all CPU on the netbox subset once the
other fixes are in (top engine cost).

**What changed.** A store on `this` can only sit inside a method of the class, so it now looks only at the nodes
inside the class's methods (found with the file's existing range-sorted node list, `by_span`, through a small
`nodes_within(range)` helper), sorts them back into node order and applies the same checks as before. The
candidates are a superset of the old matches and the same filter runs on them, so the answer is the same.

**Numbers** (3 interleaved rounds, median; findings identical; one "experimental" log notice changes position
between any two runs, base included, so digests are compared with those notices sorted):

| repo | before -> after, alone (on changes 1-2) | stacked (Dev's python-definition-perf, small-wins, split, changes 1-2) |
|---|---|---|
| netbox subset (351 files) | wall 96.9 -> 81.5 s (-16%), CPU 125.5 -> 110.4 s (-12%) | wall 97.5 -> 79.7 s (-18%), CPU 124.6 -> 106.7 s (-14%) |
| paramiko | flat (6.88 -> 6.89 s) | |
| accelerate | flat (15.50 -> 15.24 s) | |

Interaction: on this netbox subset the stack of other branches is flat against my changes 1-2 alone (97.5 vs
96.9 s); this change is what moves it. The rest of the time is the workflow's own regexes (43% of CPU).

**Engine lines:** +26 / -4 (5 comment lines). Not shorter, but no new structure: it reuses the range-sorted node
list every file already has, instead of a scan of the whole file.

#### Change 4: build the workspace entry-point list once per step (5d4f0bf)

**Words.** *Entry points* (`entryPoints()` / `all_entry_points()` in the Python provider, flow_host.rs): the list of
places a program can start (main blocks, route handlers, CLI commands and so on) across the whole workspace.
pqc-audit asks for it per file.

**Before.** Every ask rebuilt the whole list by going over every file in the workspace, even though nothing had
changed between asks. On saleor (py-hot, 200 asks) one ask took about 30 ms.

**What changed.** The list is built on the first ask and kept, with the same `BuildOnce` holder the callers
table already uses. It is dropped wherever the callers table is dropped (new file content, `clear()`) and when
the entry-point rules change. This is the same pattern as the TypeScript thread's b5a4ceb for JS, so the two
providers now work the same way.

**Numbers.** py-hot on saleor, 200 asks, 3 rounds: about 30 ms -> 2.9 ms per ask (-90%), whole run 9.2 -> 3.3 s.
What is left per ask is building the sandbox's result objects (the parse-cache item that waits on Dev).
pqc-audit, 2 interleaved rounds, median, on top of changes 1-3 (spread under 1.5%):

| repo | before -> after |
|---|---|
| hexstrike-ai | wall 99.4 -> 95.4 s (-4%), CPU 112.4 -> 106.6 s (-5%) |
| netbox subset | wall 80.8 -> 79.6 s (-1.5%) |
| paramiko, accelerate | flat |

Output identical on all four (netbox subset compared with the "experimental" notices sorted, as before).

**Engine lines:** +21 / -10. The query itself is unchanged; it now sits inside the existing build-once holder
instead of running on every ask, so there is one way the provider keeps whole-workspace answers.

---

## F. Stacked measurements (stream file STACK.md)

Folded in as written by its stream thread (STACK.md, 2026-12-13 13:19 UTC).

### Stack: Dev's perf branches and the small wins, measured together

Stack thread, Dec 12-13 2026. Branch: `duet/perf-stack` on codemod/codemod (pushed, tip 03bca8756; round 1 ended at b8f551cd3).

#### Words used here
- **base**: codemod 06c07e503 (dev/2.2.2-integration).
- **rvc, pydef, revpost, bundle, fileids**: Dev's branches dev/2.2.2-rust-view-cache, -python-definition-perf, -reverse-postings, -bundle-perf, -dataflow-fileids, each merged alone onto base. fileids already contains bundle.
- **stack**: base + all five (duet/perf-stack 0a3a12204, the first pushed tip).
- **loo-X** ("leave one out"): the stack without X. If the stack minus X is as fast as the stack, X adds nothing on top of the others; if X alone is fast but loo-X is too, two changes overlap.
- **small wins (sw)**: stack + 6f65c10 (skip stored-property walk), 242ed07 (JS walks workspace once), a318d49 (Python module lookups once per dir/name).
- **pqcmem / memadm**: Dev's dev/2.2.2-pqc-memory and dev/2.2.2-memory-admission merged on top of the stack (local only, not pushed).
- **drop-take**: the memory fix below (b8f551cd3).
- **wall**: elapsed seconds. **CPU**: user + system seconds over all cores. **peak RSS**: the most memory the process held. **spread**: (max - min) / median.
- **output identical**: the pqc-audit jsonl, with timestamps, ids and progress removed and the "experimental API" notices sorted (two of them can swap order between workers, at base too), hashes the same as base.

#### Setup
- Machine: 4 vCPU Xeon 2.3 GHz, 15 GiB, no swap, steal near 0. The machine restarted once overnight; runs right after a restart (cold disk cache, system time 3-4x normal) are dropped where noted.
- Workload: pqc-audit from codemod-models a1f98378, `workflow run ... --dry-run --param output=full`, release builds.
- Repos: zod 9758cb66, excalidraw 0d9da45c, trpc a226cdbe8, action-tmate 7a47031 (here); paramiko e930732, hexstrike-ai d689933 (Python worker, stack-runs/python/SUMMARY.md); regex fde4946, memchr 9a17961 (Rust worker, stack-runs/rust/SUMMARY.md).
- Runs interleaved (every build once per round, order rotated), median of 3-5 rounds.

#### Result in one table (vs base, median CPU unless noted)

| repo | best single branch | stack | stack + small wins | peak memory, stack | with drop-take |
|---|---|---|---|---|---|
| action-tmate | bundle: wall 87 -> 24 s (-73%) | -73% | -74% | 165 -> 174 MB | 176 MB |
| hexstrike-ai | pydef: wall 115 -> 29 s (-75%) | -75% | (pydef) | same | 347 MB |
| excalidraw | revpost: -10% | -13.5% (195 -> 169 s) | -17% (162 s) | 554 -> 666 MB | 570 MB |
| zod | fileids: -6% | -3 to -7% (noisy) | -4 to -13% CPU, wall -13 to -21% | 330 -> 387 MB | 340 MB |
| trpc | none above noise | -5.5% | -6% | 325 -> 404 MB | 334 MB |
| paramiko | pydef: about -6% | about -6% | a318d49: -5% | same | same |
| regex, memchr | none | within ±2% | not measured | same | same |

Output identical to base on every run of every build (over 300 runs across the three machines).

#### What each branch does here
- **bundle-perf** is the whole action-tmate win (the bundled dist file). loo-bundle on action-tmate: 88 s, same as base.
- **python-definition-perf** is the whole hexstrike-ai win (one 17k-line file re-parsed per lookup at base).
- **reverse-postings** is most of the excalidraw win (-10% alone) and all of the extra memory (+100 to +120 MB on every JS repo; loo-revpost is back at base memory).
- **dataflow-fileids**: -5 to -8% on zod and excalidraw alone; inside the stack its share is inside the noise.
- **rust-view-cache**: no change on regex or memchr above ±2%.

#### Interactions
- **No changes cancel out.** Round 1 suggested the stack without bundle-perf was faster on zod and excalidraw; rounds 2-3 show loo-bundle = stack (excalidraw 49.6 vs 48.7 s, zod 56 vs 53 s). It was noise.
- **Small wins add on top.** On excalidraw (spread 5-7%, 5 rounds): stack 168.6 s CPU, stack + small wins 161.6 s (-4% more). On zod wall drops more than CPU (53 -> 47 s wall, 130 -> 128 CPU), so 242ed07's single walk mostly removes a serial wait.
- **pqc-memory and memory-admission on top of the stack** give -1 to -2% CPU on excalidraw and nothing measurable on zod or trpc, and don't lower peak memory. On this machine memory never limits the worker count for these repos.
- **Rust and Python**: no interaction seen (stack ≈ the one branch that matters; every loo-X ≈ stack except leaving out that branch).

#### Memory: why the stack used more, and the fix
**Before.** The stack's peak memory was 17-25% above base on zod, excalidraw and trpc. A trace of memory every 0.5 s on excalidraw shows memory grows through the TypeScript step (step 3) with a fixed 20 threads, so it isn't per-worker memory: at the start of step 3 the stack already held 475 MB vs base's 344 MB.

reverse-postings keeps the JS workspace (parsed files, value-flow facts, tables) when one step's provider is dropped, for the next provider with the same key (root + module-resolution mode). In pqc-audit, step 3-pre runs with 2.1 module resolution (its code doesn't import codemod:semantic, and pqc-audit's codemod.yaml names no engine, so it runs in 2.1 compatibility mode) and step 3 with 2.2 resolution. The keys differ, so step 3 never takes the kept state. But `take()` left it in place, so 3-pre's 845 files stayed alive for all of step 3 and were only replaced when step 3's own state was kept.

**Change** (b8f551cd3, `crates/language-javascript/src/kept.rs`): `take()` always removes the kept state and drops it when the key or epoch doesn't match.

```rust
// before
let kept = {
    let mut kept = KEPT.lock();
    if !kept.as_ref().is_some_and(|kept| kept.key == *key) {
        return None; // state stays in KEPT for the whole next step
    }
    kept.take()?
};
if kept.epoch != EPOCH.load(Ordering::SeqCst) {
    return None;
}

// after
let kept = KEPT.lock().take()?;
if kept.key != *key || kept.epoch != EPOCH.load(Ordering::SeqCst) {
    return None; // dropped here, outside the lock
}
```

**Numbers** (3 interleaved runs, stack vs stack + fix): peak RSS excalidraw 665 -> 570 MB, zod 388 -> 340, trpc 405 -> 334 (all at base level again). CPU and wall within noise (excalidraw 185 vs 186 s, spread 7-20%). Output identical. Engine +5 / -9; simpler because one branch and one nested block go away and `take()` now has one rule: whatever was kept is consumed.

What it gives up: if a provider with key A is followed by one with key B that keeps nothing (a TypeScript checker ran), then by A again, the third provider no longer finds A's state. pqc-audit doesn't do that; the old code only kept it by accident of `KEPT` holding one state.

**Memory cap test** (cgroup memory limit, no swap, excalidraw, 2 runs each):

| cap | base | stack | stack + drop-take | stack + memory-admission |
|---|---|---|---|---|
| 600 MB | finishes (60-63 s) | killed at ~27 s | finishes (55-67 s) | killed at 60 s once; once stalled until my 7-minute timeout |
| 520 MB | killed | killed | killed | killed |

memory-admission can't save a run here: it shrinks the worker pool, but the growth is the shared semantic state, not the workers. Under a hard cap just below its need, it once kept the process at the limit, re-reading its own code pages from disk (1 GB/s reads, 50% system time) for 17 minutes instead of failing. Worth a look before it ships: a run that stalls is worse than one that fails.

**Idea, workflow side (not measured, not an engine change):** if pqc-audit's step 3-pre ran with the same module resolution as step 3 (an `engine: "2.2"` in codemod.yaml, or importing codemod:semantic in 3-pre), step 3 could take 3-pre's 845 parsed files instead of parsing them again, which is what reverse-postings' keeping was built for.

#### What's on duet/perf-stack now (b8f551cd3)
1. 0a3a12204: merge of rvc, pydef, revpost, fileids (incl. bundle). Only conflict: PERF-NOTES.md, both versions concatenated.
2. 730de1aab = 6f65c10, cea7c248b = 242ed07, 32aca44e5 = a318d49 (cherry-picked, clean).
3. b8f551cd3: drop-take.

Checked: output identical to base on zod, excalidraw, trpc, action-tmate, paramiko, hexstrike-ai, regex (one run each); language-javascript, language-python, language-flow tests pass. Engine lines vs base: the five branches +1662 / -303; small wins + fix on top +67 / -31.

#### Round 2: the newer small wins (duet/perf-stack 03bca8756, pushed, on top of b8f551cd3)
Cherry-picked in this order: duet/perf-python 15944bb, b5a8ff4, 5d4f0bf; duet/perf-small-wins e370f30, 294eaa3, 0ce80b7, cce4233, f7118f5; duet/perf-ts-types b177d25, b5a4ceb; duet/perf-framework-engine-stack 9883106 (= 9faa1c8), ad69ff7, ccee12c (= 114edd1), 7466af9, 355c904; duet/perf-py-callers 06fa7ba.

Conflicts, all resolved by keeping both sides:
- f7118f5 (package.json once) vs reverse-postings in accurate.rs: both add fields to the analyzer, its initializer and its "new content" clear list; kept all.
- b177d25 (property-name index) vs reverse-postings: language-flow/lib.rs exports (both lines kept) and accurate.rs, where both add a FlowHost method next to each other (domain_stamp and property_index, both kept).
- 45acd76 (export name by range) left out: it conflicts with bundle-perf's lookups in cache.rs, and 355c904 does the same export-name lookup (FRAMEWORK-ENGINE.md says to keep one).

**Numbers** (3 interleaved rounds; stack = b8f551cd3):

| repo | base wall / CPU s | stack CPU vs base | v/stack3 wall / CPU s | v/stack3 CPU vs base | peak RSS base -> v/stack3 |
|---|---|---|---|---|---|
| excalidraw | 62.5 / 214.7 | -12% | 37.2 / 136.8 | **-36%** (wall -41%) | 557 -> 566 MB |
| zod | 58.0 / 144.1 | -1% | 48.7 / 126.7 | -12% (wall -16%) | 326 -> 366 MB |
| trpc | 16.6 / 58.1 | -6% | 15.0 / 52.8 | -9% | 323 -> 342 MB |
| action-tmate | 88.6 / 90.0 | -69% | 20.7 / 22.6 | -75% | 161 -> 176 MB |
| hexstrike-ai | 120.3 / 138.2 | -76% | 24.7 / 28.2 | -80% | 351 -> 354 MB |
| paramiko | 9.6 / 25.3 | -22% | 8.0 / 19.7 | -22% | 339 -> 350 MB |
| regex | 28.8 / 81.3 | -5% | 28.6 / 81.3 | 0% | same |

Spreads 2-21% (this machine); the excalidraw, action-tmate and hexstrike-ai gaps are far outside them, the zod and trpc ones about at the edge. Output identical to base on all 7 repos, every run. Engine lines for round 2: +474 / -138. Tests of the 7 crates it touches (codemod-sandbox, butterflow-core, language-core, language-flow, language-javascript, language-python, codemod-workflow) pass.

**Per entry: engine lines and what each buys** (engine lines exclude tests, counted per commit on duet/perf-stack; they sum to more than the round's +474 / -138 because cce4233 rewrites e370f30's lines). "Measured here" is the stack without that one entry vs the full stack (03bca8756), 3 interleaved runs, median CPU, so the number is what the entry adds on top of everything else. For the full stack, CPU spread was 13% on excalidraw and 7% on zod, so differences under about 5% are noise. Entries with no number here use the number their own thread measured alone vs base (SMALL-WINS.md), on the repos it names. Findings: identical in every run.

| entry (commit on stack) | engine lines | measured here: CPU the entry saves (excalidraw / zod) | its own thread's number | flag |
|---|---|---|---|---|
| ad69ff7 findAll/find visit only nodes of the rule's kinds (773309dff) | +134 / -25 | **9.4% / 13.3%** (turned off for the test, since later entries build on it) | framework step: cypress -50% (with the rest of 355c904's set) | |
| b177d25 property-flow questions from an index of names (8dd374c59) | +80 / -10 | -0.5% / -3.4% (noise; and zod peak memory +12 MB) | cal.com -4%; n8n gets further (still doesn't finish). **On its own targets (below): cal.com CPU -4%, TypeScript step -23%; n8n subset flat** | over 40 lines; under 2% on excalidraw and zod, but pays on cal.com |
| 355c904 member and export names by range (fa3474949) | +64 / -20 | -1.8% / 0.7% (noise) | framework step on cypress and hyperframes. **On its own targets (below): framework step -33% cypress, -34% hyperframes; -12% / -18% with the Express model fix** | over 40 lines; under 2% on excalidraw and zod, but pays on the timeout repos |
| 7466af9 imports.get once per file (ba688a6a0) | +55 / -13 | -4.0% (noise) / **12.0%** | framework step (no number for it alone) | |
| 294eaa3 step's files checked against the target once (9e32f09e0) | +36 / -17 | 2.2% / -0.1%; halves system time on both (excalidraw 6.6 -> 3.1 s, zod 2.7 -> 1.4 s) | vite -5.6%, zod -1.7% | (36 lines: just under the bar) |
| e370f30 + cce4233 no path resolved for a pending-file lookup while nothing is pending | +21 / -7, then +13 / -21 (together +8 / -2) | not measured | path fixes stacked: excalidraw -1.7%, cal.com -5.2%, vite -5.9% | |
| 0ce80b7 pinned file found by the path as given | +7 / -6 | not measured | vite -4%, paramiko -4.4% | |
| 5d4f0bf Python entry-point list once per step | +21 / -10 | not measured (Python) | hexstrike-ai -5% | |
| b5a4ceb JS entry-point list once | +20 / -10 | not measured | excalidraw -9% | |
| f7118f5 package.json read once per directory | +17 / -1 | not measured | n8n subset -15%, cal.com -3%, excalidraw flat | |
| b5a8ff4 stores on `this` looked for only in the class's methods | +10 / -0 | not measured (Python) | netbox subset -12%, paramiko flat | |
| 9faa1c8 findAll skips kinds the matcher can't match (955f34e08) | +9 / -0 | not measured | within noise alone (rule matching 4.4% -> 0.04% of CPU) | |
| 06fa7ba call-graph answer keeps the file text without copying (03bca8756) | +9 / -10 | not measured | saleor -5% per question | |
| 114edd1 node at a byte range via tree-sitter (ffc00f133) | +4 / -14 | not measured | hexstrike-ai -6% | |
| 15944bb call-graph file group looked up from the newest end (e7a855416) | +2 / -1 | not measured | saleor -36% per question | |

How to read the two flags. Both entries were written for repos other than these two: the property-name index for cal.com and n8n (where per-property file scans dominate), and the export-name lookup for the framework step on the timeout repos (cypress, hyperframes). On excalidraw and zod they add code for no measurable gain. Under the simpler-code rule, I'd keep them only if Dev counts cal.com, n8n and the timeout repos as targets. The other two large entries (findAll kinds, imports.get once) pay for their lines here.

##### The two flagged entries on their own targets (Dec 13)

Same leave-one-out as above: the full stack (03bca8756, bin `stack3`) against the stack with that one entry reverted (`l-propidx` = without b177d25, `l-exportnames` = without 355c904), interleaved, alternating which goes first. "Saved" is the per-round paired difference (without minus with, over without), median of the rounds; the machine drifted about 15-20% over the TypeScript session, so the per-round pairs are steadier than the medians in the tables. Step times come from the run's own step events. 4 vCPU, load about 1-4 (other runs of mine were the only load).

**b177d25 (property-flow questions from an index of names) on cal.com and the n8n subset.** Full pqc-audit 2.0.1 (codemod-models a1f98378), 5 rounds. cal.com ae027bb with `.yarn/releases/yarn-4.12.0.cjs` removed, as in PROFILE-ts-calcom.md. n8n subset: the 55 smallest packages under `packages/@n8n` of n8n 62f9362 (by file count) plus the root package.json, pnpm-workspace.yaml, tsconfig.json and tsconfig.configs.json, 3,116 files (the small-wins thread used 3,114 by the same recipe).

| repo | CPU with / without (median s) | CPU it saves | wall it saves | TypeScript step (step 4) it saves | peak RSS |
|---|---|---|---|---|---|
| cal.com | 230.6 / 234.5 | **4.1%** (per round 1.2, 9.3, 1.6, 4.1, 4.3) | 7.2% | **23%** (19.5 vs 25.0 s; every round 17-31%) | +22 MB (952 vs 930) |
| n8n subset | 116.8 / 117.4 | 0.4% | 0% | 4.6% (12.4 vs 12.4 s median; per round -2.5 to 6.8) | +13 MB |

Output identical with and without, every run (cal.com ed3b727a51ef1927, n8n subset 5ddf4ef3c4483975).

**355c904 (member and export names by range) on the framework step, cypress and hyperframes.** pqc-audit 2.0.1 with a `return` right after step 3-pre, the same cut as framework-profile-b/harness/workflow-base.ts, so the run is steps 1, 2 and the framework step. 3 rounds each, once on the stock models and once with the Express model fix (framework-package patch 06dd0246 applied to a copy of codemod-models). cypress a0564a38, hyperframes f5ab8f2a, as in FRAMEWORK-PROFILE-B.md. Both finish without the model fix on the stack, so the fix wasn't needed to finish; both are here because Dev's shipped setup will have it.

| repo, models | framework step with / without (median s) | framework step it saves | CPU it saves | wall it saves | peak RSS |
|---|---|---|---|---|---|
| cypress, stock | 178.2 / 264.4 | **33%** (32.1-33.0) | 21% | 29% | +28 MB (1,196 vs 1,168) |
| hyperframes, stock | 209.2 / 316.0 | **34%** (31.1-35.9) | 26% | 27% | +98 MB (6,971 vs 6,873) |
| cypress, model fix | 9.5 / 10.8 | **12%** (8.6-15.7) | 2.4% | 3.4% | +24 MB |
| hyperframes, model fix | 69.4 / 87.3 | **18%** (14.7-25.3) | 11% | 8% | +108 MB (7,622 vs 7,514) |

Output identical with and without, every run (stock: cypress 4742d027e8e028b7, hyperframes a5a2b38f86cbd8fa; model fix: cypress 05efa14d419656d0, hyperframes b05040be1b3f8d13). The stock and model-fix digests differ only by the workflow file's path in `run_started`; with that path masked they match (cypress 1ae31424053fd443, hyperframes 6aa0d4f9a9182ca0 sorted), so the model fix doesn't change findings either.

**What this means for the two flags.** Both pay well over 2% on the repos they were built for, so neither is a removal candidate: 355c904 takes a third off the framework step on the two timeout repos (12-18% once the model fix lands), and b177d25 takes about a quarter off cal.com's TypeScript step (4% of the whole run). b177d25 does nothing measurable on the n8n subset, whose TypeScript step is small; its n8n claim rests on the full repo, which still doesn't finish, so I couldn't repeat it here. Its memory cost is 13-25 MB on these repos.

Raw logs and scripts: `stack-runs/own-targets/` (`own-ts.log`, `own-fw-fix.log`, `own-fw-nofix.log`; `matrix2.sh` runs a prepared tree without `git clean`, `run.sh` takes `WF` for the workflow path and `CAP` for a kill timeout, `logsum.py` prints the tables).

Interaction: excalidraw is where the newer wins compound (stack -12% -> -36%), consistent with the TS thread's b5a4ceb (-9% alone) plus the framework-engine and path fixes each taking a share of what's left. zod's peak memory goes up 25-40 MB (property-name index, as the TS thread saw).

#### Not included, and why
- Warm-cache prototypes 4bb8a5d, 7e70c5e: help only a second run of an unchanged repo, and add a new layer.
- pqc-memory, memory-admission: no measurable gain on top of the stack on these repos; merging them needed two hand fixes (for_each_file.rs: retire check before the recycle check, with `pool` passed into `isolate_run`; worker.rs: `heap_budget` added to `WorkerOptions`'s Clone). Local branches v/stack-pqcmem, v/stack-memadm, v/stack-mem.
- Ruff 0.14.3 bump: output not identical (Dev to decide).
- 45acd76: see round 2 (355c904 covers it).

#### Dead ends
- Memory-capped runs with memory-admission to show "lower memory -> more workers -> lower wall": on JS repos the memory isn't per-worker, so there is nothing to show. Lowering the shared state (drop-take) is what lets the run fit.

#### Files
Raw runs: logs and summaries in stack-runs/js/ (p2 = 13 builds x 3 rounds, p3 = 5 rounds, p4 = drop-take, cap = memory caps).
Scripts: stack-runs/ (matrix.sh, summ.py, norm2.py, run.sh, timeit.py, capped.sh, cmatrix.sh, rsstrace.sh).

---

## G. Small wins (stream file SMALL-WINS.md)

Folded in as written by its stream thread (SMALL-WINS.md, 2026-12-13 10:45 UTC).

### Small wins

One line each: branch, commit, what it does, delta alone, engine lines added/removed.

- duet/perf-ts-types 6f65c10: dataflow member lookup skips the "who stores this property" walk unless some binding in the file stores that property name. Alone vs 06c07e503 (3 interleaved runs, median CPU): zod -17.7% CPU (167.6 -> 138.0 s), -27% wall; trpc and excalidraw flat (within 1%). Output identical. Engine +8/-2 (incl. 3 comment lines).
- duet/perf-research-prototypes 4bb8a5d (Job B): keep function summaries on disk between runs (warm second run on an unchanged repo only; any edit means cold). Warm vs 06c07e503, 3-5 interleaved runs, median: zod -14% wall / -30% CPU; excalidraw, trpc, paramiko, regex flat (within 4%). On top of Dev's 5 perf branches: zod -22% wall / -36% CPU combined; excalidraw slightly worse than the stack alone (-17% vs -23%). Output identical. Engine +267/-1. Not recommended: only zod gains.
- duet/perf-research-prototypes 7e70c5e (Job B, not at branch tip): keep whole semantic answers on disk between runs (unchanged repo only). Warm vs base: zod -76% wall, regex -34%, excalidraw -24%, trpc -15%, paramiko -15%. Output identical. Engine +590/-0, a new layer; only worth it if warm reruns of an unchanged repo matter.
- duet/perf-python a318d49: Python module lookups answered once per (directory, module name) per step instead of re-checking disk on every call-graph hop. Alone vs 06c07e503 (3 interleaved, median CPU): accelerate -10.3%, paramiko -5.2%, hexstrike-ai -3.0%; system time halves. Output identical. Engine +49/-20 (20 moved). Rerun (quieter): accelerate -14% wall/CPU, paramiko -6%/-7%; halves the Python caller index build on saleor (7.3 s -> 3.4 s).
- duet/perf-ts-types 242ed07: JS analyzer walks the workspace once instead of once per property-flow question (cal.com: 809 walks to 1). Alone vs 06c07e503, cal.com (3 interleaved runs, spread under 2%): CPU 373.5 -> 291.2 s (-22%), wall 116.5 -> 84.3 s (-28%), sys 46.5 -> 14.3 s, RSS same. On top of 6f65c10: same. On top of dev/2.2.2-dataflow-fileids + 6f65c10: 369.4 -> 294.6 s CPU (-20%). Output identical. Engine +13/-2 (3 comment lines).
- duet/perf-python 15944bb: callers answers look for their file group from the newest end instead of the first (one word, `.rev()`). saleor repeated callers question 411 -> 263 ms per answer (-36%); paramiko and accelerate flat; output identical. Engine +2/-1. Pays off most where the workflow repeats big callers questions (saleor); stacks with a318d49.
- duet/perf-small-wins e370f30: a lookup in the sandbox's "files written but not yet saved" table no longer resolves the path (one readlink per path part) while the table is empty, which is every lookup in a dry run. Path resolutions (readlink calls): vite 384k -> 294k, zod 229k -> 214k. Alone vs 06c07e503 (6 interleaved runs, median CPU, spread up to 25% on this machine): vite -2.9%, zod -1.0%, paramiko -2.3%, memchr +3.9%, excalidraw +0.8%, all within noise. Output identical. Engine +21/-7; follow-up cce4233 makes it a 4-line helper, fix 1 total +8/-2.
- duet/perf-small-wins 294eaa3: the semantic "is this file inside the target" check resolves a step's files once when the step starts, instead of on every lookup (and the step's file list is no longer resolved a second time beforehand). With fix above: zod readlinks 214k -> 86k; alone on excalidraw 948k -> 436k. Alone vs base (6 runs): vite -5.6%, zod -1.7%, paramiko -2.6%, memchr +1.3%, excalidraw +8.0% (noise: it makes fewer system calls). Output identical. Engine +35/-16.
- duet/perf-small-wins 0ce80b7: the file snapshot that semantic answers read from finds a file under the path as given before resolving it; files are stored under resolved paths and lookups mostly already use them. Alone vs base (6 runs): vite -4.0%, paramiko -4.4%, memchr -1.7%, zod -1.4%, excalidraw +2.9% (noise). All three stacked: readlinks zod 229k -> 24k, vite 384k -> 79k, excalidraw 948k -> 36k; CPU vite -5.9% / wall -6.9%, paramiko -4.8%, excalidraw -1.7%, memchr +0.4%, zod +2.8% (noise). Output identical (paramiko compared without its Python definition tallies, which differ run to run at base too). Engine +7/-6.
- duet/perf-split 114edd1 (measured by the Python stream, on top of duet/perf-python 15944bb): node lookup by range via tree-sitter. saleor callers answer 229 -> 172 ms (-25%); hexstrike-ai pqc-audit wall -8%, CPU -6%; paramiko/accelerate flat; output identical. Stacks with 15944bb: together they take saleor's repeated answer from 411 to about 172 ms.
- duet/perf-ts-types b177d25: property-flow questions look only in files that mention the property name (one name -> files table per analyzer, dropped on new content). On top of 6f65c10+242ed07, 3 interleaved runs, median CPU: cal.com -4% (300.6 -> 287.4 s, wall 87.4 -> 80.7 s), zod/trpc/excalidraw flat; RSS +10 MB. n8n (25-min cap, one run each): TypeScript step got 150 of 15,062 files with 1+2, 3,000 with 1-3, 4,950 with 1-4; still doesn't finish, but worth keeping. With small-wins f7118f5+45acd76 stacked on all four: 4,500 files in 13 min vs about 4,300 without them (about +5%, one run each). Output identical. Engine +80/-10 (about 25 comment/doc lines).
- duet/perf-ts-types b5a4ceb: entryPoints() list built once per analyzer, dropped on new content or new rules. On top of b177d25: excalidraw (no node_modules) CPU -9% (228.5 -> 207.7 s), wall -12% (63.6 -> 55.9 s); cal.com, zod, trpc flat. Output identical. Engine +20/-10 (10 of each is the same code re-indented inside the build closure).
- duet/perf-ruff-0.14.3 7a806c099 (Python caller-index stream, NOT output-identical, Dev to decide): Ruff/ty 0.14.0 -> 0.14.3, which has ty's fix for endless recursion on a self-referencing generic type alias. free-claude-code: pqc-audit went from never finishing (step 3e past the 20-min cap) to 160 s. Elsewhere, 3 interleaved runs, median: paramiko wall +24% / CPU +28% / RSS 338 -> 588 MB, accelerate +8% / +6%, hexstrike-ai +2%. Output differs on paramiko (3 findings' reach) and hexstrike-ai (6 more requests.Session calls), same on accelerate. On top of duet/perf-python (a318d49+15944bb), free-claude-code: wall 165 -> 133 s (-19%), CPU 640 -> 514 s (-20%), output identical to Ruff 0.14.3 alone; adding duet/perf-stack 0a3a122 on top: wall 126 -> 112 s (-11%), CPU 487 -> 429 s (-12%), output identical. Engine +6/-1 plus Cargo files. Details: PY-CALLERS.md.
- duet/perf-py-callers 06fa7badf: a call-graph answer keeps the index's shared file text instead of copying it (twice) per file. saleor repeated callers question, 3 interleaved rounds: flat on base (387 -> 391 ms, noise), -5% per ask on the old-Ruff stack (171.7 -> 163.1 ms; perf-stack + perf-python + 114edd1 + e370f30/294eaa3/0ce80b7), CPU -3%, RSS -10 MB. Interaction: only shows once 15944bb and 114edd1 remove the larger costs. paramiko, accelerate flat, output identical. Engine +10/-11. Details: PY-CALLERS.md Change 2.
- duet/perf-small-wins (path fixes above, stacked e370f30+294eaa3+0ce80b7) on cal.com ae027bb minus its yarn bundle, codemod-models pqc-audit a1f9837, 3 interleaved runs: CPU -5.2% (358 -> 340 s), wall -4.9%, system time -26%; fix 2 alone -2.0%, fix 3 alone -4.2%, fix 1 alone flat. Spread under 4%. Output identical.
- duet/perf-small-wins f7118f5: the JS analyzer reads and parses a directory's package.json once (kept by directory, dropped with its other caches) instead of once per function entry points ask about. Alone vs 06c07e503 (codemod-models pqc-audit, 3 interleaved runs): n8n subset (55 packages under packages/@n8n, 3,114 files) CPU -15.4%, wall -16.5%; cal.com -3.1%; excalidraw flat (no node_modules there, so package.json parsing is 0.3% of its profile). Output identical. Engine +17/-1.
- duet/perf-small-wins 45acd76: a declaration's export name is found in one map per file (built on the first question) instead of scanning every symbol and then every export per function. Alone: n8n subset -2.4%, cal.com -2.2%, excalidraw -1.5% (all near noise). Output identical. Engine +24/-11.
- All five stacked (duet/perf-small-wins 45acd76) vs base, codemod-models pqc-audit: n8n subset CPU -19.9% / wall -20.7% (spread 3%); excalidraw -7.9% / -9.8%, system time halved; cal.com -5.1% / -4.6%. Output identical (excalidraw: two "experimental API" notices can swap order, a race between workers; same lines when sorted).
- duet/perf-python b5a8ff4: class member lookup looks for this.x stores only inside the class's methods, not across the whole file (language-flow, shared). netbox subset -16% wall / -12% CPU alone, -18% / -14% on top of Dev's python-definition-perf + small-wins + split; paramiko and accelerate flat; findings identical. Engine +26/-4.
- duet/perf-split 9faa1c8: findAll passes the rule's "kinds it can match" to ast-grep, so it stops asking the rule about every other node. Profile share on hexstrike-ai (stack): rule matching under findAll 4.36% -> 0.04% of CPU; findAll itself stays ~20% (the tree walk is 71-76% of it). Wall/CPU alone vs base and on the stack: within this machine's 10-30% noise on hexstrike-ai, action-tmate, zod (3 interleaved runs). Output identical. Engine +10/-0 (+1 Cargo.lock line).
- duet/perf-split 114edd1 (own numbers, on stack + 9faa1c8): node-by-range share 2.68% -> 0.26% of CPU on hexstrike-ai, 0.69% -> 0.05% on action-tmate; hexstrike-ai median wall 40.5 -> 37.9 s, CPU 48.8 -> 44.0 s (noisy); action-tmate, zod flat. Output identical. Engine +4/-14. Interaction: Dev's bundle-perf 8b7f3db fixes the other range scan (find_node_at_range); no overlap, both apply.
- duet/perf-python 5d4f0bf: the Python provider builds the workspace entry-point list once per step (same build-once holder as its callers table; mirrors the TS thread's b5a4ceb for JS). saleor entryPoints() 30 ms -> 2.9 ms per ask; pqc-audit on top of changes 1-3: hexstrike-ai -4% wall / -5% CPU, netbox subset -1.5%, paramiko and accelerate flat. Output identical. Engine +21/-10.
- codemod-models duet/framework-one-pass 06dd0246 (not pushed; bundle/patch in framework-package/): Express 4/5 model answers repeated lookups once per file (callee → calls map, one assignment search per scope, valueOf and import list memoized, bindingTable cache check by tree id instead of copying the file's text). pqc-audit framework step (3-pre), base: hyperframes capped -> 397 s, migrate/lossless/dmr capped -> 110-167 s, strix 847 -> 13 s; on duet/perf-stack 3-118 s, all 7 repos + hyperframes finish. Output identical. Package +134/-38 (both majors), engine 0. Not small: listed here for the stack interaction (perf-stack's cheaper lookups x fewer lookups: 3-9x faster together than the change alone).
- duet/perf-framework-engine-stack 355c904 (framework pass, engine side; not small, logged here for the stack picture): findAll visits only nodes of the rule's kinds, imports.get once per file, member/export names by range, node-by-range via tree-sitter (114edd1). On top of duet/perf-stack 0a3a122, pqc-audit to step 3-pre, round 1: cypress 3-pre 446 -> 223 s (-50%), hyperframes 447 -> 259 s (-42%), claudexor 5.1 -> 4.8 s; with the Express model patch 06dd0246 also applied: migrate 16.9 -> 11.3 s, cypress 12.6 -> 10.8 s, hyperframes 107 -> 82 s. Output identical in every pair. Engine +270/-72. Interactions: drops bd6c126, 0c9cfcd, 250aa79, 8c106ed from duet/perf-framework-engine because 8b7f3db already does them; the export-name map duplicates small-wins 45acd76 (keep one). Details: FRAMEWORK-ENGINE.md.
- duet/perf-stack b8f551cd3 (stack thread): the JS kept state (reverse-postings' parsed files kept for the next step) is dropped when the next provider has a different key, instead of staying alive through that whole step. In pqc-audit the framework step (3-pre) resolves modules in 2.1 mode and the TypeScript step (3) does not, so step 3 never takes 3-pre's 845 files but held them until it finished. On the stack, 3 interleaved runs: peak RSS excalidraw 665 -> 570 MB (-14%), zod 388 -> 340 (-12%), trpc 405 -> 334 (-18%), all back to base level; CPU and wall within noise. Under a 600 MB memory cap excalidraw finishes with it and is killed without it. Output identical. Engine +5/-9. Details: STACK.md.
- n8n (TS-TYPES thread, Dec 13): duet/perf-ts-types changes 1-4 + all of duet/perf-small-wins + CODEMOD_FLOW_CACHE_MB=4096 finishes pqc-audit for the first time: 24.8 min wall, 4,818 s user + 891 s sys, peak RSS 7.0 GB, TypeScript step 17.4 min. With the default 256 MB facts cache the same build needs about 45 min for that step. Interaction: the cache size is now the biggest lever on n8n.
- duet/perf-ts-types f62a3ec: default facts cache 256 MB -> 4 GB (CODEMOD_FLOW_CACHE_MB still overrides). zod, trpc, excalidraw, cal.com never reach 256 MB of facts (peaks about 32/48/64/144 MB), so they are flat (3 rounds; output identical to base). n8n: makes the run finish (with small-wins stacked), 24.8 min, 7.0 GB peak. Engine +4/-3. Options 2 (budget from RAM) and 3 (smaller facts) written up in TS-TYPES.md.

---

## H. Small wins, shared list (SMALL-WINS-shared.md)

Folded in as written by its stream thread (SMALL-WINS-shared.md, 2026-12-13 07:40 UTC).

### Small wins in shared engine code (duet/perf-small-wins)

Branch: duet/perf-small-wins on codemod/codemod, from 06c07e503. Five fixes, each its own commit, plus one follow-up that makes fix 1 smaller (tip 45acd76).

#### Words used here

- **Resolving a path** (canonicalize / realpath): turning a path into its one true spelling by following every symbolic link. The C library does this with one `readlink` system call per part of the path, so `/home/user/repo/src/a/b.ts` costs about six calls, even when none of the parts is a link.
- **Pending files**: the sandbox's table of files a codemod has written but not saved yet. In a dry run it stays empty.
- **Confined provider**: the wrapper that stops semantic answers (definitions, references, callers) from naming files outside the target folder. It checks every path it is asked about and every path in an answer.
- **File snapshot**: the per-step copy of file texts that semantic answers read from, so every answer in a step sees the same text.

#### How it was measured

Release builds, pqc-audit dry run (`--format jsonl --param output=full`) on zod 9758cb6, paramiko e930732, memchr 9a17961, excalidraw a0351b8, vite b021d81. 4 vCPU machine, idle (load under 1 before each set). Five binaries (base, each fix alone, all three) run interleaved, rotating the order each round, 6 rounds. System calls counted with `strace -f -c`. Output compared with a digest after stripping timestamps and ids.

**Noise warning:** run-to-run spread on this machine is 12 to 25% (CPU steal is visible), so only differences larger than about 5% mean anything. The readlink counts are exact and the same every run.

**paramiko at base is not deterministic** (see the finding at the end): runs are compared without the Python definition tally lines.

#### Fix 1: no path resolving while nothing is pending (e370f30)

- **Before:** every read and every "does this file exist" check in the sandbox resolved the path, holding the table's lock, before looking in the (empty) pending table. The file lister calls this once per walked file and per tracked file, so vite paid 90k readlinks for nothing.
- **Change:** look at whether the table is empty first; resolve the path only when there is something to find.
- **Numbers:** vite readlinks 384k -> 294k, zod 229k -> 214k. CPU alone: vite -2.9%, others within noise.
- **Lines:** engine +21 / -7 in e370f30, which was not simpler: it moved the lookup into a closure. cce4233 replaces it with the smaller version, same effect: one 4-line function both lookups call, read and presence keep their original shape. Fix 1 total vs base: +8 / -2.
- **Why simpler:** the "skip when empty" rule lives in one function next to `key`, and the two lookups each lost a nested resolve call.

#### Fix 2: check a step's files against the target once (294eaa3)

- **Before:** the confined provider resolved the path for every lookup and every answer, so a step asking 1,000 questions about the same 50 files resolved those paths thousands of times. The step also resolved its whole file list once before making the provider, separately.
- **Change:** the provider resolves the step's files once when it is made and keeps the set; a path in that set needs no further check. The earlier separate pass over the file list is gone (the provider's own set is used to index up front). `ConfinedProvider` keeps one constructor.
- **Numbers:** excalidraw alone 948k -> 436k readlinks; zod with fix 1: 214k -> 86k. CPU alone: vite -5.6%, others within noise.
- **Lines:** engine +35 / -16; without comments and blank lines about +24 / -17. Not smaller.
- **Why simpler, and where it isn't:** a step's files are now resolved in one place instead of two (the separate pass in `for_each_file.rs` is gone), and `ConfinedProvider` still has one constructor. The cost is a new field (the resolved set) and an `index` flag on `semantic_provider_for`, because the set is now filled for every step while up-front indexing still only happens for up-front steps. A smaller version (fill the set only for up-front steps, no flag) would drop about 4 lines but lose the gain on steps that are not up front.

#### Fix 3: find a snapshot file by its path as given (0ce80b7)

- **Before:** the file snapshot resolved the path on every read, even though it stores files under resolved paths and almost every caller already passes one.
- **Change:** try the path as given first; resolve only when that misses.
- **Numbers:** all three together: zod 229k -> 24k readlinks (-90%), vite 384k -> 79k (-79%), excalidraw 948k -> 36k (-96%). CPU stacked: vite -5.9% (wall -6.9%), paramiko -4.8%, the rest within noise.
- **Lines:** engine +7 / -6.
- **Why simpler:** same size; the lookup reads as two plain tries, and the common case does no system call.

#### Path fixes on cal.com (codemod-models pqc-audit)

cal.com ae027bb with `.yarn/releases/yarn-4.12.0.cjs` removed (as in PROFILE-ts-calcom.md), codemod-models a1f9837 `packages/pqc-audit`, 3 interleaved rounds, spread under 4%:

| build | CPU s | vs base | wall s | sys s |
|---|---|---|---|---|
| base | 358.4 | | 111.0 | 48.7 |
| fix 1 alone | 359.5 | +0.3% | 113.1 | 47.2 |
| fix 2 alone | 351.1 | -2.0% | 108.6 | 42.7 |
| fix 3 alone | 343.4 | -4.2% | 107.5 | 41.1 |
| all three | 339.7 | -5.2% | 105.6 | 35.8 |

Fixes 2 and 3 each remove one of the two callers the cal.com profile named (`ConfinedProvider::contains`, `snapshot::key`); together system time drops 26%.

#### Fix 4: read each directory's package.json once (f7118f5)

- **Before:** entry points ask, for every function in the workspace, which package its file belongs to. Each answer walked up the directories reading `package.json` files and parsed the nearest one with `serde_json`, then threw it away: about a million parses on the excalidraw profile, 133k per entryPoints call on n8n.
- **Change:** the answer depends only on the file's directory, so `package_of` keeps it by directory (`Arc<PackageInfo>`), dropped in `clear()` with the analyzer's other caches. The old body is now `read_package`.
- **Numbers (codemod-models pqc-audit, 3 interleaved runs):** n8n subset CPU 227.7 -> 192.6 s (-15.4%), wall -16.5%; cal.com -3.1%; excalidraw flat. The n8n subset is the 55 smallest packages under `packages/@n8n` of n8n 62f9362 plus the root package.json, pnpm-workspace.yaml and tsconfig files: 3,114 files, 62 package.json files, runs in about a minute. On my excalidraw checkout (no `node_modules`) package.json parsing is only 0.3% of the profile, unlike the excalidraw profile in PROFILE-ts-excalidraw.md, whose most-parsed files were `node_modules/typescript/package.json`.
- **Lines:** engine +17 / -1.
- **Why simpler, and where it isn't:** it is a new map, which Dev's rule asks to justify. The alternative without one, asking once per file instead of once per function, needs the per-function entry-point query in `language_flow` to change shape for every language, which is more code; the map sits next to the analyzer's existing by-directory maps (`build_layouts`, `declaration_files`) and is cleared with them.

#### Fix 5: export names in one lookup per file (45acd76)

- **Before:** `export_name_at` scanned every symbol in the file for the range, then every export for that symbol, once per function asked about.
- **Change:** the first question builds one range -> name map for the file (first symbol per range, first export per symbol, as the scans picked), and later questions look it up. The scans are gone.
- **Numbers:** n8n subset -2.4%, cal.com -2.2%, excalidraw -1.5%, all near noise. Worth more where files have many symbols and entry points run often (the excalidraw profile measured 5%).
- **Lines:** engine +24 / -11.
- **Why simpler, and where it isn't:** the two nested scans become one map read, but building the map takes more lines than the scans did. A smaller version would only replace the export scan, keeping the symbol scan; it would likely keep most of the gain on files with few symbols, but not on large ones.

#### All five stacked

| repo | CPU vs base | wall vs base | sys |
|---|---|---|---|
| n8n subset | -19.9% (227.7 -> 182.3 s) | -20.7% | 28.7 -> 13.7 s |
| excalidraw | -7.9% | -9.8% | 20.1 -> 10.2 s |
| cal.com | -5.1% | -4.6% | 51.3 -> 39.9 s |

The path fixes and the package.json fix add up roughly: on the n8n subset, package.json alone gives -15%, and the stack -20%. Nothing cancels out. Output identical, except that on excalidraw two "experimental API" notices can print in either order (two workers race to print first; the sorted lines are the same).

#### What it adds up to

Path resolving is close to gone (80 to 96% fewer readlinks), but on these five repos pqc-audit spends most of its time in the codemod's own regexes in QuickJS, so the CPU gain is a few percent at most and only clearly above noise on vite. On the codemod-models pqc-audit, which asks far more semantic questions, the same three fixes give -5.2% on cal.com and halve system time on excalidraw (tables above).

#### Dead ends and notes

- Hardware counters (instructions, cycles) are not available on these machines, so there is no noise-free timing measure.
- The definition parser cache in `sg_node.rs` (`parses`) compares the whole file text on every hit; small (under 1% on excalidraw), left alone.

#### Finding: pqc-audit output on paramiko is not deterministic at base

Six base runs (06c07e503, github pqc-audit) on paramiko e930732 gave six different normalized digests. The only lines that change are the Python definition tallies for "python callee root" (local / external / none), in REPORT.md, the coverage ledger and the run's final output, for example 310 / 826 / 823 one run and 309 / 825 / 825 the next: about 20 of roughly 1,650 lookups land in a different bucket. Everything else is identical. The likely cause is a Python definition lookup whose answer depends on thread timing or on what another worker has already indexed; I have not traced it (Python provider internals belong to the Python thread). Until it's fixed, "output identical" on paramiko can only be checked without those lines.

---

## I. Framework pass, engine side (stream file FRAMEWORK-ENGINE.md)

Folded in as written by its stream thread (FRAMEWORK-ENGINE.md, 2026-12-13 12:26 UTC).

### Framework pass, engine side: answer the same lookup once per file

Status: done (Dec 13). Branches on codemod/codemod, both pushed: `duet/perf-framework-engine` (tip c22a7a0, from 06c07e503) and `duet/perf-framework-engine-stack` (tip 355c904, on duet/perf-stack 0a3a122, with the commits 8b7f3db already covers dropped). No PRs, nothing merged.

#### Words used here

- **Framework pass**: pqc-audit 2.0.1 step `3-pre · Framework entry points`. For each JS/TS file it builds Express, Hono, Next and Koa models (codemod-models a1f98378) and asks each for entry points.
- **findAll / find**: the jssg call that returns every node (or the first node) in a file's syntax tree matching a rule, e.g. `root.findAll({ rule: { kind: "call_expression" } })`.
- **Node kind**: the syntax type of a tree node (`call_expression`, `identifier`, ...). Most rules can only match a few kinds.
- **Definition lookup**: `node.definition()` and friends: "which declaration does this name point to?", answered by the JS semantic provider.
- **Reference**: one use of a name in a file, stored by the semantic provider with its byte range.
- **Byte range**: start and end offset of a node in the file's text. Most lookups are "the thing at this range".
- **imports.get(program)**: the jssg call that lists a file's import edges (which file each import resolves to).
- **Member / export name lookups**: "which class member is declared or accessed at this range" and "under what name is this declaration exported".
- **Package side**: the models' own JS code (codemod-models). **Engine side**: the Rust code in codemod/codemod that answers the models' calls. This file is engine side; FRAMEWORK-PACKAGE.md is package side.

#### Why the pass was slow (engine side)

The models ask the same few questions again and again on big bundle files (one 2-8 MB file per slow repo). Each question was cheap to ask but expensive to answer, because the engine answered it by walking the whole file:

- every `find`/`findAll` walked every node in the subtree and asked the rule about each one;
- every definition lookup copied the whole file text and compared it with the cache's copy;
- "the reference at this range" scanned every reference in the file;
- "the node at this range" walked down from the root child by child;
- `imports.get` re-resolved every import of the file on every call;
- member and export name lookups scanned every member access / every symbol.

So a bundle with N nodes and M questions cost about N x M. The fixes make each question cost about "the size of the answer" after one pass over the file.

#### Changes

For each fix: engine lines added / removed (tests excluded, counted on the commit's diff), then one sentence on simplicity. Lines on base 06c07e503 first, then on the stack (duet/perf-framework-engine-stack, on duet/perf-stack 0a3a122) where it differs.

##### 1. findAll visits only nodes of the kinds the rule can match (efb03c7, with 9faa1c8 from duet/perf-split)
- Before: `findAll` walked every node under the start node and asked the rule about each. On cypress's bundle that is millions of nodes per call, thousands of calls.
- Change: the file's root keeps, per node kind, the list of that kind's nodes in tree order, built in one walk the first time a kind is asked for. `find`/`findAll` take the kinds the rule can match (9faa1c8), cut each list down to the start node's subtree by tree position, and test only those nodes. Rules that can match any kind keep the old walk.
- Example: `program.findAll({ rule: { kind: "call_expression" } })` on a 2 MB bundle used to test every node; now it reads the call_expression list once and returns the slice under `program`.
- Lines: +136 / -25 (9faa1c8: +11 / -0). Same on the stack.
- Simpler? Not by line count: this adds a per-file index. The case for it: it replaces the walk that was most of the framework pass's CPU on every slow repo, and `find` and `findAll` now share one search function instead of two loops.

##### 2. Definition lookups share one copy of the file text (bd6c126, 8c106ed)
- Before: each definition lookup copied the file's text into a new String and compared it byte by byte with the cache's copy, to check the file hadn't changed.
- Change: the text is held once as a shared string; the check is a pointer compare, and bytes are compared only when the pointers differ (after which the cache keeps the caller's copy so the next check is a pointer compare again).
- Lines: +142 / -50 on base. Not on the stack: Dev's bundle-perf 8b7f3db (in duet/perf-stack) does the same with `Arc<str>` and `same_text`, so both commits are dropped there.
- Simpler: the "is the cache stale" check is one function instead of a copy-and-compare at each caller.

##### 3. The reference at a range without scanning every reference (0c9cfcd)
- Before: every "reference at this range" scanned all references in the file.
- Change: reference starts sorted once per file; a lookup reads only the few that can contain the range.
- Lines: +33 / -10 on base. Dropped on the stack (8b7f3db's SpanIndex does this).
- Simpler: the accurate and lightweight providers share one lookup instead of keeping two scans.

##### 4. The node at a range with tree-sitter's own lookup (250aa79, with 114edd1 from duet/perf-split)
- Before: walk from the root, child by child, to find the node with a given byte range.
- Change: tree-sitter's `descendant_for_byte_range`, then step out to the outermost node with exactly that range. Empty ranges keep the old walk, because tree-sitter answers them differently.
- Lines: 250aa79 +31 / -0 on base, dropped on the stack (8b7f3db's `first_child_containing` covers it). 114edd1 +4 / -14, kept on the stack.
- Simpler: 114edd1 deletes a hand-written loop in favour of one tree-sitter call; 250aa79 adds code only because it must keep the old walk for empty ranges.

##### 5. imports.get once per file (d63746a)
- Before: `moduleOf` in the Express model calls `imports.get(program)` once per specifier, and each call re-resolved every import of the file (121,484 calls for one 68 KB file on hyperframes; about half the framework pass on claudexor, per FRAMEWORK-PROFILE-B.md).
- Change: the import edge list is kept on the file's root after the first call and dropped with it.
- Lines: +55 / -13. Same on the stack.
- Simpler? It adds one memo. The case for it: a file's imports cannot change within a step, so asking again is pure repeat work, and the memo lives and dies with the file's root (no invalidation code).

##### 6. Member and export names by range (c22a7a0)
- Before: "which member is declared/accessed at this range" scanned every member fact in the file; "under what name is this declaration exported" scanned every symbol, then every export.
- Change: one map per file from range to answer, built on the first question, keeping the old first-match order.
- Lines: +63 / -20 on base, +64 / -20 on the stack.
- Simpler? It adds two maps but replaces two hand-written scans with lookups. Overlap: small-wins 45acd76 builds the same export-name map; a combined branch should keep one of the two.

##### Totals
- duet/perf-framework-engine (on base): engine +460 / -118, tests +81.
- duet/perf-framework-engine-stack (on duet/perf-stack, overlaps dropped): engine +270 / -72, tests +33.

#### Numbers

Machine: 4 vCPU (nproc 4), CPU steal about 0.4% over the session, load average recorded per run (about 1-3 except where noted), release builds with line tables. pqc-audit 2.0.1 from codemod-models a1f98378, workflow cut after step 3-pre (3-pre's outputs are in `run_finished`, so the output check covers the framework pass). 20-minute cap. "Model fix" = framework-package patch 06dd0246 (Express: one assignment search per scope, per-file callee map in callSitesOf, valueOf/imports memo, no text copy in the import cache). Times are 3-pre (the framework step) unless marked wall.

##### On base 06c07e503

Median of 3 interleaved runs (spread in brackets where over 5%).

| Repo | base | engine fixes | model fix | both |
|---|---|---|---|---|
| cypress | over 20 min (capped) | 307 s (305-338; wall 341 s) | 51.0 s (wall 84.9 s) | 11.2 s (11.1-14.6; wall 44.6 s) |
| migrate | over 20 min (capped) | over 20 min (capped, 2 runs) | 121.5 s (wall 123.0 s) | 12.0 s (wall 13.6 s) |
| hyperframes | over 20 min (capped, profile B) | 362 s (334-628; wall 441 s) | 352 s (342-674; wall 432 s) | 119 s (115-155; wall 198 s) |

Round 1 of cypress and hyperframes ran while builds used the machine; it is the high end of each spread (hyperframes round 1 was about twice rounds 2-3). Rounds 2 and 3 are within 8% of each other everywhere.

##### Other timeout repos (repos 1-5 of FRAMEWORK-PROFILE-A), one run each

| Repo | base | engine fixes | model fix | both |
|---|---|---|---|---|
| lossless-cut | over 20 min (capped, profile A) | over 20 min (capped) | 125.1 s (wall 130.9 s) | 12.5 s (wall 18.1 s) |
| typora_plugin | over 20 min (capped, profile A) | over 20 min (capped) | 34.5 s (wall 38.3 s) | 6.7 s (wall 10.4 s) |
| strix | over 20 min (capped, profile A) | 122.8 s (wall 128.8 s) | 14.6 s (wall 20.7 s) | 2.7 s (wall 8.7 s) |

lossless-cut and typora_plugin have the same cause as migrate: the Express 5 model's per-variable assignment scan on one bundle file, which the engine fixes alone don't get past. strix finishes on engine fixes alone. With the model fix, the engine fixes cut the framework step another 5x on all three. Outputs: identical within each repo (lossless-cut 62aee38c, typora_plugin 0f93e657, strix 49be64bc across engine, model and both).

##### On duet/perf-stack 0a3a122

Median of 3 interleaved runs, except hyperframes (round 1).

| Repo | perf-stack | + engine fixes | perf-stack + model fix | + engine fixes + model fix |
|---|---|---|---|---|
| cypress | 451 s (wall 486 s) | 224 s (wall 257 s), -50% | 12.6 s (wall 46.2 s) | 10.9 s (wall 44.6 s), -14% |
| migrate | not run | not run | 15.6 s (15.4-16.9; wall 17.2 s) | 10.9 s (wall 12.5 s), -30% |
| hyperframes | 447 s (wall 526 s) | 259 s (wall 340 s), -42% | 107 s (wall 189 s) | 82 s (wall 162 s), -23% |
| claudexor | 5.4 s (5.1-5.7; wall 54.8 s) | 4.9 s (wall 54.1 s), -9% | | |

Whole-run CPU on cypress (user): perf-stack 576 s -> 347 s with the engine fixes. Peak RSS: +4% on cypress (1.16 -> 1.21 GB), +3% on hyperframes, +1% on claudexor: the per-kind node lists and per-file maps.

claudexor on base, 3 interleaved runs, 3-pre median: base 7.4 s (7.0-8.5) -> engine fixes up to 250aa79 5.8 s (5.6-6.2). Whole run about 57 s either way.

##### Output checks
- Every run that finishes gives the same normalized output within a repo: cypress 3e227c6e, migrate 695adbed, hyperframes 89ee5dec, claudexor 3d0f1f66 (base, engine, model fix, both, stack, stack + engine).
- Against base itself: only claudexor finishes on base (identical). cypress, migrate and hyperframes never finish on base, so their check is "engine vs no engine fix" on the same models (model fix alone vs both; perf-stack vs perf-stack + engine), which is identical everywhere.

#### Dead ends and things not done
- Sharing per-file work between identical files (hyperframes has 20+ identical shader bundles): would need a content-keyed cache across roots. Not simple, left out.
- After the engine fixes, cypress's engine-only profile is QuickJS string work (decoding and comparing file text inside the model): utf8_decode_buf16 29%, js_string_memcmp 28%. That is model-side text copying, already addressed by 8b7f3db's LargeTexts and on the skip list ("jssg binding cost").
- migrate stays slow with engine fixes alone (still capped at 20 min): 76% of its time is the Express model's per-variable scan of every assignment in a scope (package side, fixed by the model patch).

---

## J. Framework pass, package side (stream file FRAMEWORK-PACKAGE.md)

Folded in as written by its stream thread (FRAMEWORK-PACKAGE.md, 2026-12-13 09:52 UTC).

### Framework pass, package side (Express model)

Thread: "Perf: framework pass, one pass per file". Change: one commit on `duet/framework-one-pass` in github.com/devagrawal09/codemod-models, based on a1f98378 (pqc-audit 2.0.1). It was **not pushed**: the git proxy refuses that repository from this channel. The bundle, patch and how to apply them are in `framework-package/` (see its README).

#### Words used here

- **Framework step (3-pre):** pqc-audit's step "3-pre · Framework entry points and Koa middleware context flow". For every JS/TS file it runs four community models (Express 4 or 5, Hono, Next, Koa) and asks each for the file's entry points (routes, handlers).
- **Model:** a package in codemod-models that knows one framework, here `packages/express/4` and `packages/express/5`.
- **findAll:** a syntax search over a file's tree (e.g. "every call expression"). Its cost grows with the file's size.
- **Definition lookup:** asking the engine "where is this name declared?" (`symbols(lang).definition.get(node)`). On a 1.4 MB file each one costs about 2 ms.
- **Callee:** the function a call ends up calling, after following names, `require()` and module exports.
- **Memo:** remembering an answer the first time it's computed, so the same question later is a map read.
- **Base / perf-stack:** engine builds. Base is `dev/2.2.2-integration` 06c07e5; perf-stack is `duet/perf-stack` 0a3a122.

#### Where the time went

The step already visits each file once and runs all four models on it. Express was the whole cost on bundled files: on migrate's 3.8 MB Yarn file, Hono took 0.7s, Next 0.4s and Koa 2.7s, while Express didn't finish in 15 minutes. Inside Express, four things repeated:

1. **Assignment search per name.** `assignedValue` (values.ts) handles `let app; … app = express()`. For each such name it searched the whole enclosing scope for assignments to that one name. Minified code declares many empty one-letter names in huge function scopes, so the same scope was searched hundreds of times (up to 238 ms each on django-modern-rest).
2. **Call sites per function.** When a route is registered on a parameter (`module.exports = (app) => { app.get(…) }`), `passedApp` asks `callSitesOf(fn)` for the calls of that function. `callSitesOf` walked every call in the file and its importers and resolved each one's callee, again for every function asked about: 45,858 calls per function on migrate's Yarn file.
3. **Values and import lists per question.** `valueOf(name)` and a program's import list (`imports.get`) were recomputed every time; on hyperframes, `ffprobe.ts` read the same import list 121,484 times (201s).
4. **Import-table cache check copied the file.** `bindingTable` checked its cache with `cached.text === program.text()`, which copies the whole file's text on every call: 178s on the Yarn file.

#### The change

Before, per name:

```ts
for (const assignment of scope.findAll({ rule: { kind: "assignment_expression",
    has: { field: "left", kind: "identifier", regex: `^${name}$` } } })) { … }
```

After, one search per scope, grouped by name:

```ts
for (const assignment of assignmentsIn(scope).get(name.text()) ?? []) { … }
```

Before, per function:

```ts
for (const program of programs)
  for (const call of program.findAll({ rule: { kind: "call_expression" } })) {
    const target = calleeFunction(call.field("function"));   // resolved again for every fn
    if (target && keyOf(target) === key) out.push(call);
  }
```

After, each file's calls are resolved once into a callee → calls map, and `callSitesOf` reads it:

```ts
return programs.flatMap((program) => callsIn(program).get(keyOf(fn)) ?? []);
```

`valueOf` and the import list are memoized by node key and program key. `bindingTable` now compares the tree's node id first, and copies the text only when the id differs. The entry keeps its tree alive, so no other tree can take that id.

The same edits are in `express/4/src` and `express/5/src`.

**Lines:** +134 / −38 across 6 files, so +67 / −19 per major. That is 4 small memo helpers (about 12 lines each with doc comments) and the per-function `callSites` loop removed. No engine lines changed.

**Why it's simpler:** each fact is computed in one place, once. "Which calls call this function" is now a map read, in place of a loop that re-resolved every call for every function. The callee map replaces the per-function memo instead of adding to it.

#### Output is identical

- pqc-audit stopped after 3-pre (same workflow, plus a return after the step), normalized jsonl compared before and after on the base engine: identical on claudexor, free-claude-code, strix, sahat/hackathon-starter (16 Express entry points), hagopj13/node-express-boilerplate, koajs/examples and honojs/examples (48 Hono entry points). The other timeout repos can't be compared on base, because before the change they don't finish.
- perf-stack: identical on the repos that finish without the change (see below).
- Express model tests (`node --test`, base engine): per-test pass/fail lists identical before and after, 69/76 for express 4 and 61/68 for express 5. The 7 failures in each also fail without the change on this engine.
- Typecheck not run: the codemod type declarations aren't built in this environment.

#### Numbers

Machine: 4 vCPU (Xeon 2.3 GHz), CPU steal under 1%, release builds. Time is the 3-pre step from the run's own step events. Runs before the change had a 20-minute cap for the whole run.

##### Without vs with the change, base engine

The runs before the change went two at a time, so some ran with CPU contention. Capped runs wouldn't have finished anyway.

| repo | before | after |
|---|---|---|
| strix | 847s | 11s |
| migrate | capped | 95s |
| lossless-cut | capped | 123s |
| django-modern-rest | capped | 155s |
| cypress | capped | 55s |
| typora_plugin | capped | 35s |
| hyperframes | capped (still in 3-pre at 1,136s) | 333s |
| claudexor | 5.5s | 4.1s |

##### Median of 3 interleaved runs, with the change

Rounds ran base and perf-stack interleaved, one repo at a time. A second queue (perf-stack without the change, below) ran beside them the whole time, so two runs shared the 4 CPUs. That's why the spread on step time is wide on the short runs (up to ±52% on a 12s step); CPU time spread is 3 to 11%. No rerun was made, since any rerun would have shared the machine the same way. Spread is ± half the min-to-max range, as a share of the median.

| repo | engine | 3-pre step | run wall | CPU (user+sys) | peak RSS |
|---|---|---|---|---|---|
| strix | base | 12.9s ±15% | 19.1s | 32.0s ±6% | 218 MB |
| strix | perf-stack | 2.7s ±7% | 9.5s | 21.9s ±6% | 217 MB |
| migrate | base | 111.1s ±6% | 112.6s | 113.7s ±6% | 549 MB |
| migrate | perf-stack | 13.8s ±19% | 15.3s | 16.6s ±16% | 556 MB |
| lossless-cut | base | 110.2s ±5% | 115.7s | 124.5s ±3% | 627 MB |
| lossless-cut | perf-stack | 14.7s ±8% | 20.2s | 32.3s ±6% | 634 MB |
| django-modern-rest | base | 167.0s ±13% | 173.8s | 289.4s ±8% | 1,206 MB |
| django-modern-rest | perf-stack | 18.2s ±15% | 23.7s | 53.9s ±11% | 1,309 MB |
| cypress | base | 50.3s ±12% | 85.8s | 171.9s ±3% | 1,226 MB |
| cypress | perf-stack | 12.6s ±52% | 48.7s | 135.2s ±6% | 1,222 MB |
| typora_plugin | base | 29.1s ±11% | 33.0s | 77.9s ±5% | 936 MB |
| typora_plugin | perf-stack | 6.9s ±16% | 10.8s | 29.8s ±7% | 936 MB |
| hyperframes | base | 396.9s ±3% | 481.0s | 1,451s ±5% | 7,350 MB |
| hyperframes | perf-stack | 118.3s ±9% | 203.0s | 622.2s ±8% | 7,345 MB |

All six runs of each repo (3 rounds × 2 engines) give the same output. Entry points found: cypress 82 in 9 files, hyperframes 28 in 8 files, lossless-cut 5 in 1 file, the others none.

**Interaction with perf-stack:** they stack. perf-stack makes each definition lookup cheaper, and this change makes fewer of them, so with both the step is 3 to 9 times faster than with the change alone. Peak RSS is the same with and without perf-stack. Where both finish, the memos add a little memory: hyperframes 6,970 MB before and 7,345 MB after on perf-stack (+5%); strix 192 MB before and 221 MB after on base (+15%), 213 MB and 217 MB on perf-stack; claudexor 859 MB and 860 MB.

##### perf-stack without the change (one run, 20-minute cap)

This queue ran beside the rounds above, so it shared the machine too.

| repo | 3-pre step | run wall | peak RSS | vs. with the change (median above) |
|---|---|---|---|---|
| strix | 132s | 141s | 213 MB | 2.7s |
| cypress | 429s | 466s | 1,162 MB | 12.6s |
| hyperframes | 427s | 497s | 6,970 MB | 118s |
| migrate | capped at 20 min | | | 13.8s |
| typora_plugin | capped | | | 6.9s |
| lossless-cut | capped | | | 14.7s |
| django-modern-rest | capped | | | 18.2s |

So perf-stack alone fixes hyperframes but not the four bundled-file repos; with the change all of them finish. Output with and without the change is identical on strix, cypress (82 entry points) and hyperframes (28 entry points).

#### What's left

On hyperframes, 40 copies of one 1.4 MB shader bundle take about 60s each with the change. 85% of that is definition lookups, about 29,000 per file at roughly 2 ms each. Those lookups are the callee resolutions behind `callsIn`. They're needed, because a call's callee can only be known by resolving it, so the remaining cost is how expensive one lookup is on a big file. That's engine work (the framework engine worker), not package work.

#### Considered and dropped

- **One shared pass across Express, Hono, Koa and Next.** pqc-audit already runs all four models in one visit per file. Sharing their findAll results (call, new and import searches) would need a new shared layer across separate community packages, and Hono, Next and Koa together are about 5% of the step on hyperframes after the change. Dev's rule is simpler code, so it's dropped. The coordinator agreed.
- **A package-side memo of `definitionOf`.** Left to the engine worker, which is answering repeated lookups once per file; two memos for the same thing would duplicate each other.
- **Hono's import-table cache** (`hono/4/src/bindings.ts`) is a `WeakMap` keyed by `getRoot()`, which returns a new object on every call, so it never hits. It costs under a second on these repos, so it's left alone. It's a one-line fix if wanted (key by `root.root().key()`).
- **Skipping zero-argument calls in `callsIn`:** they can never pass an app, but in the shader bundles most calls have arguments, so the saving is small. Not done.

---

## K. Python caller index (stream file PY-CALLERS.md)

Folded in as written by its stream thread (PY-CALLERS.md, 2026-12-13 08:36 UTC).

### Python caller-index and type-checker cost (pqc-audit step 3e)

Stream: Dev's item (3) of 2026-12-12 15:19Z. Base 06c07e503 (dev/2.2.2-integration). pqc-audit from codemod-models
(bench clone). Machine: 4 vCPU, 15 GiB. Rules: RULES.md in this folder.

#### Words used here

- **Step 3e**: pqc-audit's Python step. For every `.py` file it asks the engine Python questions (definitions,
  callers, callees, types, dataflow).
- **ty**: the Python type checker from the Ruff project, built into the engine (crates `ty_ide`, `ty_python_semantic`).
  The engine asks it things like "which function does `x.items()` call?". The engine pins Ruff's git tag 0.14.0.
- **salsa**: the caching library ty is built on. When two threads ask for the same thing, one waits for the other.
- **Callers table** (`CallerIndex` in `language-flow/src/query.rs`): built once per step; for each workspace function,
  the places that call it. Member calls it can't resolve (`x.save()`) are kept by name and resolved with ty later,
  only for the names a callers question asks about.
- **Digest**: hash of the pqc-audit output after stripping timestamps and ids (`bench-scripts/norm.py`). Same digest
  means byte-identical output.
- **CPU**: user + system seconds. **Wall**: elapsed seconds. **RSS**: peak memory.

#### Finding 1: free-claude-code never finishes because ty hangs

Repo: Alishahryar1/free-claude-code @ c75de5ae (1,216 files, 1,089 Python files in step 3e).

- Base: steps 1-3d take about 17 s. Step 3e then runs on one core for 20+ minutes with no progress
  (the triage run capped it at 1,183 s).
- perf (40 s): every sample on one thread, all inside ty (`try_mro`, `explicit_bases`, `ConstraintSet::union`,
  `has_relation_to`). gdb: that thread is a step 3e worker in a dataflow question, which reached ty through
  `returned_origins -> invocations(typed) -> typed_method_targets -> member_declarations -> goto_definition`.
  The callers-table builder threads were waiting on it inside salsa.
- Logging each ty question: 108 questions finished in 0.19 s in total. Then 4 to 6 never returned
  (`runtime/diagnostics.py` at `PROVIDER_CATALOG.items()`, `tests/code_sessions_support.py` at `Event()`,
  `tests/providers/test_history_transports.py` at `join(frames)`,
  `tests/core/test_recovery_reasoning_policy.py` at `parametrize`).
- Cause: a ty bug. The repo's JSON types use a generic type alias that refers to itself
  (`core/json_types.py`: `type JsonTree[E] = ... | Sequence[JsonTree[E]] | Mapping[str, JsonTree[E]]`,
  `type JsonObject = dict[str, JsonTree[None]]`), used in 411 files. Any function that assigns a dict literal to
  such a type sends ty into endless recursion. Six lines reproduce it:

  ```python
  type JsonScalar = bool | int | float | str | None
  type JsonTree[E] = JsonScalar | E | list[JsonTree[E]] | dict[str, JsonTree[E]]
  type JsonObject = dict[str, JsonTree[None]]

  def f() -> JsonObject:
      row: JsonObject = {"configured": True}
      return row
  ```

  `ty check` on it: ty 0.0.1a22 to a24 never finish; 0.0.1a25 and later finish in 0.03 s. The non-generic
  version (`type JsonValue = ... | list[JsonValue]`) is fine on all versions.
- The fix is Ruff PR #20969 "[ty] fix infinite recursion with generic type aliases", first in Ruff tag 0.14.3.

Also seen: 87% of the ty questions in step 3e name a method that no workspace function has (`Event`, `monotonic`,
`parametrize`, `join`, `popleft`, `model_validate`, ...). `typed_method_targets` keeps only workspace functions
whose name range ty points at, so those answers can never count. See "Dead ends" for why this does not avoid the hang.

#### Change 1 (separate branch, needs Dev's decision): Ruff 0.14.0 -> 0.14.3

Branch: duet/perf-ruff-0.14.3, commit 7a806c099 (from 06c07e503). Not on duet/perf-py-callers, because output changes.

- **Before:** Ruff crates at tag 0.14.0. free-claude-code's step 3e hangs.
- **Change:** the 9 Ruff crates (and `ruff_notebook`) move to tag 0.14.3. salsa moves to the commit Ruff 0.14.3 uses
  (cdd0b855). `ignore` 0.4.23 -> 0.4.24 (Ruff 0.14.3 calls `WalkBuilder::current_dir`). Two API moves:
  `all_members` is now under `types::ide_support`, and the database must provide `verbose()`.
  Engine lines (excluding Cargo files): +6, -1. Simpler: no engine logic changes; it only takes a fixed ty.
- **Numbers, free-claude-code (one run):** before, step 3e was still running at the 20-minute cap and the run never
  finished. After: whole run 160 s wall, 622 s CPU, 2.2 GB RSS; step 3e 147 s. Digest b3dd7eaf7ede4d08 (no base to
  compare against).
- **Numbers, other Python repos** (3 interleaved rounds, medians (min-max); log in py-callers/ruff-0.14.3-cmp3.log):

  | repo | wall base -> 0.14.3 | CPU base -> 0.14.3 | RSS | digest |
  |---|---|---|---|---|
  | paramiko @ e9307326 | 9.01 (8.3-12.6) -> 11.20 (10.7-11.8), +24% | 22.95 -> 29.40, +28% | 338 -> 588 MB | differs |
  | accelerate @ bcc1fe6 | 20.66 (20.6-22.5) -> 22.27 (21.6-23.0), +8% | 75.69 -> 80.06, +6% | 653 -> 675 MB | same |
  | hexstrike-ai @ d689933 | 113.52 (110.7-125.8) -> 115.47 (113.2-121.7), +2% | 128.09 -> 130.03, +2% | 352 -> 357 MB | differs |

  Load average 1-2.4 during runs (the machine had other work at the start of round 1); steal 0.
- **What differs** (REPORT.md diffs in py-callers/): the newer ty resolves calls the old one missed; the report
  gains answers and loses none.
  - paramiko: 3 findings in `paramiko/kex_ecdh_nist.py` (lines 59, 67, 113) move from "test only" to
    "called internally": the newer ty sees that `self.kex_engine.start_kex()` / `parse_next` in `transport.py`
    reach them. Summary counts 220/20 -> 217/23.
  - hexstrike-ai: 6 more calls through `requests.Session()` in `hexstrike_mcp.py` are listed as calls into a modeled
    library that no fact covers; ledger 64 -> 68 unresolved items.
  - The extra CPU and memory on paramiko come with those extra answers (ty does more work).
- `cargo test --release -p language-python`: all pass except one. `definition.rs`
  `method_calls_resolve_on_self_and_annotated_locals` asserts that 2.1 symbols mode finds no definition for
  `helper`; with the newer ty it finds one. Same kind of change as above (more answers). Left as is for Dev to decide.

#### Where the remaining 147 s of step 3e go on free-claude-code (Ruff 0.14.3)

Progress events: files 1-580 take 36 s; files 580-1,089 (mostly `tests/`) take 110 s at 4-7 files/s, all 4 workers
busy. perf (dwarf, 10 s, 4 workers) in that slow part; ty is no longer visible:

- 80% jssg `Lookup.get/edges_with` -> `SgNode.call_graph` (67%):
  - 24% engine `language_flow::query::call_graph`: `callees` 10%, `Entries::push` 11% (linear scan by path; the
    `Rev<Components>::eq_by` path compare is 9%), `module_path` 8% with `canonicalize` 10%.
  - 6% `ConfinedProvider::contains` (realpath).
  - 24% `SgNode.node_in` and 16% the `call_graph` closure: walking the tree-sitter tree to map answers back to nodes
    (`ts_tree_cursor_goto_first_child` 13%).
- 16% `Array.every` in the workflow's JS; `parse_module` re-parsing in `Modules` through `symbol_query` shows in gdb.

All of these belong to other streams: `Entries::push` is duet/perf-python 15944bb, `module_path` is duet/perf-python
a318d49, ConfinedProvider realpath is the small-wins thread, `node_in` is the Python prototype thread's lead, and the
re-parsing is the open "parse cache" question to Dev.

#### Stacked: Ruff 0.14.3 + duet/perf-python, free-claude-code

Local merge of 7a806c099 with duet/perf-python (a318d49 module lookups once per directory, 15944bb file-group scan
from the newest end); not pushed. 3 interleaved rounds (log: py-callers/stack-fcc.log), median (min-max):

| | Ruff 0.14.3 | + duet/perf-python | change |
|---|---|---|---|
| wall | 165.0 s (154.3-167.8) | 133.1 s (126.7-139.3) | -19% |
| CPU | 640.0 s (595.7-648.6) | 513.9 s (487.8-534.7) | -20% |
| step 3e | 151.0 s (141.2-154.2) | 119.0 s (113.4-125.4) | -21% |
| RSS | 2.20 GB | 2.23 GB | flat |

Digest b3dd7eaf7ede4d08 in all six runs. Noisy: load average 3.5-4 and an 8% spread within each binary; every
round still shows 17-19% less wall with duet/perf-python. Not stacked: duet/perf-split 114edd1 (node lookup by range),
which targets the `node_in` share above.

##### Plus duet/perf-stack (0a3a122: rust-view-cache, python-definition-perf 7c6b895, reverse-postings, dataflow-fileids)

Second set of 3 interleaved rounds (log: py-callers/stack2-fcc.log), median (min-max):

| | Ruff 0.14.3 + perf-python | + duet/perf-stack | change |
|---|---|---|---|
| wall | 125.9 s (121.5-130.8) | 111.5 s (111.1-117.4) | -11% |
| CPU | 487.4 s (469.8-506.0) | 428.7 s (427.1-452.0) | -12% |
| step 3e | 113.1 s (108.7-117.3) | 99.0 s (98.0-104.0) | -12% |
| RSS | 2.21 GB | 2.24 GB | flat |

Digest b3dd7eaf7ede4d08 in all six runs. The gains add up: free-claude-code goes from never finishing, to 160 s with
the Ruff update, to about 112 s with all three. Load average 3-4, so treat the second decimal as noise.

#### Other repos: saleor, netbox, diffusers (who already covers what)

The other Python thread (PYTHON.md, duet/perf-python) and the shared threads already cover nearly all the
caller-index cost the profiles found on these repos:

| cost (profile) | where it is fixed |
|---|---|
| callers answer finds a file's group by scanning paths (saleor, 40% of an ask) | duet/perf-python 15944bb |
| node lookup walks siblings (saleor 27% of an ask, diffusers up to 33%) | duet/perf-split 114edd1 |
| target check calls `realpath` per edge (saleor 7%) | duet/perf-small-wins 294eaa3 |
| module lookups in the caller index build (saleor, netbox 40-45%) | duet/perf-python a318d49 |
| class member lookup scans the whole file (netbox 12%) | duet/perf-python b5a8ff4 |
| entry points rebuilt per call (diffusers 5-22%, saleor 4%) | routed to the Python prototype thread |
| Ruff re-parses in `follow_import` (diffusers 2-10%) | Dev's 7c6b895 (in duet/perf-stack) |
| tree-sitter re-parses through the 32 MB parse cache (diffusers) | waits on Dev's answer (skip list?) |
| the same callers question asked 7,607 times (saleor, 68%) | workflow side, not engine (workflow-side/REPEATED-WORK.md #5) |
| JS objects for each edge (saleor ~10%) | "jssg binding cost", on the skip list |

One item was not taken by anyone: the answer's copy of each file's text (saleor idea 6, ~3% of an ask). That is
Change 2.

#### Change 2: hand a call-graph answer's file text on without copying it (06fa7badf, duet/perf-py-callers)

**Words.** A *call-graph answer* (`CallGraphResult`) lists the files a callers or callees question found, each with
its text, so the workflow can turn byte ranges back into nodes. `root_for` (sandbox) parses that text into a tree.

**Before.** The caller index already holds each file's text as shared, reference-counted text (`Arc<str>`). The
answer copied it into a fresh `String` per file (`Entries::finish`), and the sandbox copied it again before parsing
(`file.content.clone()`). On saleor's `get_graphql_content` that is two copies of each of 807 files' text per ask.
The dataflow answer did the same second copy.

**What changed.** The answer keeps the shared text (`CallGraphFile.content: Arc<str>`), and `root_for` parses from a
borrowed text, so both copies go. Same text, same trees, same answers.

**Numbers.** saleor's repeated callers question (py-hot, 40 asks, 3 interleaved rounds; nproc 4, load 0.2-1.4):

| build | ms per ask, median (runs) | whole run CPU, median | peak RSS |
|---|---|---|---|
| base 06c07e503 | 387 (368 / 402 / 387) | 38.4 s | 776 MB |
| + change | 391 (347 / 392 / 421) | 40.6 s | 774 MB |
| old-Ruff stack (perf-stack + perf-python + 114edd1 + small-wins path fixes) | 171.7 (169.8 / 171.7 / 174.1) | 13.17 s | 778 MB |
| + change | 163.1 (157.5 / 165.8 / 163.1) | 12.75 s | 767 MB |

On base the copy is lost in the noise behind the path compares and node walks. Once those are fixed it is -5% per
ask (every changed run below every unchanged one), -3% CPU and -10 MB. pqc-audit: paramiko and accelerate flat
(3 interleaved rounds alone, one stacked paramiko run), digests identical to base (7f8dace0aec43e6f,
852d911a14605461). A full saleor pqc-audit run (~17 min) was not repeated; the profile puts callers answers at 77%
of its step 3e. Tests: language-flow, language-python, language-core, codemod-sandbox pass.

**Engine lines:** +10 / -11. Simpler: two copy calls go and nothing is added; `root_for` takes any text instead of
an owned `String`.

#### Dead ends

- **Skip ty questions whose name no workspace function has.** Exact for `typed_method_targets` (with care for
  `import ... as` aliases) and it removes about 87% of the questions, but one of the hanging questions,
  `PROVIDER_CATALOG.items()`, names `items`, which 3 workspace classes define. So on Ruff 0.14.0 the run still hangs.
  No exact engine-side rule can tell that `PROVIDER_CATALOG` is a plain dict without asking ty.
- Item (3) of TIMEOUTS.md (19.7 min) is free-claude-code alone (its step 3e). With the hang gone there is no other
  Python caller-index cost in the triage sample to cut. On repos that finish, ty questions are small: 108 questions in
  0.19 s on free-claude-code before the hang, and under 1% of CPU on diffusers (PROFILE-py-diffusers.md). So a filter
  on ty questions would add code for no measurable gain; not built.
- **Time limit on ty questions.** Would end the hang but makes output depend on machine speed. Not tried.

#### Branch status

- duet/perf-ruff-0.14.3 7a806c099: pushed, waits on Dev (output changes, see Change 1).
- duet/perf-py-callers 06fa7badf: Change 2 (on base 06c07e503, old Ruff), output identical. Nothing for free-claude-code's
  hang on Ruff 0.14.0 both helps and keeps output identical (see Dead ends).
- The stacked merges above were local only.
