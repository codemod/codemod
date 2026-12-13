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

Runs are in progress (rounds 2 to 4 of 11 binaries on 8 repos). This section will be replaced with the tables when they finish.

### How I measured

- **Machine:** one cloud VM, 4 vCPU (KVM, Intel Xeon @ 2.10 GHz, 1 thread per core), 15 GiB, nothing else running. Load average about 1.0 during runs (the run itself). Steal was 0.1 to 0.3% of CPU per run, recorded per run in `job-a/results.csv`. The VM restarted once (a 14-hour pause for the weekly usage limit); all files and binaries were kept and runs resumed.
- **Binaries:** `cargo build --release --locked -p codemod` (the same command as the release workflow), Rust 1.97.1, one binary per branch.
- **Equal footing:** the first five branches (python-definition-perf, reverse-postings, memory-admission, py-self-attr-def, bundle-perf) and rust-view-cache start at `2ef30c375`, 5 commits before 06c07e503. Those 5 commits include the one-hop dataflow fix `4a881c556`, which alone takes zod from about 550 s to 150 s of CPU. So I merged each of these branches onto 06c07e503 locally (clean merges; memory-admission needed its CHANGELOG.md conflict resolved) and benchmarked the merge, so each table shows only the branch's own change. dataflow-fileids, callers-index, jssg-exec-perf and perf-simplify already contain 06c07e503 and were built at their tips. The merges were not pushed.
- **Command:** `codemod workflow run -w packages/pqc-audit/workflow.ts -t <repo> --allow-dirty`, a real run (not `--dry-run`) that writes `pqc-report/`. Before each run the target is reset with `git checkout -- . && git clean -fdx`. The engine's default compatibility mode applies (pqc-audit 2.0.1 declares no engine, so 2.1 mode).
- **Repos** (shallow clones, Dec 12): action-tmate 7a47031e0b, hexstrike-ai d689933ff5, paramiko e93073265b, memchr 9a179612d1, zod 9758cb66f4, trpc a226cdbe8c, excalidraw 0d9da45cd4, regex fde4946d4a. I used action-tmate rather than ebooks: it is the bundled-JS case (one large `lib/index.js`).
- **Order:** every round runs every binary on one repo before moving to the next repo, and the order of binaries rotates by repo and by round, so no binary always goes first or last.
- **Runs:** 3 rounds per binary (base has 4). Cells whose range is over 5% are marked ⚠ and were rerun where noted.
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

In progress.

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

## C. One large file across workers: notes (split-notes.md)

Folded in as written by its stream thread (split-notes.md, 2026-12-12 14:09 UTC).

### Notes for the "split one huge file across workers" stream

Written by the warm-run thread on 2026-12-12 at about 14:15Z, handing this idea over. No split code was written yet; these are measurements and pointers only.

#### Words used here

- **forEachFile step**: a workflow step that runs a callback once per file. The engine runs the callbacks on several workers (one QuickJS isolate each); workers take the next file from a shared counter, in path order.
- **Tail**: the time at the end of a step when only one worker is still busy, because it got the last big file. On a 4-core machine, a step whose tail is long runs at 1 core.
- **Dominating file**: one file whose callback takes most of the step's time.
- **wall / user / sys**: elapsed time, and CPU seconds summed over all threads. user close to wall means the run used about one core.

#### Setup (single runs, base build 06c07e503, 4 vCPU / 15 GiB, exploratory: other work was running, load average 1 to 5)

pqc-audit 2.0.1 from github.com/devagrawal09/codemod-models (packages/pqc-audit), run as
`codemod workflow run -w <pqc-audit>/workflow.ts -t <repo> --dry-run --no-interactive --format jsonl --param output=full`.
Scripts are in `bench-scripts/` next to this file (run.sh times one run; tail.py prints, per forEachFile step, when 50/90/99% of files were done and the last gap; norm.py makes a digest of the output with timestamps, ids and progress events removed, for the byte-identical check).

| Repo (commit) | wall s | user s | peak RSS | Dominating step and file |
|---|---|---|---|---|
| hexstrike-ai (d689933) | 127.5 | 141.5 | 345 MB | step "3e · Python: PyPI crypto facts..." 122.7s; 1 of 2 files done at 15.4s, last file took 107s alone: `hexstrike_server.py` (17,289 lines; other big file `hexstrike_mcp.py` 5,470) |
| memchr (9a17961) | 365.1 | 383.6 | 4.7 GB | step "3d · Rust: modeled crate uses..." 354.7s; 63 of 64 files done by 25.4s, last file alone 329s: `benchmarks/haystacks/code/rust-library.rs` (52,095 lines, a test haystack, not real crate code) |
| action-tmate (7a47031) | 93.3 | 92.7 | 161 MB | step "3-pre · Framework entry points and Koa middleware..." 72.3s, last gap 72.2s after 6 of 7 files; then step "3 · TypeScript..." 15.5s, last gap 14.7s: `lib/index.js` (41,393-line bundle) |
| zod (9758cb6) | 56 to 60 | 134 to 141 | 340 MB | step "3 · TypeScript..." 49 to 52s; 99% of files at ~41s, last gap ~9s (mild tail) |
| excalidraw (0d9da45) | 67.7 | 216.8 | 564 MB | no single dominating file (last gap 2.5s) |
| trpc, paramiko, regex | 18 / 14 / 49 | | regex 1.7 GB | no dominating file seen |

So three of nine repos spend most of their wall time on one core, inside one file's callback. In each case the file is one the audit arguably needn't analyze deeply (a bundle, a test haystack, a giant server script).

#### Where the time goes inside a file (zod profile, perf record, base build)

About 54% under dataflow answers (language_flow summary::one_hop / member_origins / callee_origins via sandbox Lookup::edges_with), ~13% building the callers table (CallerIndex::build, already parallel with rayon over files, so one huge file is one rayon task), ~9% IncomingIndex build, ~11% QuickJS regex (lre_exec_backtrack), parsing ~1%. I did not profile the huge-file cases; that is the next thing to do (hexstrike-ai is the cheapest to repeat, about 2 minutes).

#### Ideas I had not tried

1. Inside one file: the callback asks many independent semantic questions in sequence (one per candidate location). If the callback's per-location work could be spread, or the provider's per-file preparation (callers-table part for that file, summaries) parallelized with rayon, the single file would use more cores. Check first whether the time is in preparation (once per file) or in answers (per location).
2. Ordering: workers take files in path order. Starting the biggest files first does not help when one file is most of the step (memchr, hexstrike), but would trim mild tails like zod's 9s. Output is indexed by file, so order should not change output; check the in-order reducer window.

#### Code

`bench-scripts/file-time-log.diff` is an uncommitted diagnostic for crates/workflow/src/tasks/for_each_file.rs: with `CODEMOD_PERF_FILE_LOG=<path>` it appends "ms<TAB>paths" for every callback batch, so you can see per-file callback time directly. It was never built or run; treat it as a starting point.

Build note: `cargo build --release -p codemod --bin codemod` needs `crates/cli/report-ui/dist/index.html` first (`cd crates/cli/report-ui && pnpm install --ignore-scripts && pnpm run build`). Registry hosts are refused from these machines, so pqc-audit comes from GitHub; run `npm install --ignore-scripts` in codemod-models and point its `node_modules/codemod` at the checkout's `crates/cli/npm`. For regex and memchr run `cargo fetch` in the repo first.

---

## D. TypeScript type-info cost (stream file TS-TYPES.md)

Folded in as written by its stream thread (TS-TYPES.md, 2026-12-13 06:47 UTC).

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

The machine was noisy (load 2 to 4, one slow first round on cal.com). Output identical on all runs. n8n: see below.

**Lines.** Engine +80/-10, about 25 of the added lines are comments. Simpler? No: it is a new table. The justification is n8n, where the scan it replaces never finishes. It deletes the per-question scan over every file and reuses the field index's shape and slot type rather than inventing a new one.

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

#### Dead ends

- Checker work (fewer projects, shared programs): not reached by pqc-audit. Skipped on Dev's word.

---

## E. Python semantic cost (stream file PYTHON.md)

Folded in as written by its stream thread (PYTHON.md, 2026-12-13 06:18 UTC).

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

---

## F. Small wins (stream file SMALL-WINS.md)

Folded in as written by its stream thread (SMALL-WINS.md, 2026-12-13 06:47 UTC).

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
- duet/perf-ts-types b177d25: property-flow questions look only in files that mention the property name (one name -> files table per analyzer, dropped on new content). On top of 6f65c10+242ed07, 3 interleaved runs, median CPU: cal.com -4% (300.6 -> 287.4 s, wall 87.4 -> 80.7 s), zod/trpc/excalidraw flat; RSS +10 MB. Aimed at n8n (see TS-TYPES.md). Output identical. Engine +80/-10 (about 25 comment/doc lines).
- duet/perf-ts-types b5a4ceb: entryPoints() list built once per analyzer, dropped on new content or new rules. On top of b177d25: excalidraw (no node_modules) CPU -9% (228.5 -> 207.7 s), wall -12% (63.6 -> 55.9 s); cal.com, zod, trpc flat. Output identical. Engine +20/-10 (10 of each is the same code re-indented inside the build closure).

---

## G. Small wins, shared list (SMALL-WINS-shared.md)

Folded in as written by its stream thread (SMALL-WINS-shared.md, 2026-12-13 06:12 UTC).

### Small wins in shared engine code (duet/perf-small-wins)

Branch: duet/perf-small-wins on codemod/codemod, from 06c07e503. Three commits so far, each its own fix.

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

#### What it adds up to

Path resolving is close to gone (80 to 96% fewer readlinks), but on these five repos pqc-audit spends most of its time in the codemod's own regexes in QuickJS, so the CPU gain is a few percent at most and only clearly above noise on vite. Repos where the cal.com and n8n profiles found millions of resolutions should gain more; not measured here yet.

#### Dead ends and notes

- Hardware counters (instructions, cycles) are not available on these machines, so there is no noise-free timing measure.
- The definition parser cache in `sg_node.rs` (`parses`) compares the whole file text on every hit; small (under 1% on excalidraw), left alone.

#### Finding: pqc-audit output on paramiko is not deterministic at base

Six base runs (06c07e503, github pqc-audit) on paramiko e930732 gave six different normalized digests. The only lines that change are the Python definition tallies for "python callee root" (local / external / none), in REPORT.md, the coverage ledger and the run's final output, for example 310 / 826 / 823 one run and 309 / 825 / 825 the next: about 20 of roughly 1,650 lookups land in a different bucket. Everything else is identical. The likely cause is a Python definition lookup whose answer depends on thread timing or on what another worker has already indexed; I have not traced it (Python provider internals belong to the Python thread). Until it's fixed, "output identical" on paramiko can only be checked without those lines.

---

## H. Python caller index (stream file PY-CALLERS.md)

Folded in as written by its stream thread (PY-CALLERS.md, 2026-12-13 07:12 UTC).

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
re-parsing is the open "parse cache" question to Dev. Measuring the Ruff change stacked with duet/perf-python is next.

#### Dead ends

- **Skip ty questions whose name no workspace function has.** Exact for `typed_method_targets` (with care for
  `import ... as` aliases) and it removes about 87% of the questions, but one of the hanging questions,
  `PROVIDER_CATALOG.items()`, names `items`, which 3 workspace classes define. So on Ruff 0.14.0 the run still hangs.
  No exact engine-side rule can tell that `PROVIDER_CATALOG` is a plain dict without asking ty.
- **Time limit on ty questions.** Would end the hang but makes output depend on machine speed. Not tried.
