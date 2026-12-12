# Review of dev/2.2.2-cli-diag-fixes

Reviewed on 2026-12-12. The branch is one commit, be89988 "fix(cli): JSX in .js semantic
lookups, invalid package.json diagnostic, dry-run overlay conflict message", diffed against
`origin/dev/2.2.2-integration` (398f357).

**What it does:** three separate fixes.

1. **JSX in `.js`:** semantic `definition`, `references` and `dataflow` parse `.js`, `.mjs`
   and `.cjs` with JSX on, as ast-grep does. `.ts` is unchanged, so `<T>(x) => x` stays a
   generic arrow.
2. **Broken `package.json`:** an import that fails because a `package.json` on the way isn't
   valid JSON now says `invalid JSON at <path>: <error>` instead of a bare "cannot resolve".
3. **Dry-run conflicts:** a dry-run commit that clashes with another step's edit in the
   in-memory overlay names the file and the other step, and says the disk wasn't touched.
   It used to say the file "changed on disk".

**Verdict:** I suggest merging after one small fix. All three fixes work and the checks are
clean. The new conflict message misnames the other step in the most common parallel
pattern, several steps with one label, and that case is easy to fix (D1). The rest are
small.

## Results at a glance

| # | Finding | Severity | Backed by |
|---|---------|----------|-----------|
| D1 | Two steps with the same label are reported as "another callback" of one step, and the fix hint is dropped | Medium | failing test |
| D2 | The JSON error shows its position twice | Low | failing test + manual run |
| D3 | `ask()`'s context still parses `.js` without JSX, so a React page's imports are missing | Low | failing test |
| D4 | The error still names the internal entry (`'./codemod.js' from '__codemod_entry.js'`) | Low | manual run |

What works: a `.js`, `.mjs`, `.cjs` or `.jsx` file with JSX gets definitions and value
flow; `.ts` still parses `<T,>(x: T) => x` and still refuses `<Local />`. A `package.json`
of `\0` or `{ not json` gives `invalid JSON at …/package.json: …`. Two dry-run steps that
edit the same file in parallel get a message naming both, and the disk stays as it was.

## Checks

| Check | Result |
|-------|--------|
| `cargo fmt --all --check` | clean |
| `cargo clippy -p language-javascript -p codemod-sandbox -p codemod-workflow --tests -- -D warnings` | clean |
| `cargo test -p language-javascript --lib` | 102 passed (6 ignored) |
| `cargo test -p codemod-sandbox --lib -- oxc_resolver a_package_json_that_is_not_json` | 5 passed; the review test fails as described in D2 |
| `cargo test -p codemod-workflow --test hosted` | the branch's 8 pass; the review test fails as described in D1 |
| `cargo test -p codemod-workflow --lib assess::context` | the review test fails as described in D3 |
| Manual: `jssg run` with a broken `package.json` next to the codemod | D2 and D4 seen |

---

## D1. Steps that share a label are reported as one step (Medium)

- **Where:** `crates/workflow/src/tasks/overlay.rs` (`writers`, `writer()`, `apply()`) and
  `crates/workflow/src/tasks/changes.rs` (`overlay_conflict`).
- **What:** the overlay remembers who last wrote a file by the step's **label**, and
  `overlay_conflict` treats "same label" as "same step". Labels aren't unique. The usual way
  to run steps in parallel gives them all one label:

  ```ts
  // workflow.ts: one step per package, all called "Format"
  await Promise.all(packages.map((pkg) =>
    step("Format", async () => { /* edits shared/config.js */ })
  ));
  ```

  Two of those steps editing `shared/config.js` get:

  ```
  conflicting edits to 'shared/config.js' in the dry-run overlay: step 'Format' read it,
  then another callback of step 'Format' changed it before 'Format' committed (the files on
  disk were not touched); nothing was written
  ```

  That reads as a bug inside one step, and it drops the one useful hint
  ("the two steps ran at the same time: make one depend on the other").
- **Failing test:** `review_two_steps_with_the_same_label_are_two_steps` in
  `crates/workflow/tests/hosted.rs`. It commits at positions 1 and 0, both labelled "Format".
- **Fix:** the commit already has the step's `position`, which is unique. Record
  `(position, label)` and compare positions:

  ```rust
  // overlay.rs
  writers: Mutex<BTreeMap<String, (u64, String)>>,
  pub fn apply(&self, planned: &[PlannedChange], position: u64, step: &str) { ... }

  // changes.rs
  if let Some((other_position, other)) = overlay.and_then(|o| o.writer(&plan.path)) {
      let same_step = other_position == task.position;
      return Err(overlay_conflict(&plan.path, &task.label, &other, same_step));
  }
  ```

## D2. The JSON error shows its position twice (Low)

- **Where:** `crates/codemod-sandbox/src/sandbox/resolvers/oxc_resolver.rs:137`.
- **What:** `oxc_resolver`'s JSON message already ends with the position, and the branch
  appends it again. Seen with a `package.json` that has an unquoted key:

  ```
  Error resolving module './codemod.js' from '__codemod_entry.js': invalid JSON at
  /tmp/diag1/pkg/package.json: key must be a string at line 3 column 3 at line 3 column 3
  ```

- **Failing test:** `review_invalid_json_names_its_position_once` (same file).
- **Fix:** use `json.message` alone, or strip a trailing " at line N column M" before adding
  it.

## D3. `ask()`'s context still can't read JSX in `.js` (Low)

- **Where:** `crates/workflow/src/assess/context.rs:416` (`parse_module`). It still uses
  `SourceType::from_path`, which has JSX off for `.js`.
- **What:** the branch fixes semantic lookups, but the import graph that `ask()` shows the
  model is built by a separate parser. A React page kept in `.js` fails to parse, so its
  imports and dependents are left out of the context, with no message.
- **Failing test:** `review_imports_of_a_js_file_with_jsx_are_read` (same file).
- **Fix:** make `source_type_for` public in `language-javascript` (or copy its four lines)
  and use it here.

## D4. The error names the internal entry module (Low, existed before)

The message in D2 says `Error resolving module './codemod.js' from '__codemod_entry.js'`.
`__codemod_entry.js` is the runtime's wrapper; the user's file is `pkg/codemod.js`. Since
the branch now explains the cause, saying "loading pkg/codemod.js" would make it complete.
Not new on this branch.

## Docs and changelog

- `CHANGELOG.md`: three lines in the 2.2.2 block, accurate. The JSX line says "as ast-grep
  does", which is right for ast-grep's JavaScript grammar.
- `docs/community/workflows/reference.mdx`: the commit section now covers the dry-run case.
  Accurate once D1 is fixed.
- **Docs follow-up (`codemod` repo):** none needed beyond what the branch changed.

## How to run the review tests

```bash
git apply review-2.2.2-branches/cli-diag-fixes.patch
cargo test -p codemod-workflow --test hosted review_
cargo test -p codemod-workflow --lib review_
cargo test -p codemod-sandbox --lib review_
```
