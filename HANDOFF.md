# Handoff: workflow upgrade as a workflow

Last updated: 2026-12-02. Repository: codemod/codemod.

## Goal

`codemod workflow upgrade` turns a 1.x package (workflow.yaml) into a 2.0 package (workflow.ts).

Dev's scope for 2.0 stable: the upgrade itself runs as a workflow. The workflow does the high-level orchestration and delegates the translation to the existing Rust translator. In 2.1, more of the logic moves from Rust into the TypeScript workflow. Semantic queries don't block 2.0 stable.

The design doc is `design/workflow-upgrade-as-workflow.md` on branch `dev/upgrade-as-workflow`:
https://github.com/codemod/codemod/blob/dev/upgrade-as-workflow/design/workflow-upgrade-as-workflow.md

## Status in one line

Everything for 2.0 is merged to `main` (PR #2485, squash commit 652c16d) and shipped in 2.0.0. Nothing is in progress. The 2.1 phase (P1) has not started.

## What's done

### Merged to main

All of this landed on `engine/code-first`, which was squash-merged as https://github.com/codemod/codemod/pull/2485 ("feat(workflow)!: code-first workflow engine with workflow.yaml compatibility", 652c16d). The branch is deleted on origin. The original commits were:

| Commit | What |
|---|---|
| 76f961d | feat(cli): `workflow upgrade` runs as an embedded workflow |
| 425de91 | docs(workflows) for the above |
| d9a7c9f | 1.x-style fs for upgraded workflows, and the load check |
| 85cf4af | docs for the above |

What it does:

1. **The upgrade is a workflow (default path).**
   - `crates/cli/src/commands/workflow/upgrade/workflow.ts` is embedded in the CLI. It's written to `<data_dir>/codemod/cache/upgrade/<version>/workflow.ts` so resume works.
   - `crates/cli/src/commands/workflow/upgrade/engine.rs` runs it.
   - The workflow has a Plan step (`forEachFile` over the package files; it excludes node_modules, target, dist and hidden directories). It then fails with exit 2 if any package is blocked or two outputs collide, including case-only collisions. Otherwise it runs one Upgrade `forEachFile` step that writes, deletes and `files.create`s.
   - It runs with no approval step (Dev: "drop the extra approval prompt").
   - The old Rust path is still there behind the hidden `--legacy` flag (`fn upgrade()` in `crates/cli/src/commands/workflow/upgrade.rs`).
   - There is a public `--format text|jsonl` flag.
2. **The planner is exposed to the workflow.**
   - `crates/workflow/src/compat/plan.rs`: `plan_upgrade` returns `UpgradePlan {package, create, rewrite, remove, converted, warnings, notes, problems}`. A plan with problems is a blocked package.
   - `compat/reader.rs`: the reader abstraction.
   - `compat/host.rs`: `__codemodUpgradeHost` in every step isolate.
   - `jssg_compat.ts` exports `planUpgrade` from `codemod/compat`. It's left out of the public types, so it's internal in practice.
3. **Upgraded transforms keep their 1.x fs.**
   - Every generated workflow.ts starts with `GENERATED_HEADER` ("// Generated from workflow.yaml by `codemod workflow upgrade`.", in `compat/mod.rs`).
   - `compat::is_upgraded(path)` checks for it. On main it was later relaxed to `has_generated_header`, which also accepts the header below a license comment.
   - `crates/workflow/src/tasks/isolate.rs`: `StepIsolates.legacy_fs = run.v1_compat() || compat::is_upgraded(workflow_path)`. Upgraded workflows' callbacks get the read-only, target-local fs that workflow.yaml transforms get: no overwrites, no paths outside the target. Hand-written 2.0 workflows still get "fs is not available in 2.0 workflows".
   - `crates/cli/src/commands/publish.rs` `bundle_js_file` re-adds the header, because the bundler drops comments.
4. **Load check.**
   - `crates/workflow/src/compat/load_check.rs`, called from `compat/host.rs` `plan()` when the plan has no other problems.
   - It loads each relative script the new workflow.ts imports, in a fresh isolate on its own thread. Planned created and rewritten files are served from memory by a resolver wrapper (`Planned`).
   - These keep the package on YAML (exit 2, "Nothing was upgraded"), naming the module and the import:
     - a missing relative import
     - a Node builtin 2.0 doesn't provide
     - a module that fails to load
   - A bare package that isn't installed is only a note, and the upgrade goes on. Dev chose this ("Keep the note").
   - `--dry-run` reports the same problems and writes nothing.

Tests (all passed when landed, along with clippy):
- `crates/workflow/tests/compat.rs`: 5 fs tests.
- `load_check.rs`: 4 unit tests.
- `crates/cli/tests/workflow_e2e.rs`: 4 e2e tests (blocked stays on YAML, dry run names it, uninstalled package noted, upgraded transform reads files).

Docs updated: `docs/community/workflows/tutorials/upgrade-a-1x-package.mdx` ("Transforms that read files"), `upgrade-from-1x.mdx`, `migrate.mdx`, `docs/community/cli.mdx`, and `docs/changelog.mdx` (2.0.0 Fixes).

### Pushed today, not merged (superseded prototype)

- Branch `dev/upgrade-as-workflow-p0` at 730cd36, "feat(cli): prototype `workflow upgrade --engine` as an embedded workflow". It's on top of `dev/upgrade-as-workflow` (f64c093, the design doc).
- This is the P0 prototype from before the work moved to engine/code-first. The merged code supersedes it. It's kept for reference only; don't merge it.
- https://github.com/codemod/codemod/tree/dev/upgrade-as-workflow-p0

## Verification done

- **Differential, old Rust path vs workflow, 25 fixtures:** 22 identical. Refusal exit codes went from 1 to 2. There are 3 deliberate differences:
  - A symlinked workflow (file or directory) is refused; the old path wrote alias.ts.
  - A case-only collision (Build.yaml plus build.yaml) is refused; the old path wrote both, which clobbers on macOS.
  - A flow-style manifest is left dangling by both paths (P1 fixes it with a parsed edit).
- **nodejs/userland-migrations at 20bbed0, 39 recipes:** output identical to `--legacy`, exit 0, and dry runs wrote nothing. axios and crypto-createcipheriv get the "'dedent' is not installed" note.
- **Real runs of the 6 recipes that call removeDependencies:**
  - Recipes: ansi-colors, axios, chalk, colors, kleur, mocha.
  - Compared workflow.yaml against the upgraded package on app fixtures: all the same, exit 0, dependencies removed from package.json, 3 of 3 src files changed.
  - Before the fs fix, the upgraded packages failed in that step on fs.

## What's not done (P1 and P2 from the design doc, for 2.1)

1. Edit codemod.yaml by parsing it, not as text. Today a flow-style manifest is left dangling.
2. A Node-host binding for `planUpgrade`. The Node addon lacks some engine features, such as ask() consent.
3. Port the 14 `upgrade.rs` tests to workflow tests, then delete the Rust orchestration and `--legacy`. Net lines go down then.
4. P2 (optional): move `legacy.rs` import rewrites into the workflow as `forEachFile` AST edits that run before `planUpgrade`.
5. Audit `compat/` so every file read goes through the reader (oxc loads, the import closure in `legacy.rs::closure`).
6. Decide whether `planUpgrade` stays internal or becomes public experimental API.

## Decisions waiting on Dev

None are blocking. These came up and were never answered:

1. **Capabilities note for upgraded packages.**
   - Today the run still prints "codemod.yaml asks for child_process, fs, which workflow callbacks no longer get" for upgraded packages, though fs reads now work. The `legacy.rs` fs warning text is unchanged too.
   - Options:
     - A: reword it to say fs is read-only and target-local, and child_process calls throw.
     - B: drop the note for upgraded packages and keep it for hand-written ones.
     - C: leave it.
   - My pick: A, because the fs half is now wrong but the child_process half is still true.
2. **Noisy text output.**
   - `--format text` prints engine progress lines and an `Output: {json}` line before the summary.
   - Options:
     - A: hide them unless `--verbose`.
     - B: leave them.
   - My pick: A.

## Known issues and gaps

- The load check reads from disk and planned files, not from pending changes made by earlier steps of the same run.
- The load check only follows relative imports from the new workflow.ts. A helper outside the package that imports `node:child_process` or `node:fs` isn't followed by the import closure (seen with userland-migrations' `utils/src/remove-dependencies.ts`). It works at runtime because fs is allowed and child_process only throws when called.
- In `forEachFile`, a callback that throws drops only its own file and the rest commits. There's no all-or-nothing option.
- `workflow validate` doesn't run the load check.

## How to resume

```sh
git clone https://github.com/codemod/codemod && cd codemod
git checkout main            # all merged work is here
# The code to read first
$EDITOR crates/cli/src/commands/workflow/upgrade/workflow.ts \
        crates/cli/src/commands/workflow/upgrade/engine.rs \
        crates/workflow/src/compat/{plan,host,reader,load_check,mod}.rs \
        crates/workflow/src/tasks/isolate.rs
# Tests (the sandbox needed CARGO_INCREMENTAL=0 and one target at a time to fit on disk)
CARGO_INCREMENTAL=0 cargo test -p codemod-workflow --test compat
CARGO_INCREMENTAL=0 cargo test -p codemod-workflow --lib compat::
CARGO_INCREMENTAL=0 cargo test -p codemod --test workflow_e2e upgrade
cargo clippy --workspace --all-targets
# Try it on a 1.x package
cargo run -p codemod -- workflow upgrade path/to/package --dry-run
cargo run -p codemod -- workflow upgrade path/to/package --legacy   # old Rust path, for comparison
```

To repeat the userland-migrations comparison:

```sh
git clone https://github.com/nodejs/userland-migrations /tmp/ulm && git -C /tmp/ulm checkout 20bbed0
mkdir -p /tmp/ulm/node_modules/@nodejs && ln -s ../../utils /tmp/ulm/node_modules/@nodejs/codemod-utils
# then see ulm2.sh / real6.sh below; edit the paths at the top first
```

For P1, start with item 3 (port the `upgrade.rs` tests). It pins today's behavior before the Rust orchestration is deleted.

## Where everything lives

- Merged code: `main` of codemod/codemod, PR #2485.
- P0 prototype: branch `dev/upgrade-as-workflow-p0`, also as a bundle at `/mnt/project-files/upgrade-as-workflow/upgrade-as-workflow-p0.bundle`.
- Design doc: `design/workflow-upgrade-as-workflow.md` on branch `dev/upgrade-as-workflow`.
- Comparison scripts: `/mnt/project-files/handoff/upgrade-as-workflow/`.
  - `run.py`: the 25 fixtures, old vs new.
  - `ulm.sh` and `ulm2.sh`: the 39 recipes; ulm2 includes the utils symlink.
  - `real6.sh`: the 6 recipes, YAML vs upgraded real runs, with an ESM `dedent` stand-in.
  - They use sandbox paths (`/tmp/claude-0/...`), so edit the paths before running.
- Working notes: `/mnt/project-files/.task-notes/cmsg_01TSPGaAriSnWz4JvYSbfq2RJNCD6oAmWuZ83kMWs7XEfd/working-notes.md`.
- This doc: `/mnt/project-files/handoff/prototype-workflow-upgrade-as-a-workflow.md`, and `HANDOFF.md` on branch `claude/project-thread-y16sxy` of codemod/codemod.
