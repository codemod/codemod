# Profile: pqc-audit Python step on saleor (Django)

Measurement only. No engine code changed. Base engine 06c07e503 (release build, line-table debug info for
symbols), pqc-audit 2.0.1 from codemod-models a1f98378, target saleor/saleor 7131a97 (4,397 `.py` files,
872,296 lines).

## Words used here

- **Step 3e**: pqc-audit's Python step ("PyPI crypto facts by symbols, dataflow and callGraph"). It runs
  `scanPython` on every `.py` file through `forEachFile`, with 4 workers (QuickJS threads).
- **Worker time**: time summed across the 4 workers. Step 3e wall time is about worker time / 4.
- **Callers question**: `callGraph("python").callers.get(fn)` in the workflow. It answers with one **edge**
  per call site of `fn` in the workspace.
- **Caller index** (`CallerIndex`, language-flow `query.rs`): the workspace-wide table of calls, built once
  (`BuildOnce`) and shared by all workers. Each callers question walks it.
- **`Entries`** (`query.rs:3330`): the list that collects a callers answer, grouped by file.
- **`node_in`** (`sg_node.rs:2746`): turns a byte range from an answer back into a tree-sitter node for JS.
- **Confined provider** (`core/src/confined_semantic.rs`): the wrapper that drops answers outside the
  target folder. `contains()` calls `realpath` (`std::fs::canonicalize`) on the path every time.
- **ty / salsa database**: the Python type checker library the engine uses. Each database parses and
  indexes files and keeps them in memory.
- **RSS**: memory the process holds. Peak RSS from `/usr/bin/time -v`.

## Machine and method

4 vCPU, 15 GiB, no other work on the machine during timed runs (load average and `/proc/stat` steal are in
the run table). Timed runs: `/usr/bin/time -v codemod workflow run -w packages/pqc-audit -t saleor
--allow-dirty --no-interactive --disable-analytics`, `pqc-report/` removed first. Profiles: `perf record`
(flat, and DWARF call stacks for 20 s), folded with `perf script --no-inline` and a small collapse script.
Per-question timing: a copy of pqc-audit whose `codemod/semantic` import goes through a wrapper that times
each `Lookup.get` by question name (`py-saleor-tools/probe.ts`); the wrapper changes no answers.

## Base numbers

| run | wall | user | sys | CPU (user+sys) | peak RSS | step 3e | notes |
|---|---|---|---|---|---|---|---|
| base1 | 17:40.5 | 3,671 s | 303 s | 3,974 s | 4.42 GB | 1,027 s | perf attached for ~60 s of step 3e |
| base2 | 17:09.7 | 3,739 s | 318 s | 4,057 s | 4.40 GB | 997 s | idle machine before (load 0.05), steal 0.4% |
| median of 2 | 17:25 | 3,705 s | 311 s | 4,016 s | 4.41 GB | 1,012 s | spread 3% wall, 2% CPU |

A third run was cut off when the machine was stopped, so this is two runs, not three. Spread is under 5%.
base1 and base2 output (`findings.json`, `cbom.json`, `REPORT.md`) is byte-identical.

Step 3e is about 97% of the run; every other step is under 1 s except step 2 (30 s). Output (base1):
25 findings, all "need validation" (11 RSA, 14 unknown), 368 candidate lines.

## Where step 3e's time goes, by question

From the timing wrapper over all 4,396 files (5,169 s worker time):

| question | asks | worker time | share | avg per ask |
|---|---|---|---|---|
| `callGraph.callers` | 39,794 | 4,006 s | 77.5% | 101 ms |
| `entryPoints("python")` | 4,396 | 210 s | 4.1% | 48 ms |
| `symbols.definition` | 197,264 | 170 s | 3.3% | 0.86 ms |
| `callGraph.callees` | 269,148 | 103 s | 2.0% | 0.38 ms |
| `crawl` over `dataflow.sources` | 142,599 | 43 s | 0.8% | 0.30 ms |
| `dataflow.sources` | 156,786 | 6 s | 0.1% | 0.04 ms |
| `types.typeOf` | 23,250 | 1.5 s | <0.1% | 0.07 ms |

Everything else (the workflow's own JS) is about 12%. Per file: median 88 ms, p90 2.5 s, p99 20 s, worst
92 s (`graphql/checkout/tests/mutations/test_checkout_complete_with_payment.py`).

## Hotspot 1: one callers question, asked 7,607 times

- `callers.get(get_graphql_content)` (`saleor/graphql/tests/utils.py:10`) was asked **7,607 times**. Each
  answer has **7,354 edges** in **807 files** (every GraphQL test calls it). Each ask took ~460 ms in the
  full run: **3,508 s, 68% of step 3e worker time**, for an answer that never changes within the step.
- Why it repeats: the workflow's `forwardedReceiver` (`src/python-results.ts:316`) asks for all callers of a
  function to check whether one call site is among them, once per call site. This is
  `workflow-side/REPEATED-WORK.md` item 5; this profile puts a number on it.
- Alone, single thread (`py-hot`): the first ask takes 7.5 s (index build), then **360-368 ms per ask**.

Inside one repeated ask (perf, DWARF stacks, 6,649 samples under `Lookup.get`, index build excluded):

| part | share of an ask | where |
|---|---|---|
| `Entries::push` finding the file's group by `Path ==` | **40%** (34% in `Path` component compares) | `query.rs:3337` |
| `node_in` walking tree-sitter children from the root, per edge | **27%** | `sg_node.rs:2746` |
| confined `contains()` → `realpath` on every edge's call site | **7%** | `confined_semantic.rs:158-166` |
| re-parsing result files for nodes | 7% | `sg_node.rs` `root_for` → `parses::parse` |
| building JS objects for 7,354 edges, then freeing them | ~10% | `sg_node.rs` `call_graph` |
| copying each file's full text into the answer | ~3% (memmove + malloc) | `query.rs:3351` `finish` |

Why `Entries::push` is so slow: it finds the file's group with a linear scan of the files seen so far,
and `Path ==` parses both paths into components on every compare. 7,354 pushes against up to 807 groups is
about 3 million path compares per ask.

## Hotspot 2: `entryPoints("python")` once per file

`attachReach` (`src/python-scan.ts`) calls `entryPoints("python")` for every file. Each call lists entry
points for the whole workspace again (`list_entry_points` → `all_entry_points`, `query.rs:3473`), walks the
workspace and `realpath`s all 4,397 `.py` files (`flow_host.rs:770`), re-checks each entry's file with
`contains()`, and re-parses every file that has entries (`analysis.rs:1290-1307`). 4,396 calls × 48 ms =
**210 s worker time (4.1%)**, the same answer each time.

## Hotspot 3: memory, two type databases

Peak RSS 4.4 GB. Built up with `py-parts` (the same questions on the first 30 names per file, 4 workers):

| what is asked | peak RSS |
|---|---|
| parse only | 0.46 GB |
| + `symbols.definition` | 1.42 GB |
| `types.typeOf` only | 1.44 GB |
| `callGraph.callees` only | 1.62 GB |
| `callGraph.callers` only (n=1) | 2.18 GB |
| all of them | 3.29 GB |

Definitions and types each add about 1 GB because they use **two separate ty databases** over the same files:
`PythonSemanticDb` in `analyzer.rs` (search roots `root/` and `src/`, default Python version, no venv) and
`TySession` in `ty.rs:191` (`ProjectMetadata::discover`, which also finds `.venv`). Each parses and indexes
the files again. A Python file can be parsed four times: tree-sitter (for JS nodes), ruff (`PyFlow` flow
facts), and once in each ty database. The call graph facts and caller index add 1.2-1.7 GB more.

## Smaller costs seen

- **Caller index build**: 7.5 s single thread; in the full run the first callers ask in each worker waited
  ~10 s (one builds, three wait, `BuildOnce`). In the build, import resolution dominates: `module_path` →
  `module_file` checks `is_file` (a `statx` syscall) for each candidate path on every import of every file
  (`flow_host.rs:641-659`), plus `canonicalize`. About 19% of the build is `statx`.
- **System time**: ~300 s per run, mostly `realpath`/`readlink` from the confined provider, the workspace
  walk in `entryPoints`, `canonicalize` in `PyFlow` per query, and the `statx` calls above.
- **`symbols.definition`**: 197k asks at 0.86 ms. Each answer copies the whole target file's text
  (`analyzer.rs` `get_definition`); 55,789 asks found nothing. Not worth first attention.
- **Per-query `update()` in `PyFlow`** (`flow_host.rs:133`): canonicalizes the path and compares the whole
  file content on every question. Small per ask, but there are ~600k asks.

## Ideas, ranked (engine-internal, answers unchanged)

Estimates are shares of step 3e worker time (5,169 s), from the tables above. None are measured yet.

1. **`Entries`: find a file's group by file id, not by scanning paths** (~31%). `callers()` already has
   `file_id` for each edge (`query.rs:4167`); keep a `file_id → group` map (or a `HashMap<PathBuf, usize>`
   from paths if other producers lack ids). Replaces a linear scan; a few lines. Simpler, not more.
2. **`node_in`: let tree-sitter find the node** (~20%). `Node::descendant_for_byte_range` does the same
   smallest-containing-node descent in C without iterating every sibling at each level. Check ties (zero-width
   ranges, a parent and child with the same range) give the same node as the current `children().find`.
   Removes the hand-written loop.
3. **Confined provider: check each answer file once, not each edge** (~5%, and much of the ~300 s system
   time). In `get_call_graph`, an edge's call site is almost always in the file that groups it, which
   `files.retain` just checked; compare to that path first and only `realpath` a different one. Same for
   `list_entry_points`.
4. **`entryPoints(lang)`: one answer per step** (~4%). The list depends only on the workspace. Either the
   engine keeps the answer per provider (a cache, needs justifying under the simpler-code rule) or the
   workflow calls it once (workflow-side, no engine change). The workflow-side fix is simpler.
5. **Repeated callers asks** (up to 68%). Best fixed in the workflow (ask `callers.get(fn)` once per
   function per file and keep the set of site keys; REPEATED-WORK item 5): 7,607 asks become ~807. An engine
   memo of callers answers per step would also work but is a new cache. With ideas 1-3, each ask drops from
   ~360 ms to roughly 100 ms, so even without the workflow fix this hotspot shrinks by about 70%.
6. **Answer content by reference** (~3%). `Entries::finish` copies each file's text into a `String`;
   the index already holds `Arc<str>`. Making `CallGraphFile.content` an `Arc<str>` removes 807 file copies
   per ask. Touches the struct's users in the sandbox.
7. **One ty database for definitions and types** (~1 GB peak RSS, and one fewer parse/index of every file).
   Biggest memory win, biggest risk: the two databases are set up differently (venv discovery, `src` layout,
   Python version), so answers could change. Needs a byte compare on saleor and the Python tests first.
8. **Import resolution in the caller index build**: resolve each (directory, module path) once instead of
   per import (~19% of a one-off 7.5 s build; small in total).

Ideas 1, 2, 3 and 6 together target ~60% of step 3e worker time on this repo, and none adds a cache.

## Dead ends and notes

- Parsing is cheap here: tree-sitter parse is about 1% of step 3e CPU in the full-run profile.
- `types.typeOf` and `dataflow` questions are fast (under 0.1 ms each); not worth work on this repo.
- The four ~10 s callers asks with 1-4 edges (`prepare_test_db_connections`, `get_address_form_class`,
  `validate_possible_number`, `dangerously_get_or_create_superuser`) are the first ask in each worker waiting
  for the shared caller index build, not slow walks.
- First DWARF decode with `perf report` timed out on the 300 MB+ binary; `perf script --no-inline` plus
  `collapse.py` works.
- This covers one Django app. Dev's ask mentions an ML repo too; not done in this thread.

## Tools (in `perf-research/py-saleor-tools/`)

- `probe.ts`: drop-in for `codemod/semantic` that times each question; copy pqc-audit, point its
  `codemod/semantic` imports at it, call `flushProbe(file)` after each file; `agg.py` sums the `PROBE` lines.
  `probe1-saleor.agg` is the full table from this run.
- `py-hot/`: asks the repeated callers question N times (`--param n=60`, or `--param what=entryPoints`).
- `py-parts/`: asks one kind of question per file (`--param mode=parse|definition|types|sources|callees|callers|all --param n=30`) for memory splits.
- `collapse.py` (perf script → folded stacks), `incl.py` (inclusive % per frame), `cleanrun.sh` (timed run
  with load and `/proc/stat` before and after).
