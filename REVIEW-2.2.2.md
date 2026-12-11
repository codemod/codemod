# Review of the 2.2.2 branches

Reviewed on 2026-12-11. Each branch was diffed against `dev/2.2.2` (418e560).

| Branch | Tip | Commits | Verdict |
| --- | --- | --- | --- |
| `dev/2.2.2-ai-first-run` | 8ed6f85 | 4 | Not ready. 3 high, 4 medium findings. |
| `dev/2.2.2-tear2-retry` | ec55dc8 | 3 | Mostly ready. 1 medium, a few low; no request timeout anywhere. |
| `dev/2.2.2-semantic-fixes` | 81d2c95 | 6 | Ready, with 1 medium gap and notes. |

Severity: **High** means users lose work or get the wrong setup without asking. **Medium**
means wrong output in a realistic case. **Low** means a rough edge or misleading text.

Every finding that says "failing test" has a test in `review-2.2.2/<branch>.patch` on this
branch. Apply it to that branch and run it:

```bash
git checkout dev/2.2.2-tear2-retry
git apply review-2.2.2/tear2-retry.patch
cargo test -p butterflow-core review_
cargo test -p codemod-workflow --lib review_
```

Every test in the patches is named `review_...`. Tests named `review_timing_...` only measure
and print; they pass.

## Checks run

All on Linux, Rust 1.97.1, from the lockfile. Debug info was turned off to save disk
(`CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0`), which doesn't change results.

| Check | ai-first-run | tear2-retry | semantic-fixes |
| --- | --- | --- | --- |
| `cargo fmt --check` | pass | pass | pass |
| `cargo clippy --tests --no-deps -- -D warnings` | pass | pass | pass |
| Tests | `cargo test -p codemod --bin codemod`: 574 pass (plus the 7 review tests, which fail) | `cargo test -p butterflow-core -p codemod-workflow`: 838 pass | `cargo test -p language-python -p language-rust -p codemod-sandbox -p codemod-workflow`: 1063 pass |

`dev/2.2.2` itself also passes `cargo fmt --check`.

Not run: JavaScript tests (`pnpm --filter codemod test`), because none of the three branches
changes JS or TS sources. `cargo xtask schema` was not run; no branch touches the workflow
schema types. No full-workspace `cargo test` was run, only the crates each branch changes.

---

## dev/2.2.2-ai-first-run

Four commits: a fix for an invalid skill stopping setup (f94d4b9), docs moving from
`codemod@next` to `codemod` (f5eb388), and the big one (0f8b9fb + docs 8ed6f85): the hosted
Codemod MCP server, an unpinned update check, and an opt-in `sdk-migration` skill. Most of the
diff is a rewrite of `crates/cli/src/commands/harness_adapter.rs` (about 1,900 lines added,
1,400 removed).

### High 1. The docs promise we leave a local MCP entry alone; the code replaces it

- **Where:** `docs/community/model-context-protocol.mdx:53` against
  `crates/cli/src/commands/harness_adapter.rs:3255` (`is_codemod_local_mcp_launcher`).
- **What:** the MCP page shows this entry and says "`npx codemod ai` leaves a `codemod` entry
  like this one as it is":

  ```json
  { "codemod": { "command": "npx", "args": ["codemod", "mcp"] } }
  ```

  But `is_codemod_local_mcp_launcher` matches exactly that (`npx` + `codemod` + `mcp`), and
  every such entry is rewritten to the hosted server. The branch's own changelog says "A
  `codemod` entry an earlier `codemod ai` wrote is replaced; any other `codemod` entry is left
  as it is", but the check can't tell who wrote `npx codemod mcp`: it replaces it whoever did.
- **Failing test:** `review_docs_local_mcp_entry_is_left_as_is`.
- **Fix:** decide which is meant. If local entries the user wrote should stay, only migrate
  entries that state records as written by `codemod ai`. Otherwise fix the MCP page.

### High 2. A hand edit becomes "ours" after `codemod ai update`, and the next update overwrites it

- **Where:** `harness_adapter.rs:2610` (`managed_state_component_from_snapshot`) takes the
  fingerprint from what is on disk at the time the state is saved (`content_fingerprint`,
  2656). `crates/cli/src/commands/ai/mod.rs:445` and `:484` save the state in update mode even
  when nothing is written. `pristine_managed_paths` (2666) then treats any file whose content
  matches the saved fingerprint as untouched and safe to replace.
- **What happens, step by step:**
  1. `codemod ai` installs `SKILL.md`. State records fingerprint F1.
  2. The user edits `SKILL.md` (now content F2).
  3. `codemod ai update` runs, writes nothing, but saves state again with fingerprint F2.
  4. The next unattended update check sees F2 == F2, calls the file pristine, and replaces it.
     The user's edit is gone with no prompt.
- **Failing test:** `review_hand_edit_survives_state_refresh_by_ai_update`.
- **Fix:** when saving state for a file that wasn't written in this run, keep the old
  fingerprint instead of reading the disk. Only a file the CLI just wrote should get a new one.

### High 3. The unattended update check moves local MCP entries to the hosted server

- **Where:** the update check path in `harness_adapter.rs` (same migration as High 1), run by
  the hooks every 6 hours.
- **What:** a team with a committed `.mcp.json` that runs `npx codemod mcp` locally gets it
  rewritten to `https://app.codemod.com/api/v1/mcp` by a background check nobody ran by hand.
  They lose the local-only tools (`dump_ast`, `node_types`, `jssg_test`, `package_validation`),
  and the hosted server needs an OAuth sign-in the agent can't finish unattended. The change
  lands in a committed file, so it shows up in everyone's diff.
- **Repro:** follows from High 1's test plus the update-check path; no separate test.
- **Fix:** never change MCP entries from the unattended check. Do the migration only in an
  interactive `codemod ai` run, and ask first.

### Medium findings

1. **A user's own Goose stdio extension is replaced.** `harness_adapter.rs:3807`. A user who
   set up `codemod` as a Goose `stdio` extension (with `envs`, a `timeout`, or `enabled:
   false`) gets it replaced by ours: `envs` and `timeout` are lost and `enabled` flips to
   `true`. Failing test: `review_users_own_goose_stdio_extension_is_left_as_is`. Fix: replace
   only entries we wrote, or merge and keep the user's keys.
2. **`--update-policy manual` still runs `npx -y codemod@latest` every 6 hours.** The hook
   written into the project (`harness_adapter.rs:1256` builds the command; the script at about
   line 1906) runs whatever version is latest on npm, unpinned, on every developer's machine.
   "Manual" reads as "nothing runs on its own". This is also a supply-chain risk: a bad
   publish runs on every machine with the hook within 6 hours. Fix: write no hook for
   `manual`, and pin the version (or verify a signature before running) for `auto-safe`.
3. **Edits next to a pristine `sdk-migration` `SKILL.md` are overwritten without a prompt.**
   `harness_adapter.rs:2838` and `:2909`. When `SKILL.md` is untouched but a sibling file in
   the skill folder was edited, the edit is neither listed for the overwrite prompt nor kept.
   Failing test: `review_edit_next_to_pristine_sdk_migration_skill_md_is_kept`. Fix: check
   every file of the skill, not only `SKILL.md`.
4. **`sdk-migration` can't be removed, and "opt-in" doesn't apply to people who already have
   it.** `ai/mod.rs:347` and `harness_adapter.rs:2784`. Users who got it from an earlier
   version keep getting it refreshed; there's no way to say no. Fix: record the choice in
   state and offer removal.

### Medium-low and low

- **The AGENTS.md section claims MCP tools that may not be there** (`harness_adapter.rs:2103`).
  With the hosted server, the local-only tools listed don't exist.
- **`.goosehints` is created in the project without asking** (`harness_adapter.rs:1490`),
  though `docs/community/cli/reference.mdx:37` says install never creates the agent notes file
  without a yes or `--agents-md`. Failing test:
  `review_goose_project_setup_does_not_create_goosehints_without_consent`.
- **A pristine Goose recipe is not refreshed without `--force`** (`harness_adapter.rs:4299`):
  the CLI fails with "Skill file already exists ... Re-run with --force" even when the recipe
  is exactly what we wrote. Failing test: `review_pristine_goose_recipe_is_refreshed_without_force`.
- **Comments in Goose `config.yaml` are lost** when the MCP entry is installed
  (`harness_adapter.rs:3816`; the file is parsed and re-serialized). Failing test:
  `review_goose_config_comments_survive_mcp_install`.
- Codex output says two contradictory things (around lines 883 and 941); the update-check note
  wording (about line 960) doesn't say what it will change; there is no next step telling the
  user to sign in to the hosted MCP (about line 768); the non-interactive behavior change is
  filed under "Fixes" in the changelog; a package skill install still adds the guide without
  asking (about line 1995); `sdk-migration` is verified before it's written in one path
  (`ai/mod.rs` about line 848).

### Already there before this branch (worth a ticket, not a blocker)

- `upsert_managed_block` (about line 2172) deletes everything after the start marker when the
  user removed the end marker.
- Cursor config files are parsed as strict JSON, so a file with comments or a trailing comma
  fails.
- `~/.claude.json` is written in place, not atomically; a crash mid-write corrupts it.
- The user-scope Cursor hook path isn't quoted, so a home folder with a space breaks it.
- `~/AGENTS.md` is written, but agents don't read a file there.

### Not checked on this branch

`auto_safe.rs` and its reconcile logic, the package skill flow end to end, the Claude
`SessionStart` hook, Windows hook scripts, and how real agents (Claude Code, Cursor, Codex,
Goose) behave with the generated files. Not verified: whether Codex accepts the `rmcp` flag we
write; whether guide paths are recorded as managed even when the user declined them; whether
Goose requires a `description` field. This branch was reviewed with help from a second pass;
I checked High 1 and High 2 against the code myself and ran all 7 failing tests.

---

## dev/2.2.2-tear2-retry

Three commits: registry requests are retried (ec55dc8), `commitChanges()` clashes are checked
between every pair of callbacks (f26d7df), and the changelog (681a4da).

### Medium. No request ever times out, though the docs say timeouts are retried

- **Where:** `crates/core/src/registry.rs:217` (`registry_http_client`) and `:351`
  (`RegistryClient::new`): neither client sets `timeout` or `connect_timeout`. Base has none
  either, so the hang itself is old.
- **What:** the new retry logic (`retryable`, line 253) retries `is_timeout()` errors, and the
  troubleshooting page and changelog say "The CLI retries connection errors, timeouts and 5xx
  answers three times". But with no timeout set, a stalled connection (a proxy that accepts
  and never answers, a half-open TCP connection) waits forever. The retry never happens, and
  the first-run case this branch is meant to fix can still hang.
- **Fix:** set a connect timeout and a read timeout on the builder, for example:

  ```rust
  reqwest::Client::builder()
      .user_agent(REGISTRY_USER_AGENT)
      .connect_timeout(Duration::from_secs(10))
      .read_timeout(Duration::from_secs(30))
  ```

  `read_timeout` resets on each chunk, so a large download on a slow line still works. Then
  add a test with a server that accepts and never answers.

### Low. The size from the HEAD request is never used (regression)

- **Where:** `registry.rs:821`:
  `Ok(head) => head.content_length().filter(|size| *size > 0)`.
- **What:** reqwest's `Response::content_length()` is the size of the body it will read, and a
  HEAD answer has no body, so it is always `Some(0)`, filtered to `None`. Base read the
  `Content-Length` header itself and got the real size. Now the HEAD request is sent for
  nothing, and when the GET answer is chunked (no `Content-Length`), the progress callback gets
  a total of 0.
- **Failing test:** `review_the_size_from_the_head_request_is_used_for_progress`. Server
  answers HEAD with `Content-Length: 5` and GET chunked. Branch: progress `[(5, 0)]`. Base:
  `[(5, 5)]` (I ran the same test on `dev/2.2.2`, and it passes).
- **Fix:** read the header, as base did:

  ```rust
  Ok(head) => head
      .headers()
      .get(CONTENT_LENGTH)
      .and_then(|value| value.to_str().ok()?.parse().ok()),
  ```

  Or drop the HEAD request: the GET's own length is used when present, and it saves a round
  trip per download.

### Low. Other retry notes

- **429 is not retried, and `Retry-After` is ignored** (`get_with_retry`, line 312 only
  retries `is_server_error()`). A rate-limited first run fails straight away. Fix: treat 429
  like a 5xx and wait at least `Retry-After`.
- **No jitter** in `RETRY_DELAYS` (line 224): after a registry blip, every client retries at
  the same 0.5/1/2 s marks. Add a small random spread.
- **The download endpoint may count a download per try.** The GET to
  `/api/v1/registry/packages/.../download/...` is retried; if the server counts downloads on
  each request, a retried 5xx inflates the count. Worth checking with whoever owns the stats.
- **Errors that aren't connection errors are labelled "connection error"** (`describe`,
  line 270): a decode or body error says "connection error: ...". Small, but the
  troubleshooting page tells users to check their network on that message.
- The new errors redact the signed query from the URL (`redact`, line 247). Good. A URL with
  credentials in the user-info part (`https://user:pass@host/...`) is not redacted; unlikely
  for the registry.

### Medium (old, not new). The same insertion lands twice when another sorts between

- **Where:** `crates/workflow/src/tasks/merge.rs:293`: duplicates are only removed against
  the last kept edit.
- **What:** three files' callbacks insert into one shared file at the same spot: A inserts
  `// x`, B inserts `// y`, C inserts `// x` again. After sorting (A, B, C), C is compared
  only with B, so `// x` is written twice:

  ```text
  // x
  // y
  // x        <- duplicate
  const a = 1;
  ```

  With imports, that is a duplicate import. The branch's changelog talks about "two imports
  inserted before one line", so this is the case it's about.
- **Failing test:** `review_the_same_insertion_counts_once_even_with_another_between`. It fails
  the same way on `dev/2.2.2`, so it's not a regression.
- **Fix:** dedupe against every kept edit at the same `(start, end)`, not only the last one.

### Medium (old, not new). A whole-file `write` doesn't clash with an insertion at its edge

- **Where:** `merge.rs:268` to `:275`. The overlap loop stops when `b.start >= a.end`. An
  insertion at offset 0 has `end == 0`, so it never reaches the whole-file edit `[0, len)`.
  The same happens for an insertion at the end of the file.
- **What:** callback A calls `file.write("rewritten;\n")`, callback B inserts `import y;` at
  the top. Both land: the file becomes `import y;\nrewritten;\n`, which is not what A wrote,
  and nobody is told. The branch's docs say "a file one writes with `file.write()` while
  another edits it" is a clash.
- **Failing test:** `review_a_whole_file_write_clashes_with_an_insertion_at_its_start`. Also
  fails on `dev/2.2.2`.
- **Fix:** when an edit is a whole-file write (the `whole` check at line 277), compare it with
  every other edit to that file, not only the ones that overlap.

### Low. Comparing every pair is quadratic

Many callbacks making the same edit to one shared file (a common "add this to the index"
codemod) are compared pair by pair. Measured in a debug build
(`review_timing_many_callbacks_making_the_same_edit`): 1,000 identical edits 7 ms, 4,000 edits
110 ms, 16,000 edits 2.0 s. Fine for normal repos; it shows up only on very large monorepos.
Deduping identical edits before the pairwise loop would make it linear for that case.

### Behavior change (intended, documented)

Stricter clashes mean a step that wrote changes before now fails those callbacks. It is in the
changelog under "Stricter". Worth calling out in the release notes too, since 2.2.2 is a patch
release.

---

## dev/2.2.2-semantic-fixes

Six commits: Rust `join` with `anchor: "function"`, Python routers from `APIRouter`
subclasses, Rust calls inside macro arguments, Rust `use ... as` aliases, Rust `pub use`
re-exports as entry points, and Python `definition`/`references` on attributes.

### Medium. Calls inside macros are in the call graph, but data doesn't flow through them

- **Where:** `crates/language-rust/src/facts.rs:1713` (`macro_inner_call`) records the call
  with no arguments (`Vec::new()`, line 1766) and adds no flow from the call's result.
- **What:** after this branch, `callGraph` shows `f -> vat` for
  `println!("{}", vat(base))`, but asking where `net` in `vat` comes from does not find `100`:

  ```rust
  fn vat(net: u32) -> u32 { net / 5 }
  pub fn f() { let base = 100; println!("{}", vat(base)); }
  ```

  And for `let s = format!("{}", secret());`, the value from `secret()` doesn't reach
  `s.len()`. A codemod that uses the call graph to find a callee and then `sources`/`uses` to
  follow the data gets an edge with no data on it, so it under-reports. The changelog only
  claims the call graph, so this is a gap rather than a broken promise.
- **Failing tests:** `review_an_argument_of_a_call_inside_a_macro_flows_into_the_callee`
  (got `["src/lib.rs:5", "src/lib.rs:net"]`) and
  `review_a_value_returned_by_a_call_inside_a_macro_flows_out_of_it` (got
  `["src/lib.rs:secret"]`).
- **Also:** `facts.rs:1670` sets `seen_any = true` for these calls, which turns off the
  "macro without locals" skip. That skip was the only sign the macro wasn't analyzed. Either
  wire up the flow or keep counting the macro as skipped.
- **Fix:** pass the descended argument expressions to `record_call`, and connect the call
  node to the macro's own node, as for calls outside macros.

### Low and notes

- **`pub use` exports: no exports at all when a crate has no dependencies.** `entry.rs:44`
  (`public_items`) looks at the crate from its first dependency (`.next()`, line 51), and
  returns an empty map when there is none. In practice std/core are always dependencies, so
  this only happens when the sysroot isn't loaded (no `rust-src`). Then `pub use`
  re-exports silently aren't entry points. Items on a public path still are.
- **The export map is rebuilt for every file** (`facts.rs:188` creates `Exports` per file
  builder). Measured: a crate with 300 files of 20 `pub fn` each takes 33.0 s for entry
  points with private modules plus `pub use m::*`, against 29.4 s with `pub mod` (no export
  map). About 12% extra, debug build. Not urgent; sharing the map per crate would remove it.
- **Alias references stop silently after 32 aliases** (`symbols.rs:200`, `:207`), and each
  alias scans every local file for its text (`symbols.rs:278`). Neither matters for normal
  code, but the cap gives no sign it was hit.
- **`anchor: "function"` now also stops at closures** (`sg_node.rs:2831` adds
  `closure_expression`). For a match inside `items.iter().map(|x| ...)` the anchor is the
  closure, not the `fn`. Documented in the changelog; worth knowing for codemods that expect
  the outer function.
- **Python `definition`/`references` on attributes is a behavior change** for 2.2 semantics
  (`analysis.rs:297`): `pkg.compute` used to answer for the module, now for `compute`.
  Documented, and 2.1 compatibility mode is unchanged. I probed for false positives on untyped
  receivers and library modules (`review_probe_attribute_on_untyped_receiver_and_library_module`
  in `semantic_python.rs`, which passes and prints what it found): untyped receivers and
  `os.path.join`/`os.getcwd` give no definition and no references, and a typed receiver gives
  exactly its two references. No false positives found.
- `pub(crate) use` is correctly not an export, and a hyphenated crate name is shown with an
  underscore (`my-shop` gives `export my_shop::Priced::price`). Both checked with passing
  tests in the patch.
- The Python `APIRouter` subclass walk is capped at 64 classes
  (`entry_points/mod.rs:485`); fine.

---

## What this review did not cover

- JS/TS tests, because no branch changes JS or TS.
- Running the CLI end to end against a real registry or real agents (Claude Code, Cursor,
  Codex, Goose). All results come from unit and integration tests in the repo plus the review
  tests here.
- Windows. Several ai-first-run findings (hook scripts, paths) may behave differently there.
- Performance on real large repos; the timings above are synthetic and from debug builds.
- The three branches merged together. Each was reviewed against `dev/2.2.2` alone. I did try
  merging them in order (ai-first-run, tear2-retry, semantic-fixes): ai-first-run and
  semantic-fixes merge cleanly, but **tear2-retry conflicts with ai-first-run in
  `docs/community/workflows/changelog.mdx`**. Both add bullets to the 2.2.2 section, and
  tear2-retry also dates 2.2.1 "December 11, 2026" while ai-first-run keeps "Not published yet".
  Resolve by keeping both sets of 2.2.2 bullets and tear2-retry's 2.2.1 date. No tests were run
  on the merged result.
