# Review of dev/2.2.2-rust-analyzer-reuse

Reviewed on 2026-12-11. The branch is one commit, 7641e33 "perf(semantic): reuse the
rust-analyzer workspace across workflow steps", diffed against `origin/dev/2.2.2-integration`
(398f357).

**What it does:** each workflow step makes a new semantic provider, and before this change
each one loaded the Cargo project and the standard library again (seconds per step). Now,
when a workspace-scope provider is dropped, its loaded workspace goes into a process-wide
cache (`crates/language-rust/src/cache.rs`, one entry). The next provider for the same root
takes it, re-reads the text of its files from disk, and loads again only when:

- a `.rs` file under the root was added or removed, or
- a `Cargo.toml`, `Cargo.lock` or `rust-toolchain(.toml)` under the root changed, or a
  `Cargo.toml`/`Cargo.lock` in a folder above it changed.

**Verdict:** I suggest fixing R1 before merging. The reuse itself works: a two-step workflow
loads the workspace once, memory stays flat over 20 reused steps, and the branch's own tests
pass. But when the target folder is one crate of a bigger project, an edit to a crate outside
that folder isn't seen by the next step, so lookups answer from the old code.

Severity: **Medium** means wrong answers in a realistic case. **Low** means a rough edge or a
rare case.

## Results at a glance

| # | Finding | Severity | Backed by |
|---|---------|----------|-----------|
| R1 | Edits to a path dependency or a sibling workspace member outside the target folder aren't seen by the next step | Medium | 2 failing tests |
| R2 | `.cargo/config.toml` and toolchain files above the target aren't checked | Low | reading |
| R3 | A degraded load (no downloaded deps, missing toolchain) is reused after the step that fixes it | Low | reading |
| R4 | The kept workspace stays loaded for the life of long-lived processes (`codemod-node`, `codemod-mcp`) | Low | reading |
| — | CHANGELOG conflict with integration | Low | `git merge-tree` |

What I checked and found fine:

- **Edits under the root:** the next step sees them. The branch's `reuse.rs` covers this, and
  so did my runs.
- **Memory across steps:** no growth over 20 reused steps (resident memory 1452 MiB after step
  1, 10 and 20 in a debug build).
- **Two lookups at once:** the new `loading` lock didn't slow file-scope lookups. Two files
  on two threads took 0.99x the time of one on the branch, against 1.04x on integration.
- **Workflow level:** a two-step workflow loads the workspace once (new test, passes).

---

## Medium

### R1. Edits outside the root aren't seen by the next step

- **Where:** `crates/language-rust/src/cache.rs:38` (`Inputs::read`) and
  `crates/language-rust/src/workspace.rs` (`sync_from_disk`). Both only look under the root:
  `Inputs` lists `.rs` files under the root, and `sync_from_disk` re-reads `local_files()`,
  which keeps only non-library files whose path starts with the root (`workspace.rs:263`).
- **What happens:** a codemod run at `app/`, where `app` uses a crate next to it:

  ```toml
  # app/Cargo.toml
  [dependencies]
  lib = { path = "../lib" }
  ```

  A shell step renames `lib::vat` to `lib::levy` in `../lib/src/lib.rs` and in
  `app/src/lib.rs`. The next step asks for the definition of `levy(net)`:

  ```text
  reused workspace (the branch):  definition = None
fresh load (before the branch): definition = lib/src/lib.rs:levy
  ```

  The same happens for a sibling member of a Cargo workspace when the run's target is one
  member folder (`--target crates/app`), and for any new module added there: the new `.rs`
  file isn't under the root, so the workspace isn't loaded again.

  Running a codemod on one crate of a monorepo, with a shell step (`cargo fix`, a script, a
  second codemod) touching shared crates, is a normal shape. The changelog line says
  "Answers are unchanged", which is untrue in this case.
- **Failing tests:**
  `review_an_edit_to_a_path_dependency_outside_the_root_is_seen_by_the_next_step` and
  `review_a_new_module_in_a_sibling_workspace_member_is_seen_by_the_next_step`
  (`crates/language-rust/tests/review_reuse.rs`). Each asks the same question once on the
  reused workspace and once after a fresh load, and expects the same answer.
- **Fix:** build `Inputs` from what the workspace actually loaded, not from the root folder:

  ```rust
  // after the first load
  let rs_files = workspace.all_source_files();      // every crate root's files, any folder
  let manifests = workspace.manifest_paths();       // each package's Cargo.toml, plus the lock
  ```

  Then compare those on reuse, and make `sync_from_disk` re-read the same list. The cheaper
  alternative is to skip reuse when any package's manifest lies outside the root.

---

## Low

- **R2. Cargo config and toolchain files above the root, or in hidden folders, aren't
  checked.** `scan` skips hidden folders, so `.cargo/config.toml` (which can change
  `[patch]`, features and target) is never in `Inputs`. `rust-toolchain.toml` is only checked
  under the root, while rustup reads it from folders above too. A step that edits either keeps
  the old workspace. Fix: add `.cargo/config.toml`/`.cargo/config` and the toolchain files to
  the ancestor walk in `Inputs::read`.
- **R3. A degraded load is kept after the step that would fix it.**
  `RaWorkspace::load` falls back to a manifests-only graph when the offline `cargo metadata`
  fails, for example when dependencies aren't downloaded yet, or the pinned toolchain isn't
  installed. A shell step that runs `cargo fetch` or `rustup toolchain install` changes
  nothing `Inputs` hashes when `Cargo.lock` already existed, so the next step reuses the
  degraded workspace instead of getting full answers (from reading). Fix: don't keep a
  workspace loaded as `LoadedAs::Manifests` or `CargoNoDeps`, or keep it only with a flag that
  makes `take` load again.
- **R4. The kept workspace lives as long as the process.** Nothing outside tests calls
  `clear_workspace_cache`, so the last workspace stays loaded after a run ends. In the CLI
  that's harmless. In long-lived processes it holds the memory until another root replaces it:
  - `codemod-node` runs workflows inside the user's Node process.
  - `codemod-mcp`'s jssg test handler builds providers through `semantic-factory`.

  One load measured about 430 MiB in a debug build, including the conditional views kept on
  it. The memory test shows no growth across 20 reused steps (below). Fix: call
  `language_rust::clear_workspace_cache()` when a workflow run or an MCP request finishes, or
  drop a kept entry after it has been idle for a while.
- **CHANGELOG conflict.** The branch adds its line to the 2.2.2 block from 81d2c95. Merging
  into integration conflicts in `CHANGELOG.md`, because integration changed the lines around
  it. Re-apply the line on top of integration.
- **Missing test, now added:** the branch tests reuse at the provider level only. The patch
  adds `review_a_workflow_loads_the_rust_workspace_once_across_steps`
  (`crates/workflow/tests/semantic_rust.rs`), which runs a two-step workflow and checks that
  the workspace loads once. It passes on the branch and
  guards the speed-up from now on.

## Checks

| Check | Result |
|-------|--------|
| `cargo fmt --check` | clean |
| `cargo clippy -p language-rust -p codemod-workflow --tests -- -D warnings` | clean |
| `cargo test -p language-rust` | all branch tests pass, including `reuse.rs`; the 2 review staleness tests fail as described |
| `cargo test -p codemod-workflow --test semantic_rust` | 16 passed, including the new workflow-level test |
| Memory and timing probes (`review_timing_*`) | print only; numbers above |

## Docs

- The changelog line should say what reuse depends on: a `.rs` file or manifest changing
  *under the target folder*. Until R1 is fixed, it shouldn't say "Answers are unchanged".
- **Product docs (Mintlify):** none needed. This is a speed change with no new option.

## How to run the review tests

```bash
git fetch origin duet/review-2.2.2-branches dev/2.2.2-rust-analyzer-reuse
git show origin/duet/review-2.2.2-branches:review-2.2.2-branches/rust-analyzer-reuse.patch > /tmp/ra.patch
git checkout --detach origin/dev/2.2.2-rust-analyzer-reuse
git apply /tmp/ra.patch
cargo test -p language-rust --test review_reuse -- --nocapture
cargo test -p codemod-workflow --test semantic_rust review_ -- --test-threads=1 --nocapture
```

The tests that take turns on the process-wide cache need `--test-threads=1` in the workflow
crate (its other tests load workspaces too).
