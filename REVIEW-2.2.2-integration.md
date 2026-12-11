# Review of dev/2.2.2-integration

Reviewed on 2026-12-11, at `origin/dev/2.2.2-integration` 398f357, against `origin/main`
73f11af (codemod 2.2.0). That is 74 commits and 178 files: everything in 2.2.1 plus the
2.2.2 branches (ai-first-run, default-scope, tear2-retry, semantic-fixes, compat-statsig).

The three 2.2.2 branches reviewed earlier are in `REVIEW-2.2.2.md` on `duet/review-2.2.2`.
This review covers the rest, checks whether those findings were fixed, and looks at the
branch as a whole.

**Verdict:** not ready to release as 2.2.2. Two problems would reach users without them
noticing:

1. A bare name now runs `@codemod/<name>` even when the user meant their own unscoped
   package, and nothing in the output says so.
2. Telemetry sends the name of a local package. The docs promise it doesn't. This one is
   already in 2.2.1.

The three high findings from the ai-first-run review are also still here.

Severity: **High** means wrong package run, lost work, or private data leaving the machine,
without the user noticing. **Medium** means wrong output in a realistic case. **Low** means
a rough edge or misleading text.

## How to run the review tests

`review-2.2.2-integration/review-tests.patch` adds every review test, from this review and
the earlier one, to the integration branch. Every test is named `review_...`:

```bash
git fetch origin duet/review-2.2.2-integration dev/2.2.2-integration
git show origin/duet/review-2.2.2-integration:review-2.2.2-integration/review-tests.patch > /tmp/review-tests.patch
git checkout --detach origin/dev/2.2.2-integration
git apply /tmp/review-tests.patch
cargo test -p codemod --bin codemod review_
cargo test -p butterflow-core --lib review_
cargo test -p codemod-workflow --lib review_
cargo test -p codemod-workflow --test commit_order review_
cargo test -p codemod-workflow --test outcome review_
cargo test -p codemod --test workflow_e2e review_
cargo test -p language-javascript --lib review_
cargo test -p language-python --lib review_
cargo test -p language-rust --test dataflow review_

# the JS test needs the CLI and the Node addon built from the same commit
cargo build -p codemod -p codemod-node
cp target/debug/libcodemod_node.so /tmp/codemod.node
CODEMOD_BINARY=$PWD/target/debug/codemod CODEMOD_NODE_ADDON=/tmp/codemod.node \
  pnpm --filter codemod test
```

The patch passes `cargo fmt --check`. A test that fails shows the bug; when the bug is
fixed, the test passes and can stay as a regression test.

Results on this branch, run on 2026-12-11:

| Where | Failing review tests | What they cover |
| --- | --- | --- |
| `codemod` CLI (`--bin codemod`) | 10 of 10 | H1, H2, the earlier ai findings (5 tests), scope length (Low) |
| `butterflow-core` registry | 3 of 3 | H1, M9, the HEAD size (earlier Low) |
| `codemod-workflow` lib | 3 of 4 | M8, the two earlier `merge.rs` bugs |
| `codemod-workflow` `commit_order`, `outcome` | 2 of 2 | M5, M4 |
| `codemod` `workflow_e2e` | 3 of 3 | M6, M7, M10 |
| `language-javascript` | 5 of 5 | M1, M2, M3, two Lows |
| `language-python` | 1 of 1 | M1 (Python `self`) |
| `language-rust` `dataflow` | 2 of 2 | the earlier macro dataflow gap |
| JS (`testing.test.mjs`) | 1 of 2 (fails on node, passes on quickjs) | the Node.js `edited()` Low |

That is 29 failing Rust tests and 1 failing JS test. Seven more review tests pass on purpose: they guard behavior
that is right today (Rust re-exports, a Python attribute case, the stronger `js_dataflow.js`
spec test) or time something that could get slow (`review_timing_*`).

## Checks run on the branch

Linux, Rust 1.97.1, Node 24, everything installed from lockfiles. Debug info was off to save
disk, which doesn't change results. These are the checks CI runs:

| Check | Result |
| --- | --- |
| `cargo fmt --check` | pass |
| `cargo clippy --tests --no-deps -- -D warnings` | pass |
| `cargo test` (whole workspace) | 2,771 pass, 2 fail, 12 ignored (see below) |
| `cargo xtask schema` and `cargo xtask grammars` | pass, no files changed |
| `pnpm lint` (oxlint) | pass (21 warnings, 0 errors) |
| `pnpm format` (oxfmt) | pass |
| `pnpm --filter codemod typecheck` | pass |
| `pnpm --filter codemod snapshot:stable-api` | pass, snapshot unchanged |
| `pnpm --filter codemod test` | 145 of 145 pass, with the CLI and Node addon built from this branch (without them, 121 skip) |

The two `cargo test` failures:
`codemod-agents` `an_agent_that_exits_ends_the_run_though_something_holds_its_output` and
`codemod-mcp` `timed_out_package_script_kills_descendant_processes`. Both check that child
processes are killed, and neither crate is changed by this branch. Run alone, the agents test passes,
so it was load from the parallel run. The MCP test fails alone too. It checks with
`kill(pid, 0)` 100 ms after the timeout, which is also true for a killed process that
hasn't been reaped yet; this sandbox's PID 1 is not a normal init, so that's the likely
cause. I didn't confirm it on `main`. Worth a look on CI, but it isn't caused by this branch.

---

## Earlier findings: are they fixed?

None are fixed yet. The code is identical: `harness_adapter.rs`, `ai/`, `merge.rs` and the
Rust semantic code are byte for byte what was reviewed. `registry.rs` changed only for the
bare-name lookup. All the earlier review tests apply to this branch and still fail; they are
in the patch above.

| Earlier finding | Status on integration |
| --- | --- |
| High: `codemod ai` replaces a local `npx codemod mcp` entry the docs say it leaves alone (`harness_adapter.rs:3255`, `model-context-protocol.mdx:53`) | Not fixed |
| High: a hand edit becomes "ours" after `codemod ai update`, and the next update overwrites it | Not fixed |
| High: the unattended update check moves local MCP entries to the hosted server | Not fixed |
| Medium: no registry request ever times out, though the docs and changelog say timeouts are retried (`registry.rs:217`) | Not fixed |
| Low: the HEAD request's size is never used (`registry.rs:867`) | Not fixed |
| Medium: the same insertion lands twice when another sorts between (`merge.rs`), old | Not fixed |
| Medium: a whole-file `write` doesn't clash with an insertion at its edge (`merge.rs`), old | Not fixed |
| Medium: Rust calls inside macros are in the call graph, but data doesn't flow through them | Not fixed |
| Changelog conflict between ai-first-run and tear2-retry | **Fixed** by 3abb0bb: one 2.2.2 block with every entry, 2.2.1 dated December 11 |

---

## High

### H1. A bare name runs `@codemod/<name>` instead of the user's own package, silently (f4da887)

- **Where:** `crates/core/src/registry.rs:533` (`lookup_package_info`), `:937`
  (`display_package_spec`), `crates/cli/src/commands/run.rs:771`,
  `crates/cli/src/commands/search.rs:175`.
- **What happens:** say Alice published her own unscoped package `foo` last year. Once anyone
  who can publish to `@codemod` publishes `@codemod/foo`, all of these run `@codemod/foo`
  instead, with no warning:

  ```bash
  codemod foo
  codemod run foo
  ```

  ```yaml
  # a step in a workflow, including inside third-party packages
  - codemod: { source: foo }
  ```

  The output can't show the difference. `Running codemod: foo` is printed for both, because
  the display strips `@codemod/`. In `codemod search`, the unscoped row is labelled `foo`,
  and copying that name runs the official one. There is also no way left to ask for the
  unscoped `foo`, while `codemod unpublish foo` still means the unscoped one. So `run` and
  `unpublish` now name different packages.
- **Why it matters:** this is a supply-chain change. Before, publishing to `@codemod` couldn't
  change what `codemod foo` ran. Now it takes over every bare-name run of every existing
  unscoped package of that name, including runs inside other people's workflows. The
  changelog presents the lookup order as protection ("so another publisher can't take an
  official package's short name") but doesn't mention this side of it.
- **Failing tests:** `review_shown_name_tells_official_and_unscoped_packages_apart`
  (`crates/core/src/registry.rs`; both show as `"example"`) and
  `review_unscoped_row_is_not_labelled_with_a_name_that_runs_the_official_package`
  (`crates/cli/src/commands/search.rs`).
- **Fix:**
  - When a bare name resolves to `@codemod` and an unscoped package of that name exists too,
    print one line naming the package that runs.
  - Show the full name in `Running codemod:` in that case.
  - Add a way to name the unscoped package, and use it in the search table.
  - Make `publish` warn when an unscoped name is shadowed.
  - Say all of this in the changelog.

  A simpler option: resolve to `@codemod` only for names that have no unscoped package.

### H2. Telemetry sends a local package's name, though the docs say it doesn't (a5d6706, already in 2.2.1)

- **Where:** `crates/cli/src/commands/run_telemetry.rs:238` sends
  `compatPackage = telemetry_package_name(package)`. `package` is the `name:` from
  codemod.yaml, and `telemetry_package_name` (`:54`) only masks strings that look like paths.
- **What happens:** with a local package

  ```yaml
  # codemod.yaml
  name: acme-internal-billing-migration
  ```

  `codemod workflow run` reports the run's package as `local package`
  (`crates/cli/src/commands/workflow/run.rs:196`, with the comment "its name may be
  private"). But in the same run, the `codemodCompatMode` event carries
  `compatPackage: "acme-internal-billing-migration"`. `codemod run ./pkg` does the same.
  `docs/community/cli/telemetry.mdx:15` says "A package run from a local path is reported as
  `local package`".
- **Failing test:** `review_local_package_name_not_sent_in_compat_event`
  (`crates/cli/src/commands/run_telemetry.rs`): `left: "acme-internal-billing-migration"`,
  `right: "local package"`.
- **Fix:** decide local versus registry from how the package was loaded, not from its name.
  For example, carry a `local: bool` on the compat event from where the package was
  resolved; nested local dependencies have the same problem. Since this shipped in 2.2.1,
  worth a note in the 2.2.2 changelog.

---

## Medium

### M1. A store into an object taints every other field of it; in Python, every `self.x` (d7db3c1)

- **Where:** `crates/language-flow/src/summary.rs:622` (`stored_into`) and `:739` (the new
  store step in `one_hop`).
- **What happens:** `o.p = secret` now carries on from the whole variable `o`, so reading a
  different field counts as a leak:

  ```ts
  const opts: any = { user };
  opts.password = secret;
  log(opts.user);        // reported as reached by the secret
  ```

  ```python
  self.password = os.environ["S"]
  print(self.username)   # reported as reached
  ```

  JavaScript `this` is left out, but Python `self` is a parameter, so one secret stored on
  `self` taints every attribute read in the method. The docs table (`overview.mdx:432`) does
  say "every use of `o` counts", so this is by design, but it turns one missed case into
  many false positives for secret-in-log codemods.
- **Failing tests:** `review_store_into_object_does_not_taint_other_fields`
  (`crates/language-javascript/src/property_flow_tests.rs`) and
  `review_store_into_self_does_not_taint_other_attributes`
  (`crates/language-python/src/property_flow_tests.rs`).
- **Fix:** carry on from `o` only where `o` is passed whole (an argument, a return, an
  assignment), not into reads of other fields. At least treat Python `self`/`cls` like
  JavaScript `this`.

### M2. References miss a destructured read of a shorthand property, so the documented rename breaks code (5929cdc)

- **Where:** `crates/language-javascript/src/accurate.rs:1027`. The docs
  (`symbols.mdx:152`) say a rename that replaces every reference renames the property too.
- **What happens:**

  ```ts
  // index.ts
  export const Jwt = { sign };
  // use.ts
  const { sign } = Jwt;   // not found
  Jwt.sign("b");          // found
  ```

  Renaming every reference of `sign` leaves `const { sign } = Jwt` reading `undefined`.
  `Jwt["sign"]` is missed the same way.
- **Failing test:** `review_shorthand_references_include_destructured_reads` (`accurate.rs`).
- **Fix:** count object-pattern keys whose source resolves to the same member, or narrow the
  docs.

### M3. A `types` target in `dist/` is taken as a public source file (4fc6e02)

- **Where:** `accurate.rs:1496`, the new loop in `public_specifiers_of`. Unlike the
  `all_entry_points` path (`:2122`), it doesn't skip `.d.ts` targets or check that the path
  resolves.
- **What happens:** with this common layout

  ```json
  "exports": { ".": { "types": "./dist/types/index.d.ts", "default": "./dist/esm/index.js" } }
  ```

  `publicSpecifiers("src/types/index.ts")` answers `["pkg"]`, so a codemod that rewrites deep
  imports to `publicSpecifiers(file)[0]` points imports of `src/types` at the package root.
- **Failing test:** `review_declaration_target_is_not_a_source_twin` (`accurate.rs`):
  `left: ["pkg"]`, `right: []`.
- **Fix:** skip `.d.ts`, `.d.mts` and `.d.cts` targets, and the `types` condition, in that
  loop.

### M4. `resume` refuses the run's own writes as "uncommitted changes" (dc34278)

- **Where:** `crates/workflow/src/write_gate.rs:110`. The new "only the step's own files" pass
  marks the check as passed, but that isn't saved with the run, which still has
  `check_uncommitted: true`.
- **What happens:**
  1. The tree has an unrelated change (`a.ts`).
  2. Step 1 writes the committed file `b.ts`. That's allowed.
  3. Step 2 fails for some other reason.
  4. `codemod workflow resume` re-reads git status, counts the run's own `b.ts` change as
     the user's, and stops: "You have uncommitted changes ... (b.ts)".

  The docs say changes a run made itself don't count, and this is the npm-install case the
  commit was written for.
- **Failing test:** `review_a_resumed_run_that_wrote_clean_files_is_not_checked_again`
  (`crates/workflow/tests/outcome.rs`).
- **Fix:** save "the run has written" for the files-only pass the same way as for the other
  passes, or record the files the run wrote and leave them out on resume.

### M5. With `concurrency`, a batch can run every callback twice (8550d43)

- **Where:** `crates/workflow/src/tasks/for_each_file.rs:1198`. When order matters, the whole
  batch runs again, one callback at a time, after it already ran in parallel.
- **What happens:** anything a callback does besides committing happens twice: console
  lines, `globalThis` state, and network or LLM calls (the last is from reading, not tested).
  Two callbacks that each add an import numbered by a counter write `call-3`/`call-4`, not
  `call-1`/`call-2`. It also triggers on the common "every file adds an import to one barrel
  file" pattern, so those batches pay twice and run one at a time.
- **Failing test:** `review_batch_rerun_runs_each_callback_once`
  (`crates/workflow/tests/commit_order.rs`).
- **Fix:** tag each callback's commits with its file index as they are taken, and sort them,
  instead of running the batch again. If the rerun stays, document that callbacks may run
  twice.

### M6. `semanticAnalysis.root` narrows `definition()` but not `references()` in compat mode (a947c52)

- **Where:** `crates/codemod-sandbox/src/ast_grep/compat.rs:125`. `references()` never looks
  at the compat root.
- **What happens:** with `root: "packages/app"`, `references()` of a function in
  `packages/app` also lists `lib/src/uses.ts`. 2.1 looked only under the root, so a rename
  codemod now edits files outside it. The 2.2.1 changelog says "`semanticAnalysis.root`
  narrows lookups again".
- **Failing test:** `review_compat_semantic_root_limits_references`
  (`crates/cli/tests/workflow_e2e.rs`).
- **Fix:** in `references()`, drop entries outside the root when it is set, with the same
  check as `lands_outside`.

### M7. `workflow upgrade` drops first-wins for `commitEdits([...edits])` (01a954b)

- **Where:** `crates/cli/src/commands/workflow/upgrade/workflow.ts:652`. `cannotOverlap`
  counts array elements, so a single `...edits` counts as one edit.
- **What happens:** `root.commitEdits(edits)` gets `{ overlaps: "first-wins" }`, but
  `root.commitEdits([...edits])` is left alone, and the package is then marked
  `engine: "2.2"`. On `f(f(0));` the upgraded package fails with "commitEdits: edits overlap
  at 0..7 and 2..6", where compat mode wrote `g();`.
- **Failing test:** `review_upgrade_keeps_first_wins_for_a_spread_array`
  (`crates/cli/tests/workflow_e2e.rs`).
- **Fix:** in the array case, treat any spread element as "may overlap".

### M8. `workflow upgrade`'s "read from outside the target" check follows only one variable (2e3423e)

- **Where:** `crates/workflow/src/compat/files.rs:33`.
- **What happens:**

  ```ts
  const cwd = process.cwd();
  const p = join(cwd, "package.json");
  readFileSync(p);   // still rewritten to __codemodFiles0.read(p), which breaks at runtime
  ```

- **Failing test:** `review_a_read_from_outside_the_target_through_two_variables_keeps_fs`
  (`crates/workflow/src/compat/files.rs`).
- **Fix:** follow `const` initializers recursively, with a depth limit and a visited set.

### M9. A pinned version of the user's own package breaks once `@codemod/<name>` exists (f4da887)

- **Where:** `registry.rs:533`. The lookup falls back to the unscoped package only on "not
  found". A missing version is checked later, after `@codemod` was chosen.
- **What happens:** a workflow pins `example@2.0.0` (the unscoped package has 2.0.0).
  `@codemod/example` exists with only 1.0.0. The run fails with
  `VersionNotFound { package: "@codemod/example@2.0.0" }`, naming a package the user never
  typed. Any other error from the `@codemod` lookup (a 5xx, an auth error) also fails the run
  rather than trying the unscoped package.
- **Failing test:** `review_pinned_unscoped_version_survives_an_official_package_of_that_name`
  (`crates/core/src/registry.rs`).
- **Fix:** at least name both packages in the error. Whether to fall back is a product call.

### M10. "Run without a config folder" still crashes in the Windows case it targets (418e560)

- **Where:** `crates/core/src/registry.rs:142`: `RegistryConfig::default()` does
  `get_cache_dir().unwrap()`, and `get_cache_dir` uses `dirs::data_dir()`.
- **What happens:** on Windows, `dirs` builds the config folder and the data folder from the
  same known folder (RoamingAppData), so a runner with no config folder has no data folder
  either. With `APPDATA` set, the new fallback creates the config folder, and `workflow run`
  then panics (exit 101) at that `unwrap`. The existing test passes only because it sets
  `XDG_DATA_HOME`. The changelog says `workflow run` and `jssg run` now work in this case.
- **Failing test:** `review_workflow_run_needs_no_data_folder`
  (`crates/cli/tests/workflow_e2e.rs`). It needs root and `setpriv` to run as a user with no
  home folder, and skips otherwise. Output: `panicked at crates/core/src/registry.rs:142:40:
  ... Other("Could not find home directory")`.
- **Fix:** give `get_cache_dir` the same fallbacks as the config folder, and remove the
  `unwrap`.

### M11. Compat mode no longer finds `a.ts` from `./a.js` (d1fa74a)

From reading. This matches 2.1, and the commit cites usage data for it. But compat codemods
on NodeNext-style TypeScript repos (imports written as `./a.js`) now find fewer cross-file
references than on 2.2.0 and 2.2.1, with no error. The changelog states the new behavior as a
fix and doesn't say who loses what. The Node.js host's function-step path (`hosted.rs`) still
uses 2.2 resolution, so the CLI and the Node host now disagree. Suggest one changelog
sentence on the trade-off, and the same resolution on both hosts.

### M12. `workflow test` never turns the type checker on for callback cases (f63ad48, b1ecba2)

From reading, high confidence. `crates/cli/src/workflow_test.rs:172` builds the semantic
provider with types off, even when the callback imports `types`. A real `forEachFile` run
turns types on from the import. So in a test, `typeOf` answers `undefined` without the "no
checker" error, and `via: "type"` edges are missing. A test can pass where the real run
throws. Fix: use the same import scan (`semantic_mode_for`) there.

---

## Low

- **A destructured dynamic import's reference covers its default value** (5929cdc,
  `oxc_adapter.rs:321`). For
  `const { render = (x: string) => x } = await import("./lib")`, the reference text is
  `render = (x: string) => x`, so a rename drops the default. Failing test:
  `review_dynamic_import_reference_is_the_name_not_its_default`. Fix: use the key's span.
- **Go-to-definition doesn't follow a destructured dynamic import** (5929cdc, `cache.rs:136`),
  though references treat it as an import. Failing test:
  `review_definition_follows_destructured_dynamic_import`.
- **On the Node.js host, `root.edited()` ignores compat first-wins** (f193a4b,
  `crates/cli/npm/src/runtime/ast-grep.mts:73`). Only `commitEdits` is patched. The same
  package passes under the CLI and fails its npm test on Node. Failing test (JS):
  `review_compat_edited_keeps_the_first_of_two_overlapping_edits` in
  `crates/cli/npm/tests/testing.test.mjs` (fails on node, passes on quickjs).
- **The scope counts toward the 50-character name limit** (80e0b22, `publish.rs:808`). A
  45-character name with `registry.scope: "@acme"` published before and is now refused
  locally. Failing test: `review_scope_does_not_count_toward_the_name_length_limit`.
- **`cache clear foo` decides by what's cached, `run foo` by what's in the registry**
  (03e9bf8). When both are cached, it clears `@codemod/foo` and prints only `foo`.
- **Private `@codemod` packages resolve differently per user**: the registry answers 404 for
  a package you can't see, so the same command runs different packages for org members and
  everyone else (f4da887, from reading).
- **`publish --dry-run` still creates the config folder** through `TokenStorage::new()`, and
  its JSON output drops the scope from `package.name` (67a40b3). It uploads nothing.
- The upgrade hint is printed for a registry package nested inside the user's own workflow
  (37ee2a1). `--compat 2.1` on an `engine: "2.2"` package prints "Add engine: "2.1"..."
  (5002d1c). A nested codemod's `console.log` stays on stderr (1acc4d9). After a "No" at the
  uncommitted-changes prompt, later steps that only write clean files also fail (dc34278).
- The compat telemetry test can see extra rows when tests run in parallel, because
  `run_notices` is process-wide (a5d6706).
- A new JS spec test for 7c7c8ee asserts only `reached.size >= 1`, which the start node alone
  satisfies. A stronger regression test is in the patch (`js_dataflow.js`, passes).

---

## Docs and changelog

- The 2.2.2 changelog is now one block with every entry, in both `CHANGELOG.md` and
  `changelog.mdx`. The earlier merge conflict is resolved.
- Claims the code doesn't meet:
  - "Registry requests ... retry ... timeouts": no timeout is ever set.
  - "`semanticAnalysis.root` narrows lookups again" (2.2.1): only `definition()` (M6).
  - "No config folder ... `workflow run` and `jssg run` work" (2.2.1/2.2.2): not on Windows
    without a data folder (M10).
  - "A package run from a local path is reported as `local package`" (`telemetry.mdx`): not
    for compat events (H2).
  - "`npx codemod ai` leaves a `codemod` entry like this one as it is"
    (`model-context-protocol.mdx:53`): it replaces it.
  - "A rename that replaces every reference renames the property with it" (`symbols.mdx`):
    misses destructured reads (M2).
- Missing:
  - The bare-name entry doesn't say an existing unscoped package of the same name stops
    running, or that output shows only the short name (H1).
  - The compat `./a.js` change doesn't say who it affects (M11).
- **Product docs (Mintlify, under `docs/`):** the pages for `codemod run`, `codemod search`
  and the registry should explain the bare-name lookup and how to run an unscoped package,
  once that exists.

## What this review did not cover

- Running the CLI against the real registry or real agents. All results come from repo tests
  and the review tests here.
- Windows and macOS. M10 was reproduced on Linux by running as a user with no home folder.
- The internals of the Node.js semantic bridge (4899f3d: `bridge.rs`, `semantic.mts`, handle
  lifetimes).
- The finer name-based heuristics in the upgrade rewrites (2c2baad, 447057f). They work
  file-wide, so false positives are possible, but none were tested.
- Test-only commits (7ef59ef, 521a559, 9ed2879, 7fb503d, cf73b33) beyond reading the diff.
- The server side of the registry, apart from reading the package lookup and publish
  validation in codemod-app.
- This review used three parallel passes, one each on the semantic engine, compat/upgrade and
  the CLI. Every failing test listed here was run on this branch.
