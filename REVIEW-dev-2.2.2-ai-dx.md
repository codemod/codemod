# Review of dev/2.2.2-ai-dx

Reviewed on 2026-12-12 at its latest tip, d5708ed, diffed against
`origin/dev/2.2.2-integration` (398f357). Five commits:

| Commit | What it does |
|--------|--------------|
| a58c6d6 | `codemod search legacy logger` takes every word as the query; search retries like the registry, with a 10 s connect and 30 s request timeout |
| 785ed27 | The session hook stops rewriting its state file; the `codemod` skill (1.3.0) says when a codemod beats editing by hand |
| d77c081 | The skill's scaffold command uses `codemod init` with all its flags |
| 68a4717 | The update check's stamp file is added to a `.gitignore` next to it, keeping existing rules |
| d5708ed | Registry URLs in retry errors drop user info, query and fragment; an error body is shown as plain text, at most 300 characters |

**Verdict:** I suggest merging after A1 and A2. Each change does what its commit says, and
the checks are clean. Two things need a fix first:

- **A1:** the changelog promises that registry URLs in errors and logs drop credentials, but
  `codemod run --registry https://user:token@host` still prints the token, without
  `--verbose`.
- **A2:** the new skill tells agents that `codemod init` requires flags, while the MCP
  instructions on the same branch say the opposite, and `dev/2.2.2-init-e2e` makes the
  flags optional.

**Earlier findings:** this branch fixes none of my earlier `ai-first-run` findings. All 7
of their review tests still fail here. See the table below.

## Results at a glance

| # | Finding | Severity | Backed by |
|---|---------|----------|-----------|
| A1 | `codemod run --registry http://user:secret@host` prints the secret (progress line, and `--verbose` logs) | Medium | failing e2e test + manual run |
| A2 | Skill says `codemod init` requires its flags; this branch's MCP instructions say rely on defaults; `init-e2e` makes them optional | Medium (cross-branch) | reading |
| A3 | Skill sends agents to `ai docs jssg` for `types`, `dataflow`, `callGraph`; the CLI's copy of that doc covers only `symbols`. It also leaves Rust out | Low | manual run |
| A4 | Only search got timeouts; package info and downloads still have none | Low (earlier finding, partly fixed) | reading |

## Checks

| Check | Result |
|-------|--------|
| `cargo fmt --all --check` | clean |
| `cargo clippy -p butterflow-core -p codemod-mcp -p codemod --tests -- -D warnings` | clean |
| `cargo test -p butterflow-core --lib registry` | 52 passed |
| `cargo test -p codemod --bin codemod -- harness_adapter search suitability` | 146 passed; the 7 earlier review tests fail (below) |
| `cargo test -p codemod --test ai_cli_tools` | 13 passed |
| `cargo test -p codemod --test review_registry_redaction` | the review test fails as described in A1 |
| Manual: `codemod run --registry http://alice:<pw>@127.0.0.1:<closed port>` | A1 seen |
| Manual: `ai docs jssg`, `jssg test --help`, `workflow run --help`, `init` with the skill's flags | the skill's commands work; A3 seen |

What works:

- `codemod search sql --language python injection` sends `q=sql injection`, and a quoted
  query is sent as is.
- A 503 is retried, a 404 isn't, and a stalled answer times out and is retried.
- Retry errors name `http://host/api/...` with no user info or query, and an error body
  loses its terminal escapes.
- After setup, editing `CLAUDE.md` leaves the state file unchanged, and the state records
  `.claude/skills/codemod/SKILL.md` instead of an absolute path.
- The stamp's `.gitignore` keeps existing rules, isn't rewritten on the next session, and
  setup says when git already tracks the stamp.

## Earlier `ai-first-run` findings: are they fixed?

None are. The branch changes which files the state fingerprints and how paths are stored,
but not the code paths behind these findings. I applied
`review-2.2.2/ai-first-run.patch` unchanged and all its tests still fail.

| Earlier finding | Status on ai-dx |
| --- | --- |
| High 1: a local `npx codemod mcp` entry the docs say is left alone is replaced | Not fixed (`review_docs_local_mcp_entry_is_left_as_is` fails) |
| High 2: a hand edit becomes "ours" after `codemod ai update`, then is overwritten | Not fixed (`review_hand_edit_survives_state_refresh_by_ai_update` fails) |
| High 3: the unattended update check moves local MCP entries to the hosted server | Not fixed (follows from High 1) |
| Medium 1: a user's own Goose stdio extension is replaced | Not fixed (`review_users_own_goose_stdio_extension_is_left_as_is` fails) |
| Medium 2: `--update-policy manual` still runs `npx -y codemod@latest` every 6 hours | Not fixed (runner unchanged) |
| Medium 3: an edit next to a pristine `sdk-migration` `SKILL.md` is overwritten | Not fixed (`review_edit_next_to_pristine_sdk_migration_skill_md_is_kept` fails) |
| Medium 4: `sdk-migration` can't be removed | Not fixed |
| Low: `.goosehints` created without consent | Not fixed (`review_goose_project_setup_does_not_create_goosehints_without_consent` fails) |
| Low: a pristine Goose recipe isn't refreshed without `--force` | Not fixed (`review_pristine_goose_recipe_is_refreshed_without_force` fails) |
| Low: Goose `config.yaml` comments are lost | Not fixed (`review_goose_config_comments_survive_mcp_install` fails) |
| Low: the `AGENTS.md`/`CLAUDE.md` section says the MCP server "gives the same tools" | Not fixed (`harness_adapter.rs:2192`, reworded around it but the line is the same) |
| Integration Medium: no registry request ever times out | Partly fixed: search only (A4) |
| Integration Low: the HEAD request's size is never used | Not touched |

---

## A1. Registry credentials are still printed (Medium)

- **Where:**
  - `crates/cli/src/commands/run.rs:216`: the progress line, printed on every run.
  - `crates/core/src/registry.rs:431`: `info!("Resolving package: ... from registry: {}")`.
  - `crates/core/src/registry.rs:682`: `debug!("Fetching package info from: {url}")`.
  - `crates/core/src/registry.rs:787`: `debug!("Downloading package from: {download_url}")`.
- **What:** d5708ed redacts URLs in retry errors and in the retry `debug!` lines, and the
  changelog says "Registry URLs in errors and logs drop user info". The URL is still printed
  as given in the places above. Seen with the branch's binary, no `--verbose`:

  ```
  $ codemod run @acme/x --registry "http://alice:<pw>@127.0.0.1:52999" --dry-run
  [1/2] 🔍 Resolving package from registry: http://alice:<pw>@127.0.0.1:52999 ...
    × Registry error: Registry request GET http://127.0.0.1:52999/api/v1/registry/packages/@acme/x failed (4 attempts): ...
  ```

  The error line is clean; the line above it isn't. In CI that line goes into the build
  log. `whoami`, `logout` and `unpublish` print the registry URL the same way.
- **Failing test:** `review_verbose_run_does_not_print_registry_credentials` in
  `crates/cli/tests/review_registry_redaction.rs`. It builds the password at run time.
- **Fix:** `redact_url` is already public. Use it wherever a registry URL is printed or
  logged:

  ```rust
  // run.rs
  progress(format!("{} 🔍 Resolving package from registry: {} ...",
      style("[1/2]").bold().dim(), butterflow_core::registry::redact_url(&registry_url)));
  // registry.rs
  info!("Resolving package: {} from registry: {}", spec, redact_url(registry));
  debug!("Fetching package info from: {}", redact_url(&url));
  ```

## A2. The skill and the MCP instructions disagree about `codemod init` (Medium, cross-branch)

- **Where:** `skills/codemod/SKILL.md` and `skills/codemod/commands/codemod.md` (and their
  copies under `crates/cli/src/templates/ai-native-cli/codemod-cli/`, which match), against
  `crates/mcp/src/lib.rs:1812`.
- **What:** the skill now says:

  ```text
  npx codemod init <path> --no-interactive --project-type ast-grep-js --package-manager npm
    --language <language> --description "..." --author "<author>" --license <license>
    (this CLI requires all of these with `--no-interactive`)
  In non-interactive `codemod init`, `--description`, `--author` and `--license` are required.
  ```

  The MCP server's instructions on the same branch still say "pass only user- or
  task-provided metadata flags and rely on CLI defaults/auth-derived author handling". An
  agent with both gets opposite advice. Once `dev/2.2.2-init-e2e` lands, "requires" is
  false too: every flag has a default there.
- **Fix:** passing real metadata is still the better advice, since the defaults are
  placeholders. Reword the skill as "Pass `--description`, `--author` and `--license` so the
  package doesn't ship with placeholders", and make the MCP instructions say the same.
  Whichever of the two branches lands second should do it.

## A3. The skill points to a doc that doesn't cover what it names (Low)

The skill says to use `types(lang)`, `dataflow(lang)` with `crawl()`, and `callGraph(lang)`,
then "Read `npx codemod ai docs jssg` for the API". The copy of that doc in the CLI
(`CODEMOD_MCP_PUBLIC_DOCS_OFFLINE=1 codemod ai docs jssg`, 3,796 lines) never mentions
`dataflow`, `callGraph`, `types(`, `crawl` or `entryPoints`. Only `symbols` appears, in
troubleshooting. The online copy may differ; I didn't fetch it. The skill also says
"JavaScript/TypeScript and Python are supported", but `AnalysisLanguage` includes `"rust"`
in 2.2.2. **Fix:** point to the `codemod/semantic` type definitions or a semantic doc, and
add Rust.

## A4. Only search got timeouts (Low, earlier finding)

`registry_http_client()` (`registry.rs:217`) still sets no timeout. The search client adds
10 s and 30 s, but package info and downloads in `codemod run` can still wait forever on a
stalled answer. **Fix:** set the connect timeout in `registry_http_client()` itself, plus a
read timeout for downloads (a total timeout would cut off big packages on slow links).

## Smaller notes

- `ignore_file_names_stamp` only counts a line that names the stamp exactly (or with `/`). A
  `.gitignore` holding `*` already ignores it and still gets the entry appended. That's
  harmless. A user's `!last-check-epoch-secs` is undone by the appended line, though. That's
  rare, but checking the line before would avoid it.
- A stalled registry now takes about 2 minutes to fail (4 attempts of 30 s plus waits).
  Before, a stalled answer never ended, so this is still better. The changelog line
  compares it with the old 75 s connect failure, which is a different case.

## Docs and changelog

- `CHANGELOG.md` and `docs/community/workflows/changelog.mdx`: the redaction line
  overstates until A1 is fixed. The rest is accurate.
- `docs/community/cli/reference.mdx`: `[QUERY]...` is documented.
- **Docs follow-up (`codemod` repo):** user- and Wish-facing (search usage, skill 1.3.0). If
  Mintlify pages show `codemod search "<query>"` with quotes as required, or list
  `codemod init` flags as required for agents, they need the same change.

## How to run the review tests

```bash
git apply review-2.2.2-branches/ai-dx.patch
cargo test -p codemod --test review_registry_redaction
cargo test -p codemod --bin codemod review_
```
