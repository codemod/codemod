# Review of dev/2.2.2-integration, 23628f17e..666ca9d44

Reviewed on 2026-12-12 at `origin/dev/2.2.2-integration` 666ca9d44.

The range is 3 commits and 2 merges, 27 files:

- 449bfb293 `fix: 23628f17e review findings (sharing, sdk-migration removal, registry)`
- 2e0e1bc11 `fix(jssg): directory test cases write 1.x metrics.json into the output tree`
- 6a6eb8e3e `fix: remaining 23628f17e review items and 2e0e1bc11 verifier gaps`
- 2ef30c375 and 666ca9d44, the merges of those into the integration branch

**Verdict:** no merge mistakes and nothing that loses work. One Medium privacy bug is new in
this range (a local folder in a shared report), plus one Medium wrong dry-run count and four
Lows. Most fixes from my earlier branch reviews hold; the open ones are listed at the end.

Severity, as in the earlier reviews: **High** means wrong package run, lost work, or private
data leaving the machine without the user noticing. **Medium** means wrong output in a
realistic case, or a smaller leak. **Low** means a rough edge or misleading text.

## Results at a glance

| # | Finding | Severity | Backed by |
|---|---------|----------|-----------|
| F1 | `jssg run --share` uploads the absolute local path of a file that `root.write()` changed outside `--target` | Medium | failing e2e test |
| F2 | A dry run counts a file twice when its own transform and another file's `root.write()` both change it | Medium | failing e2e test |
| F3 | With `--target` a folder inside a repo, `files.list` in a dry run lists a new file that the repo's `.git/info/exclude` ignores; after the real run it doesn't | Low | failing unit test |
| F4 | A file edited in one step and renamed to `prod.env` in a later step: the edit's diff is shared | Low | failing workflow test |
| F5 | `codemod ai --remove sdk-migration` doesn't report a `SKILL.md` that is a link; a linked folder is reported as "changed since codemod ai wrote it" | Low | failing unit test |
| F6 | `Retry-After` dates in the two older HTTP formats are ignored | Low | failing unit test |
| — | The 4 MiB share cap now counts step-group copies, so the step view says "not shared" for files the file list shows | Note (on purpose) | earlier review test now fails |

## The merges are clean

Each merge's tree is exactly the tree of the branch it brought in:

```bash
git diff 2e0e1bc11 2ef30c375   # empty
git diff 6a6eb8e3e 666ca9d44   # empty
```

So no hunk was dropped or added twice. Everything below is about the three commits.

## Checks run on 666ca9d44

| Check | Result |
|-------|--------|
| `cargo build -p codemod` | ok |
| `cargo fmt --all --check` | clean |
| `cargo clippy -p codemod-sandbox -p butterflow-core -p language-rust -p codemod-workflow -p codemod --tests -- -D warnings` | clean |
| `cargo test -p butterflow-core --lib` | pass |
| `cargo test -p codemod-sandbox --lib` | pass |
| `cargo test -p language-rust --lib cache` | pass |
| `cargo test -p codemod-workflow --test tasks` | pass |
| `cargo test -p codemod --bin codemod` | pass |
| `cargo test -p codemod --test share_e2e`, `launcher_e2e`, `jssg_test_v1_metrics`, `control_e2e` | pass |

## How to run the review tests

`review-2.2.2-branches/666ca9d44.patch` adds the tests for F1 to F6 and every earlier branch
review test to 666ca9d44. All are named `review_...`. A failing test shows the bug; once
fixed, it can stay as a regression test.

```bash
git fetch origin duet/review-2.2.2-branches dev/2.2.2-integration
git show origin/duet/review-2.2.2-branches:review-2.2.2-branches/666ca9d44.patch > /tmp/666.patch
git checkout --detach 666ca9d44
git apply /tmp/666.patch
cargo test -p codemod --test review_share_root_write                  # F1, F2
cargo test -p codemod-sandbox --lib review_                            # F3, earlier C1
cargo test -p codemod-workflow --test tasks review_                    # F4
cargo test -p codemod --bin codemod review_                            # F5, earlier ai tests
cargo test -p butterflow-core --lib review_                            # F6, earlier share tests
```

The patch passes `cargo fmt --check`. Two earlier ai-first-run tests needed the new
`replace_mcp_entry` and `unattended` fields on `InstallRequest`; nothing else changed in them.

## Medium

### F1. A `root.write()` outside `--target` sends the local folder

New in this range: 449bfb293 and 6a6eb8e3e made `jssg run` report `root.write()` changes, which
weren't reported before. `root.write()` may change any file the semantic workspace can see,
and `--semantic-workspace` is often wider than `--target`.

Example: a monorepo where the codemod runs on one app but follows imports into a shared lib.

```bash
codemod jssg run rootwrite.js --language typescript \
  --target otarget/src --semantic-workspace otarget --share --share-code
```

`rootwrite.js` finds the definition of an imported name and appends a line to that file,
which is `otarget/lib/a_lib.ts`, outside `otarget/src`. The report uploaded:

```json
"diffs": [{
  "path": "/tmp/.tmp1lHMSt/otarget/lib/a_lib.ts",
  "diffText": "Step: JSSG\n--- [before] /tmp/.tmp1lHMSt/otarget/lib/a_lib.ts\n..."
}]
```

On a laptop that is `/Users/<name>/work/<client>/...`, which the earlier share fix (S3)
removed everywhere else.

- **Where:** `crates/cli/src/commands/jssg/run.rs:618-641` reports the path as written.
  `normalize_report_diff_path` (`crates/core/src/report.rs:690-711`) strips the target
  folder, and when the path isn't under it, falls back to the absolute path.
- **Fix:** relativize against the semantic workspace too (or the git root), and as a last
  resort send only the file name, never an absolute path.
- **Failing test:** `review_root_write_outside_the_target_does_not_upload_the_local_folder`
  in `crates/cli/tests/review_share_root_write.rs`.

### F2. A dry run counts a file changed twice as two files

When a file is changed by its own transform and also by another file's `root.write()`, a real
run merges both into one change. A dry run reports them separately:

```js
// both.js: a_lib.ts changes "= 1" to "= 2"; b_user.ts appends a line to a_lib.ts
export default function transform(root) {
  const text = root.root().text();
  if (!text.includes("import")) return text.replace("= 1", "= 2");
  ...
  lib.write(lib.root().text() + "// written by b_user\n");
  return null;
}
```

| | `filesModified` | diffs |
|---|---|---|
| real run | 1 | 1 |
| `--dry-run` | 2 | 2 |

Each dry-run diff starts from the file on disk, so neither shows what the file will become:
the preview shows `= 2` without the new line, then the new line with `= 1`.

- **Where:** `run.rs:596-611` prints and reports the transform's own change, then
  `run.rs:618-641` reports the `root.write()` changes from the text on disk again.
- **Fix:** in a dry run, apply the `root.write()` text on top of the transform's result for
  the same path (as the real run does) and report the file once.
- **Failing test:** `review_dry_run_counts_a_file_changed_twice_once` in the same file.

## Low

### F3. Pending creates skip the repo's exclude file when the target is a subfolder

6a6eb8e3e (M6) makes `files.list` filter a file the run will create by the same ignore rules
as the walk. The walk (`WalkBuilder` with `parents(true)`, `git_exclude(true)`,
`git_global(true)`) reads the repository's `.git/info/exclude` even when `--target` is a
folder inside it, and the user's global gitignore. The new `walk_skips`
(`target_files.rs:373-433`) reads `.git/info/exclude` only at the target folder itself, and
never the global file.

```text
repo/.git/info/exclude   ->  *.gen.ts
target = repo/app; the transform creates app/a.ts and app/b.gen.ts

files.list("**/*") during the run   ->  ["a.ts", "b.gen.ts"]
files.list("**/*") after it         ->  ["a.ts"]
```

- **Fix:** look for `.git/info/exclude` in every ancestor that has a `.git`, and add the
  global gitignore (`ignore::gitignore::GitignoreBuilder` has no global loader, but
  `Gitignore::global()` does).
- **Failing test:** `review_a_created_file_in_a_subfolder_target_follows_the_repo_exclude` in
  `crates/codemod-sandbox/src/sandbox/engine/target_files.rs`.

### F4. Edit, then rename to an env file: the edit is shared

449bfb293 withholds a diff when the file was renamed to or from a path that may hold
secrets, and 6a6eb8e3e carries the mark to every step's copy of that path. It doesn't follow
the file back to its earlier name:

```js
await step("Edit", forEachFile("notes.txt", (f) => f.write(f.text.replace("hunter2", "hunter3"))));
await step("Move", forEachFile("notes.txt", (f) => f.rename("prod.env")));
```

The shared report has one diff, `notes.txt` with `-password=hunter2 +password=hunter3`, not
marked sensitive. Those are the lines of what is now `prod.env`.

- **Where:** the move is noted in `crates/workflow/src/lib.rs:118-126` (`note_move`), but
  `tasks/changes.rs:271-303` marks only diffs at the new path, and `report.rs` matches the
  mark by path.
- **Fix:** when a later step renames a file to a sensitive path, mark the earlier diffs of
  its old path too.
- **Failing test:** `review_a_file_edited_then_moved_to_a_sensitive_path_withholds_the_earlier_diff`
  in `crates/workflow/tests/tasks.rs`.

### F5. `ai --remove sdk-migration` and links

The removal rightly never deletes through a link. What it says about those files is off:

1. A `SKILL.md` that is itself a link (say, to a dotfiles copy) is skipped by
   `if !metadata.is_file() { continue; }` (`harness_adapter.rs:3840`), so it is in neither
   `removed` nor `kept`. The command prints only "sdk-migration is removed", and the state
   forgets the file while it is still there.
2. When the whole `.claude` folder is a link, every file goes to `kept`, and `ai/mod.rs:1326`
   prints "Kept ...: it changed since codemod ai wrote it", which isn't the reason.

- **Fix:** list a linked file in `kept`, and give `kept` a reason (changed, or reached
  through a link) so the message can say which.
- **Failing test:** `review_remove_sdk_migration_reports_a_linked_skill_file_it_left_in_place`
  in `harness_adapter.rs`.

### F6. `Retry-After` in the older date formats

6a6eb8e3e (L1) reads `Retry-After` as seconds or an RFC 2822 date. HTTP also allows two older
date formats, and RFC 9110 asks clients to accept them:

```text
Wednesday, 21-Oct-15 07:28:20 GMT   (RFC 850)
Wed Oct 21 07:28:20 2015            (asctime)
```

Both are ignored, so the retry uses its own backoff. Few servers send these, hence Low.

- **Failing test:** `review_retry_after_accepts_the_obsolete_http_date_formats` in
  `crates/core/src/registry.rs`.

## Note: the 4 MiB cap now counts every copy

449bfb293 (M9) charges every string the report uploads, step-group copies included, so the
upload really stays under 4 MiB. My earlier share review asked for the opposite (count each
diff once), and its test `review_a_shared_diff_counts_once_toward_the_total` now fails:
with twelve 256 KiB diffs, the file list shows all twelve and the step view shows four, the
rest "Diff not shared: the report reached its 4 MiB code limit". That is a fair trade for a
real cap; I'd keep M9 and drop that test. If the step view matters more, the copies could
reference the file list's text instead of repeating it.

## Read and found correct

- Private key detection, `strip_for_sharing`, the share caps, metric redaction, registry link
  and URL redaction, `sanitize_reqwest_error`.
- `jssg run` counting renames, empty creates and real-run `root.write()` once.
- `sdk-migration` removal: containment to this checkout, `..` handling, older absolute-path
  state, fingerprints, empty-folder cleanup, the one 3 s shadow check.
- Launcher: Ctrl-C or `q` exits 130, a second Ctrl-C after 750 ms quits.
- Rust cache: `rust-project.json` is an input; the epoch is checked under the lock.
- `jssg test` writes 1.x `metrics.json` into the temporary workspace, not the fixture.
- CHANGELOG and `docs/community/cli/reference.mdx` match the code.

## Earlier branch reviews: did the fixes land?

Every earlier review branch was already merged before 23628f17e, so their fixes are not in
this range. I ran every earlier review test on 666ca9d44:

| Review | Finding | On 666ca9d44 |
|--------|---------|--------------|
| share-include-code | S1 `@secret` param uploaded | Fixed (`review_share_keeps_secret_params_out_of_the_upload` passes) |
| | S2 keys in code uploaded | Fixed (unit test passes) |
| | S3 local paths in jssg diffs | Fixed for `--target` files; F1 is the same leak through `root.write()` |
| | S4 real-run `--share` uploads nothing | Fixed (`review_jssg_share_of_a_real_run_includes_its_changes` passes) |
| | S5 more secret files withheld | Fixed (unit test passes) |
| | 4 MiB counted twice | Changed on purpose by M9 (see the note) |
| rust-analyzer-reuse | R1 edits outside the root | Fixed (2 tests pass) |
| | R2 `.cargo/config.toml`, toolchain files | Fixed (in the cache's inputs) |
| | R3, R4 | Not rechecked |
| metrics-compat | M1 counts not shown by `jssg run` | Fixed (`review_jssg_run_shows_what_a_1x_package_counted` passes) |
| | M2 to M4 | Not rechecked |
| cli-diag-fixes | D1 same label = one step | Fixed (test passes) |
| | D2 JSON position twice | Fixed (test passes) |
| | D3 JSX in `.js` | Fixed (the branch has the same test) |
| | D4 internal entry named | Not rechecked |
| ai-dx | A1 registry password printed | Fixed (`review_verbose_run_does_not_print_registry_credentials` passes) |
| | Earlier ai-first-run tests | 5 of 7 pass; still failing: hand edit overwritten after `ai update` (High 2) and `.goosehints` created without asking (Low) |
| | Medium 4 `sdk-migration` can't be removed | Fixed by `ai --remove sdk-migration` (F5 aside) |
| pqc-regression | P1 helper decides resolution in `jssg run`/`test` | Not fixed (test fails) |
| | P2 helper imported by package name | Not fixed (test fails) |
| | P3 namespace import | Not fixed (test fails) |
| ctrlc-perf | C1 `files.list` drops ignored files its glob names | Opt-in only: `files.list(glob, { includeIgnored: true })` lists them; the default still drops `apps/web/.env.local`, so the review test fails |
| | C2 pause exits 130 | Unchanged; the launcher now exits 130 too |
| | C4 tracked files in ignored folders | Fixed (tracked files are listed) |

## What this review did not cover

- The semantic waves and the regex memory measurement from the same request; those are
  other jobs.
- Windows paths, and the global-gitignore part of F3 (it needs a real home folder).
- Anything outside the 27 files in the range.
