# Handoff: the 4 "before latest" blockers from the Astra review

Thread: "Confirm the 4 latest blockers from the Astra review" (Dec 1–2, 2026).

## Goal

Dev's 2.1 scope note listed four blockers that must be fixed before codemod 2.x goes to the npm `latest` tag:

1. A finished step runs again on resume when two secrets that had the same value later differ.
2. The fallback lock (used where the file system has no file locks) lets two runs hold one target.
3. `rename` can corrupt manifests.
4. A rollback misses a file write that failed part-way.

The asks were: confirm each one with a failing test, then fix them. Dev said "fix 124", which meant fix 1, 2 and 4 and leave 3 alone.

## Done

| # | Status | Where |
|---|--------|-------|
| 1 | Fixed, in `main` | codemod/codemod commit 459b58d, squashed into #2485 (652c16d) |
| 2 | Fixed, in `main` | codemod/codemod commit b7b964c, squashed into #2485 (652c16d) |
| 3 | The duplicate-key case was fixed by Mo (cf8f09a). One YAML edge case is still open, see below | — |
| 4 | Fixed, in `main` | codemod/codemod commit bc2c10c, squashed into #2485 (652c16d) |

- The three fix commits went to `engine/code-first` on Dec 1 as a fast-forward (609ed25 → 459b58d), authored as Dev.
- CI on 459b58d: 17 checks passed, 2 skipped, 1 neutral.
- Dev squash-merged PR https://github.com/codemod/codemod/pull/2485 at 18:50 UTC as 652c16d. Its `crates/` tree is identical to 459b58d.
- #2531 (the v2.0.0 version bump) was merged on top afterwards.
- `engine/code-first` has since been deleted from GitHub.

### What each fix does

**1. `crates/workflow/src/redact.rs`, plus `engine.rs` and `state/src/run_store.rs`.**
- Before: when `param.a` and `param.b` had the same value, a step that used `b` was saved with `a`'s marker. A resume filled the marker from `a`, so if only `a` changed, the step key no longer matched and the step ran again.
- Now: step records carry `Redactions.shared`. Each entry is the list of sources that gave the value, plus an HMAC-SHA256 fingerprint of the value under the store's `local_key()`.
- On resume, `restore_step` fills the marker from whichever source still matches the fingerprint.
- The engine calls `Redactor::set_key(store.local_key()?)` both when a run starts and when it resumes.
- The stored format stays 1. Older builds ignore `shared`.
- Tests:
  - `redact::tests::a_step_stays_matched_when_another_secret_that_shared_its_value_changes`
  - `tests/secrets.rs::a_finished_step_is_not_run_again_when_a_secret_that_shared_its_value_changes`

**2. `crates/state/src/run_store.rs` (`lock_target_by_pid`).**
- The holder file is now `<hash>.pid`. It is created complete, by hard-linking a staged file, so creation fails if the file already exists. Only one run can create it.
- A stale holder file (its process is gone) is moved aside, and the run checks that the file it moved is the one it judged stale. If not, it puts the file back.
- `PidLease` deletes the file on release only while the file still holds its own text.
- Test: `run_store::tests::without_file_locks_two_runs_never_hold_one_target_at_once`. It races two threads 200 times.

**4. `crates/workflow/src/tasks/changes.rs` (`apply_steps`).**
- The undo entry is now pushed before `fs::write`, which truncates the file, so a write that fails part-way is rolled back.
- Test: `tasks::changes::partial_write_tests::a_write_that_fails_partway_is_rolled_back`. It re-runs itself under `ulimit -f 1`, and pipes the child's output so the limit doesn't hit the log file.

## Not done

1. **Blocker 3, the YAML edge case (left alone on Dev's word).**
   - Renaming a YAML key onto a name that already exists removes only the old key's line, so a value written on its own next line is orphaned and the YAML no longer parses:
     ```yaml
     # before: rename a -> b with ^3.0.0
     overrides:
       a:
         ^2.0.0
       b: ^1.0.0
     # after (today)
     overrides:
         ^2.0.0      # orphan line
       b: ^3.0.0
     ```
   - Cause: `map_remove` in `crates/deps/src/edit.rs` (about line 888, called from `map_rename` at about 927) removes only the key's line.
   - The failing spec `edit::rename_spec::renaming_onto_an_existing_key_leaves_valid_yaml_when_the_value_is_on_its_own_line` is pushed on branch `claude/project-thread-oz6gb0`. It fails on current main.
2. **The 8 "should-fix" items** from the same review have not been looked at. The full Astra review text was never found (not in PR #2485 comments, Linear, Slack or project files). The work used only the one-line descriptions in Dev's 2.1 scope note.
3. **Known limit of fix 2.** A build from before the fix still uses the old file name (`<hash>.lock`). An old build and a new build running on one target at the same time, on a file system without file locks, won't see each other's lock.
4. **Possible gap in fix 1.** A twin that is an env var with a name that doesn't look like a credential is only loaded on resume if a record lists it as a source. In that case the alias isn't found, and the step falls back to the old behaviour (it runs again).

## Decisions waiting on Dev

- **Blocker 3 YAML edge: fix now or ship `latest` with it?**
  - Options: (a) fix `map_remove` to remove the whole entry, including continuation lines indented deeper than the key; (b) leave it, since it is rare: it needs a value on its own line and a rename onto an existing key.
  - My pick: (a). It's small and the spec is already written.
- **The 8 should-fix items:** who has the full Astra review text?

## Steps to resume

```bash
cd codemod   # codemod/codemod clone
git fetch origin claude/project-thread-oz6gb0
git checkout claude/project-thread-oz6gb0
# the failing YAML spec
cargo test -p codemod-deps --lib rename_spec
# after fixing map_remove in crates/deps/src/edit.rs, run the whole crate
cargo test -p codemod-deps
# the merged fixes' tests (on main)
cargo test -p codemod-workflow --lib partial_write
cargo test -p codemod-workflow --lib redact
cargo test -p codemod-workflow --test secrets
cargo test -p butterflow-state --lib without_file_locks
```

Disk note: the full `codemod-workflow` test build needs about 15 GB free. Running one `--test <file>` at a time and deleting `target/debug/deps` test binaries between runs worked.

## Where everything is

- Fixes: `main` of codemod/codemod (652c16d, PR #2485). Original commits: bc2c10c, b7b964c, 459b58d.
- Branch `claude/project-thread-oz6gb0` on codemod/codemod: the failing YAML spec and HANDOFF.md, on top of main. No PR.
- `/mnt/project-files/latest-blockers/`:
  - README.md: the confirmation report with causes;
  - failing-tests.patch: the original failing tests;
  - repro-cli.sh: CLI repros for 1 and 4; run it with `bash`.
- `/mnt/project-files/.task-notes/cmsg_01TSPGaAriSnWz4JvYSbfq2RKdbbHvQQdXF9WnFmbTa2sS/working-notes.md`: working notes.
- This doc: `/mnt/project-files/handoff/latest-blockers.md`.
