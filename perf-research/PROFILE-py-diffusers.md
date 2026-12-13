# Python semantic cost in pqc-audit: diffusers (ML repo) and paramiko

Stream 5 of the engine performance research. Measurement only: no engine code was changed.
Base engine: codemod 06c07e503 (2.2.2 integration), release build with line tables.
Workflow: pqc-audit 2.0.1 from codemod-models (same version the benchmark thread uses).

## Words used here

- **Python step**: pqc-audit's step "3e · Python: PyPI crypto facts by symbols, dataflow and callGraph". It runs once per `.py` file (a `forEachFile` step) and calls `scanPython()` in `src/python-scan.ts`.
- **Semantic question**: one call from workflow code into the engine, such as `symbols("python").definition.get(node)`, `callGraph("python").callees.get(node)` or `dataflow("python").sources.get(node)`. In the engine every such call goes through `Lookup::get` (`codemod-sandbox/src/ast_grep/analysis.rs`).
- **Answer node**: a question's answer is a list of nodes, often in other files. To hand the workflow a node in file B, the engine needs a tree-sitter tree for B.
- **Tree-sitter parse**: building a tree-sitter syntax tree for a whole file (`ts_parser_parse`). This is the tree the workflow sees.
- **Ruff parse**: building Ruff's Python syntax tree for a whole file (`ruff_python_parser::parse_module`). The Python provider uses Ruff trees internally.
- **Parse cache**: `mod parses` in `codemod-sandbox/src/ast_grep/sg_node.rs`. A process-wide least-recently-used cache of tree-sitter trees, capped at 32 MB of source text (`BUDGET = 32 << 20`).
- **Module path lookup**: `PyFlow::module_path` in `language-python/src/flow_host.rs`. It turns an import like `from ..models import unet` into a file path by checking candidate files on disk (`is_file`, which is a `stat` system call) and then calling `canonicalize` (which does `readlink` on each path part).
- **Entry points**: `entryPoints("python")`, the engine's list of functions reachable from outside (CLI mains, framework handlers, tests). The workflow uses it to say whether a crypto use is reachable.
- **ty / salsa**: Ruff's type checker (ty) and its incremental database (salsa). The provider keeps two salsa databases per step: one for go-to-definition (`PythonSemanticDb`) and one for types (`TySession`).
- **Inclusive %**: share of CPU samples where the function is anywhere on the stack (itself or something it called).
- **Uprobe**: a kernel counter attached to a function's address. I used them to count exact calls.

## Setup

- Machine: 4 vCPU, 15 GiB RAM, steal under 1% during the runs (from `/proc/stat`).
- diffusers @ c092882: 2,299 `.py` files, 1,105,919 lines, 48.6 MB of Python. Largest file `src/diffusers/loaders/lora_pipeline.py` (300 KB). Chosen over lightning because it is the largest of the suggested ML repos that still fits in 15 GiB, it has many very large files, and it imports heavily across packages, which is where the Python provider's per-query work shows up.
- paramiko @ e930732: 70 files, 27,641 lines, 1.0 MB. A small crypto-heavy library, as a contrast.
- Command: `codemod workflow run -w workflow.ts -t <repo> --no-interactive --allow-dirty --disable-analytics --format jsonl`.
- Tools: `perf record` with DWARF stacks (30 s windows in the middle of the Python step), uprobes for exact call counts, `/usr/bin/time -v` for CPU and peak memory, VmRSS sampled every 2 s.

## Headline numbers (base)

| | paramiko | diffusers |
|---|---|---|
| Wall time | 10.54 s (3 runs: 10.36 / 10.54 / 10.58, spread 2%) | 28:58 (1 clean run, see below) |
| CPU (user + sys) | 28.5 s | 6,025 s (5,750 user + 274 sys) |
| Peak memory | 350 MB | 7.83 GB |
| Python step | 5.85 s (5.83 / 5.85 / 6.03) | 1,671 s |
| Python findings | 240 | **0** (the 3 findings are in YAML files) |

Only one clean diffusers run, so no spread. Two other runs of the same base: 35:07 (a `perf report` was running on the same machine, so not usable) and 30:50 (with call-counting probes attached). A clean run takes about 30 minutes, so three interleaved runs per change are expensive; the paramiko run is the quick check.

On diffusers the Python step is about 96% of the run and finds nothing. Every question below was asked about files that hold no crypto at all.

## Repeated work, exact counts

Counted with uprobes on one run of each repo. "Per file" divides by the number of `.py` files.

| What | diffusers | per file | paramiko | per file |
|---|---:|---:|---:|---:|
| Semantic questions (`Lookup::get`) | 700,662 | 305 | 22,301 | 319 |
| Call-graph questions (`SgNodeRjs::call_graph`) | 329,736 | 143 | 11,261 | 161 |
| Go-to-definition (`get_definition_with_content`) | 250,833 | 109 | 5,313 | 76 |
| **Tree-sitter parses** (`ts_parser_parse`) | **553,093** | **241** | 134 | 1.9 |
| Parse cache lookups (`parses::parse`) | 2,687,146 | 1,169 | 6,253 | 89 |
| Entry-point roots built (`root_for_text`) | 574,750 | 250 | 0 | 0 |
| **Ruff parses** (`parse_module`) | **185,137** | **81** | 3,963 | 57 |
| `follow_import` calls | 193,550 | 84 | 4,208 | 60 |
| **Module path lookups** (`module_path`) | **21,990,151** | **9,565** | 279,757 | 3,997 |
| `canonicalize` calls | ~36 million (estimated) | | 459,294 | 6,561 |
| `stat` calls (`fs::metadata`) | ~149 million (estimated) | | 1,899,008 | 27,129 |
| Flow builds (`build_file_flow_with_resolution`) | 2,299 | 1.0 | 70 | 1.0 |
| Salsa databases built (`PythonSemanticDb::over`, `TySession::build`) | 1 + 1 | | 1 + 1 | |
| Ruff parses inside salsa (`parse_unchecked`) | 4,538 | 2.0 | 277 | 4.0 |

The diffusers `canonicalize` and `stat` numbers are estimated from paramiko's ratios (1.64 canonicalize and 6.79 stats per module path lookup), because counting them on diffusers slowed the run too much.

What is already fine: each file's flow is built once, ty and the definition database are each built once per step, and salsa parses each file about twice (once per database). ty's own work (inference, goto) is under 1% of samples. **The cost is not in ty or salsa.** It is in the glue around them.

## Where the Python step's time goes (diffusers)

DWARF CPU samples, 30 s each, inclusive %. The mix changes as the step moves through the repo, so there are three windows: one from an earlier run and two from the clean run (at 902 and 1,716 of 2,299 files; together they added about one minute of profiling to that run).

| Function | earlier run | at 902 files | at 1,716 files |
|---|---:|---:|---:|
| `Lookup::get` (all semantic questions) | 63% | 57% | 80% |
| `SgNodeRjs::call_graph` | 51% | 53% | 72% |
| **`parses::parse`** (tree-sitter trees for answer nodes) | **52%** | **68%** | 15% |
| of which `ts_parser_parse` | 48% | 61% | 12% |
| **`entry_points_rjs`** | 11% | **22%** | 5% |
| of which `root_for_text` | 9% | 20% | 2% |
| **`SgNodeRjs::node_in`** (find the node at a range in a tree) | under 1% | under 1% | **33%** |
| `get_definition_with_content` | 12% | 3.5% | 2.6% |
| **`Modules::follow_import`** | **10.5%** | 3.0% | 2.4% |
| of which Ruff `parse_module` | 8.3% | 2.6% | 1.9% |
| `canonicalize` | 2.9% | 1.9% | 5.2% |
| `ConfinedProvider::contains` (is this answer inside the target?) | | | 3.9% |
| dropping trees (`ts_tree_delete`, `SgRootInner` drop) | 6.5% | 9.4% | 3.6% |
| `malloc` / `free` (spread over the rest) | 13% | 15% | 12 to 15% |
| ty `goto_definition` + inference | under 1% | 0.3% | 0.4% |

Read across: tree-sitter work (parsing, walking and freeing trees for answer nodes) is the largest cost in every window. Which part of it dominates depends on which files are being scanned.

## Hotspots and ideas, biggest first

### 1. Tree-sitter re-parses of other files for answer nodes (15 to 68% of the Python step depending on the window, and most new memory)

**Before.** When a question's answer is a node in another file, `root_for()` (`sg_node.rs` ~l.2675) asks the parse cache for that file's tree. The cache holds 32 MB of source. diffusers has 48.6 MB of Python, and the files that answers point into (model and pipeline modules, 50 to 300 KB each) are exactly the big ones, so the cache keeps evicting them and parsing them again. On diffusers that is 553,093 tree-sitter parses for 2,299 files (241 per file); the cache's hit rate is 79%, and every miss is a whole-file parse. paramiko fits in the cache and needs 134 parses in total.

Two smaller costs in the same code: a hit compares the whole file text (`grep.get_text() == content`), and eviction scans every entry (`min_by_key`) under the global mutex.

It is also the main memory cost. A 90 s sample of page faults (first touch of new memory) in the middle of the step put 66% of them under `ts_parser_parse`. Peak memory rises from about 3 GB at the start of the step to 7.9 GB at the end, without levelling off. My reading, not proven: trees are created and dropped at a high rate across 4 threads, which fragments the allocator, so freed tree memory is not handed back.

**How to cut it (simplest first).**
- The step already parses every file once (`parse(file)` in the workflow, through the same cache). Answers point at files the step has parsed or will parse. Keeping one tree per file for the whole step, keyed by a file id, would remove the budget, the LRU clock, the eviction scan and the text compare. My rough estimate, not measured: tree-sitter trees take about 10 to 20 times their source size, so trees for all of diffusers would be about 0.5 to 1 GB. That is less than the 4 to 5 GB the step grows by now, but it must be checked.
- If a bound is still wanted, size it from the workspace's source bytes rather than a fixed 32 MB, and keep the eviction but drop the text compare (the provider's snapshot already knows whether a file changed).
- Overlap with the skip list: this sits next to "jssg binding cost" (turning engine answers into JS nodes). Please check with Dev whether the parse cache is part of that item before a prototype starts.

**Numbers to expect.** If every answer node used an already-built tree, the step would lose about 550,000 whole-file parses. In the samples, that is between 15% and 68% of the Python step's CPU.

### 1b. Finding the answer node in its tree walks siblings one by one (up to a third of the step late in the run)

**Before.** After the engine has a tree for the answer's file, `SgNodeRjs::node_in` (`sg_node.rs` l.2746) finds the node at the answer's byte range by starting at the root and, at each level, scanning the children in order until one contains the range (`current.children().find(...)`). In a large module the top level has thousands of statements, and a class body can have hundreds of methods, so each answer walks a long list of siblings. In the window at 1,716 files this was 33% of the Python step's CPU (`ts_tree_cursor_goto_next_sibling` alone 24%).

Also seen on saleor (`PROFILE-py-saleor.md`, 27% of one repeated callers question).

**How to cut it.** Tree-sitter can jump to the node for a byte range directly (`Node::descendant_for_byte_range`, or `first_child_for_byte` at each level), which skips the sibling scan. That replaces the loop with one call, so the code gets shorter. The two may pick a different node when an anonymous node and a named node have the same range, so byte-identical output must be checked; keeping "named node" filtering if needed is a one-line follow-up.

**Numbers to expect.** Most of that 33% in the late window; little in the earlier windows.

### 2. Entry points rebuilt on every call (5 to 22%)

**Before.** `entryPoints("python")` is called once per file by the workflow (`attachReach` in `python-scan.ts` calls it before checking whether there is anything to reach). Each call runs `entry_points_rjs` (`analysis.rs` ~l.1264), which lists all of the workspace's entry points again and builds a root for every file that has one (`root_for_text`, which goes through the parse cache, so it also feeds hotspot 1). On diffusers each call builds 250 roots: 574,750 in total for the same unchanged answer. It also finds each root with a linear `roots.iter().find`.

Also seen on saleor (`PROFILE-py-saleor.md` hotspot 2, 4%). On diffusers it is bigger because 250 files hold entry points and each call re-parses them through the parse cache.

**How to cut it.** The answer does not change within a step. Build the entry-point lookup once per step, the first time it is asked for, and give every later call the same one. No new cache layer is needed: the step provider already owns the entry-point rules (`set_entry_point_rules`), and the list can live next to them. The per-call loop then disappears.

**Numbers to expect.** 2,298 of 2,299 builds removed, which is 5 to 22% of the step's CPU on diffusers depending on the window (the 574,750 roots it builds also go through the parse cache and push other trees out). paramiko has no Python entry points, so no change there.

### 3. Ruff re-parses in `follow_import` (2 to 10%): already fixed on Dev's branch

**Status.** Dev's `dev/2.2.2-python-definition-perf` (7c6b895, "parse each file once per text when following definitions past imports") already removes this. The diffusers numbers below show how much it matters on a large repo; the remaining step is to measure 7c6b895 on diffusers, not to redo it.


**Before.** Each go-to-definition that lands on an import calls `Modules::follow_import` (`language-python/src/modules.rs` l.240). It reads the file and parses it with Ruff again (`parse_module`), only to find the import statement at one byte range. `export_in` (l.144) does the same. The Python flow (`PyFlow`) already parsed every file once and keeps its imports and module bindings. On diffusers: 193,550 `follow_import` calls and 185,137 Ruff parses, which is 81 parses per file. On paramiko, 57 per file. On paramiko, 96.5% of the Ruff parses outside salsa come from `follow_import` (from call stacks).

**How to cut it.** Find the import at that range in the file's existing flow (`FileFlow.imports`), which is built once per file, and delete the Ruff parse and the `ImportAt` visitor. If the flow lacks something `follow_import` needs, the second-best fix is to keep one Ruff tree per file in `Modules`, but using the flow means less code.

**Numbers to expect.** About 185,000 Ruff parses removed on diffusers (down to about 1 per file), 2 to 10% of the step's CPU depending on the window.

### 4. Module path lookups: 22 million, with about 150 million `stat` calls (2 to 5%, plus system time): partly done on duet/perf-python

**Status.** The Python prototype thread's change 1 (a318d49 on `duet/perf-python`, see PYTHON.md) keeps one table per step from directory and module name to file, which removes most of the repeated disk checks. What it leaves: the call-graph walk still asks `import_parse_error` for every import of every file it passes, per question; `canonical()` and `ConfinedProvider::contains` still canonicalize per call. The counts below are the size of the problem on base.


**Before.** `PyFlow::module_path` (`flow_host.rs` l.738) resolves an import to a file on every call. Each call rebuilds the search roots (`search_roots`, l.565), which walks up the directory tree checking for `__init__.py` and `conftest.py` with `is_file`. It then tries up to three candidate files per root (`module_file`, l.641) and finally calls `canonicalize`. Nothing is remembered. diffusers makes 21,990,151 lookups, which is 9,565 per file. That is about 36 million `canonicalize` calls and 149 million `stat` calls, which show up as system time (274 s of CPU in the clean run).

Who asks (paramiko, from call stacks): `resolve_import` 47%, `import_parse_error` 38%, `submodule` 8%, CommonJS-style export lookups 7%. The `import_parse_error` share comes from the call-graph walk in `language-flow/src/query.rs` (~l.3570): for every file it walks through, for every question, it checks every module that file imports. The same file's imports are resolved again on every call-graph question.

**How to cut it.**
- Resolve each file's imports once, when its flow is built, and store the target path next to each import in `FileFlow`. `resolve_import`, `submodule` and `import_parse_error` then read the stored path instead of searching. This removes the repeated walk rather than adding a cache.
- Compute the search roots once per directory, not per call. Most of them depend only on the workspace root and pyproject.
- `canonical()` (l.706) calls `canonicalize` every time, and `ConfinedProvider::contains` (`core/src/confined_semantic.rs` l.39) canonicalizes every answer's path again to check it is inside the target. Both could be done once per file (for example when the file's flow is built, and once per answer file), not once per call.

**Numbers to expect.** From 9,565 lookups per file down to about the number of imports per file (tens). System time should fall a lot. In the samples, `canonicalize` alone is 2 to 5% of the step on diffusers. On paramiko, `module_path` is 4.6% of all CPU in the whole run, the largest engine item there after the workflow's own regex scan.

### 5. Two salsa databases over the same files (small CPU, memory not attributed)

**Before.** The definition analyzer (`PythonSemanticDb`, `analyzer.rs`) and the type session (`TySession`, `ty.rs`) each hold their own salsa database over the same files, and each parses them (4,538 Ruff parses inside salsa for 2,299 files). CPU cost is small (under 2%). I did not attribute their memory on diffusers; the saleor profile (`PROFILE-py-saleor.md` hotspot 3) measured about 1 GB each there.

**Idea.** One `ProjectDatabase` for both would halve those parses and the salsa memory, and delete one of the two set-up paths. Worth trying only after 1 to 4, and only with a heap profile.

### 6. Smaller items

- `PyFlow::read` (`flow_host.rs` l.488) checks the cache and then builds outside the lock, so two threads can parse the same file twice. The counts show 1.0 flow builds per file, so this is rare in practice.
- `language_flow::query::origins` hashes a full path per visited node (`HashSet<(PathBuf, u32)>`). This was 11% in an earlier sample. It is the "dataflow file ids" item on the skip list, so I did not dig further.

## Outside the engine (for Dev, not for the prototype thread)

- The Python step asks semantic questions about every call in every file, even in files that import no modeled crypto library. On diffusers all 28 minutes of the Python step go to files with zero Python findings. In `scanPython`, returning early when the file imports nothing from `pyModels` (before `enrich`, `applyPythonResults` and `attachReach`) would probably remove most of the step. `attachReach` also calls `entryPoints("python")` before it knows whether there are any uses.
- Step 2 (candidate scan) takes 64 s on diffusers and grows memory to about 3 GB. It is QuickJS's regex engine (`lre_exec`) running the workflow's `matchAll` patterns. On paramiko it is 25% of all CPU.

## Memory over time (diffusers)

From the counting run (the clean run's peak was within 1% of it):

| Time into run | Phase | RSS |
|---|---|---:|
| 0 to 70 s | Step 2, regex scan | up to 3.0 GB |
| +5.5 min | Python step, first 44 files (the first questions build workspace indexes) | 4.9 GB |
| +15.5 min | Python step, 814 files | 6.9 GB |
| +25 min | Python step, 1,430 files | 7.2 GB |
| +30.5 min | Python step done | 7.9 GB peak |

## Suggested order for the prototype thread

What is new from diffusers (not in the saleor or paramiko findings): hotspot 1, the parse cache thrashing once a repo's Python is bigger than 32 MB, and the memory growth that goes with it. The rest repeats what other streams found, with bigger numbers.

1. One tree per file for answers (hotspot 1). Biggest and newest win, and the main memory effect. Check the overlap with "jssg binding cost" with Dev first.
2. Entry points once per step (hotspot 2). Small change, removes a loop; also helps hotspot 1 because it stops 574,750 cache lookups.
3. `node_in` by byte range (hotspot 1b). One call replaces a loop.
4. Measure Dev's 7c6b895 and a318d49 on diffusers (hotspots 3 and 4), then decide whether resolving imports once per file is still worth it.

Each should keep pqc-audit output byte-identical; paramiko's 240 findings and its reach lines are the quick check, diffusers' run is the slow one.

## Raw data

In `/mnt/project-files/perf-research/py-profile/`: uprobe counts (`*.stat`), `/usr/bin/time` output (`*.time`), RSS samples (`*.rss`), step timings (`*.steps.txt`) and the text reports of the CPU and page-fault samples (`*.children.txt`, one per sampling window). The perf data files themselves are not kept (too large).
