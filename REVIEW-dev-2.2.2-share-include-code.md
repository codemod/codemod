# Review of dev/2.2.2-share-include-code

Reviewed on 2026-12-11. The branch is one commit, ddd0253 "feat(report): share code changes,
on by default", diffed against `origin/dev/2.2.2-integration` (398f357).

**What it does:** the report's Share dialog gets an **Include code changes** box (on by
default), and `codemod run`, `workflow run` and `jssg run` get `--share` and
`--share-code`/`--no-share-code`. With code on, the uploaded report keeps each file's diff:

- Values of credential-like environment variables are redacted.
- `.env`, key and credential files are withheld.
- Diff text is capped at 256 KiB per file and 4 MiB in all.

**Verdict:** I suggest not merging yet. With code on by default, two kinds of secret go up in
plain text, and anyone with the link can read them:

1. A workflow's `@secret` parameter, once a step writes it into a file (S1).
2. Keys written in the code itself, whenever a changed line sits near them (S2).

`jssg run` also has two problems: it uploads the local folder path in every diff, and on a
real run it uploads an empty report. Both were reproduced end to end against a local stand-in
for the registry.

Severity: **High** means a secret or private code reaches a public link without the user
expecting it. **Medium** means wrong or leaky output in a realistic case. **Low** means a
rough edge.

## Results at a glance

| # | Finding | Severity | Backed by |
|---|---------|----------|-----------|
| S1 | A `@secret` workflow param written into a file is uploaded in plain text | High | failing e2e test + manual run |
| S2 | Keys written in the code (`sk_live_…`, `AKIA…`, `ghp_…`, PEM) are uploaded | High | failing unit test + manual run |
| S3 | `jssg` diffs upload the absolute local path; `codemodName` is a local path | Medium | failing unit + e2e tests |
| S4 | `jssg run --share` on a real run uploads 0 files and no diffs | Medium | failing e2e test |
| S5 | `.envrc`, `.dev.vars`, `secrets.toml`, `*.tfstate.backup` and others aren't withheld | Medium | failing unit test |
| — | The 4 MiB cap counts each diff twice | Low | failing unit test |
| — | `--share-code` without `--share`; `/api/share` default; no delete on the server; CHANGELOG conflict | Low | reading |

What works: values of credential-like environment variables are redacted (seen as
`[redacted:…]` in the upload), `.env`, `*.pem`, `id_rsa` and `.tfstate` are withheld,
the per-file 256 KiB cut lands on a line boundary, and `--no-share-code` uploads no diff text.

## Checks

| Check | Result |
|-------|--------|
| `cargo fmt --check` | clean |
| `cargo clippy -p butterflow-core -p codemod --tests -- -D warnings` | clean |
| `cargo test -p butterflow-core --lib report` | the branch's 13 report tests pass; the 4 review tests fail as described |
| `cargo test -p codemod --bin codemod` | 575 passed |
| `cargo test -p codemod --test workflow_e2e review_` | the 3 review tests fail as described |
| Manual: `workflow run --share` and `jssg run --share` against a local fake registry | S1 to S4 reproduced |

---

## High

### S1. A `@secret` workflow parameter is uploaded in plain text

- **Where:** `crates/cli/src/report_server.rs`, `shared_report()`. It builds a fresh
  `Redactor::with_env(environment())`, which only knows environment variables. The run's own
  redactor also knows `@secret` params, `http()` credential headers, `set-cookie` and an
  agent's `apiKey`, but it isn't used. The commit message says "the run's Redactor".
- **What happens:**

  ```ts
  interface Params {
    /** @secret */
    token: string;
  }
  // a step writes it into a file
  file.write(file.text.replaceAll("TOKEN_HERE", params.token));
  ```

  ```bash
  codemod workflow run -w ./pkg --share --param token=secret_param_value_987654
  ```

  The uploaded report contains:

  ```diff
  -var token = "TOKEN_HERE";
  +let token = "secret_param_value_987654";
  ```

  The workflow docs say a secret parameter is never stored and shows as
  `[redacted:param.token]` "in run and step records, events ... and the report". The local
  report already shows the raw value (that part is older), but this branch now publishes it.
- **Failing test:** `review_share_keeps_secret_params_out_of_the_upload`
  (`crates/cli/tests/workflow_e2e.rs`). It runs the real binary against a fake registry on
  localhost.
- **Fix:** redact diffs with the run's redactor where they are collected
  (`Summary::add_diff`, or when the engine builds the summary), so the local report and the
  shared one both show `[redacted:param.token]`. Keep the environment pass as a second layer.

### S2. Keys written in the code are uploaded; only environment variables are redacted

- **Where:** `crates/core/src/report.rs`, `ShareBudget::diff_text`. The `redact` closure is
  the environment-only redactor from S1.
- **What happens:** a diff carries 3 lines of context around each change. A codemod that
  changes `var old = 1;` in this file

  ```ts
  export const STRIPE_KEY = "sk_live_51Hx…";        // a full Stripe live key
  export const AWS_ACCESS_KEY_ID = "AKIA…";         // a full AWS key id
  var old = 1;
  export const GITHUB_PAT = "ghp_…";                // a full GitHub token
  ```

  uploads all three keys (seen in the end-to-end run for both `workflow run` and
  `jssg run --dry-run`). A private key in a template string goes up the same way. Hardcoded
  keys are common in exactly the old code bases people run migrations on, and this is on by
  default for `--share` and in the dialog.
- **Failing test:** `review_well_known_secret_formats_in_a_diff_are_not_shared`
  (`crates/core/src/report.rs`). The test builds its fake keys from
  pieces at run time, because GitHub's push protection refuses a commit with a
  Stripe-shaped key written out.
- **Fix, in order of effort:**
  1. Redact well-known token formats as well as env values: AWS key ids, GitHub/GitLab
     tokens, Stripe live keys, Slack tokens, JWTs, `-----BEGIN ... PRIVATE KEY-----` blocks.
     A small fixed rule list like gitleaks' covers most of it.
  2. Make `--share` without `--share-code` share paths only, so uploading code needs an
     explicit flag. Keep the dialog's box, but default it off, or show the first redaction
     before publishing.
  3. Say in the dialog and docs that code stays as written apart from those redactions.

---

## Medium

### S3. `jssg run --share` sends the local folder in every diff, and the codemod's local path

- **Where:**
  - `crates/cli/src/commands/jssg/run.rs:528` builds diffs from the absolute file path.
  - `convert_diffs` (`crates/core/src/report.rs`) makes the `path` field relative, but not
    the `--- [before] ...` / `+++ [after] ...` lines inside `diff_text`.
  - `codemodName` is the path given on the command line: `/home/alice/work/codemod.js`, or
    the `-w` folder for `workflow run`.
- **What happens:** `strip_for_sharing` clears `target_path` "so local disk paths aren't
  shared", but the uploaded diff reads:

  ```diff
  --- [before] /home/user/share-e2e/work/target3/src/config.ts
  +++ [after]  /home/user/share-e2e/work/target3/src/config.ts
  ```

  That path carries the user name and folder layout. `workflow run` diffs are relative and
  fine; only the codemod name leaks there. Telemetry already reports a local package as
  `local package` for the same reason.
- **Failing tests:** `review_shared_diff_text_has_no_local_paths` (`crates/core/src/report.rs`)
  and `review_share_sends_no_local_paths` (`crates/cli/tests/workflow_e2e.rs`).
- **Fix:** in `convert_diffs`, rewrite the two header lines with the relative path (or build
  jssg diffs from the relative path). For a local codemod, upload its file or folder name,
  not the full path.

### S4. `jssg run --share` on a real run uploads an empty report

- **Where:** `crates/cli/src/commands/jssg/run.rs:520-540`. Diffs go to the report only in the
  dry-run branch. On a real run `collected_diffs` stays empty, and `files_modified` is taken
  from it.
- **What happens:** `codemod jssg run t.js --target . --share` changes the files, prints
  `Shared report: <link>`, and the uploaded report says 0 files modified with no diffs. The
  local `--report` has the same gap, which is older, but `--share` is new and its docs promise
  code changes.
- **Failing test:** `review_jssg_share_of_a_real_run_includes_its_changes`
  (`crates/cli/tests/workflow_e2e.rs`).
- **Fix:** collect the plain diff on real runs too, before writing, as the dry-run branch
  does.

### S5. Several common secret files aren't withheld

- **Where:** `is_sensitive_share_path` (`crates/core/src/report.rs`).
- **What happens:** these are shared in full, for example:

  ```text
  .envrc
  .dev.vars
  secrets.toml
  terraform.tfstate.backup
  AuthKey_ABC123.p8
  server.ppk
  .yarnrc.yml
  .vault-token
  .s3cfg
  firebase-adminsdk-*.json
  ```

  `.envrc` and `.dev.vars` are where direnv and Cloudflare keep the same values as `.env`.
  `terraform.tfstate.backup` holds the same secrets as `.tfstate`, which is withheld.
- **Failing test:** `review_more_files_that_hold_secrets_are_withheld`.
- **Fix:** add these to the lists. Match `.tfstate` anywhere in the name, not only at the end.
  A content check (S2) covers what a name list misses.

---

## Low

- **The 4 MiB counts each diff twice.** The same text is in the file list and in its step
  group, and both draw on one budget. Once unique code passes about 2 MiB, the "by step" view
  shows "Diff not shared: the report reached its 4 MiB code limit" for files the file list
  shows in full. Failing test: `review_a_shared_diff_counts_once_toward_the_total`. Fix: charge
  a diff once and reuse the same decision for its step-group copy.
- **`--share-code` and `--no-share-code` without `--share` do nothing, silently** (from
  reading). Fix: `requires = "share"` in clap, or a warning.
- **`/api/share` now defaults to `includeCode: true`.** Any caller that sends only `{level}`
  uploads code. The bundled report UI sends the flag, so this only matters for other callers
  (from reading). Fix: default to `false` on the server side and let the UI send `true`.
- **The server keeps whatever it is sent.** `codemod-app` `packages/api/src/entries/hono/reports.ts`
  stores the whole body with no size limit, serves it to anyone with the 128-bit link, and
  has no delete or expiry (from reading `origin/main`). That was fine for paths and counts.
  With code, a way to delete a shared report becomes worth having. This is a product call,
  not a bug in this branch.
- **CHANGELOG conflict.** The branch starts from 418e560 and adds its own `## [2.2.2] -
  Unreleased` above 2.2.0, so merging into integration conflicts in `CHANGELOG.md`. Move the
  entry into integration's existing 2.2.2 block.
- **Missing tests:**
  - Nothing tests that the CLI's share path redacts at all (`shared_report` is untested).
  - Nothing tests `share_report`'s response parsing (`url` versus `shareUrl`).
  - There is no end-to-end `--share` test. The fake-registry helper in the patch can serve
    for all three.

## Docs

- `reference.mdx` and the changelog should say plainly that code is uploaded as written apart
  from the listed redactions, so a key in the code goes up with it (until S2 is fixed).
- The workflow docs' "secret parameters ... never stored ... the report" is untrue for the
  local report today and for the shared one on this branch (S1).
- **Product docs (Mintlify):** the page on shared reports (under `docs/`) should explain the
  new choice, what is withheld and redacted, and that the link is public.

## How to run the review tests

```bash
git fetch origin duet/review-2.2.2-branches dev/2.2.2-share-include-code
git show origin/duet/review-2.2.2-branches:review-2.2.2-branches/share-include-code.patch > /tmp/share.patch
git checkout --detach origin/dev/2.2.2-share-include-code
git apply /tmp/share.patch
cargo test -p butterflow-core --lib review_
cargo test -p codemod --test workflow_e2e review_share review_jssg_share
```

The end-to-end tests start a fake registry on `127.0.0.1` and need no network.
