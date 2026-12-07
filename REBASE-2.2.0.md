# 2.2.0 candidate: engine stack on codemod@2.1.0

Local only: nothing pushed, published or opened as a PR. Delete this file before the release PR.

## Base

`30e526303` — `chore(bump): Bump codemod crates version to v2.1.0 (#2538)`, what Mo published as
codemod@2.1.0 (Dec 6). It includes `4cde87d84` `feat(jssg): add root.builder ...` (#2536): node
builders that print in the file's style (`root.builder`, `withStyle`, `replace()` taking a built
node).

## What is on top (84 commits)

1. **Engine stack** `dev/2.1-pqc-engine-stack` (`ece316b53..8ed1b699b`, 71 commits), cherry-picked
   in order with no squashing: the 2.1 `codemod/semantic` layout, Rust trait calls
   (`975290e61` → `4dba2dab5`), dataflow perf (`2ed89f410` → `9a774fde1`), wrapper flow, the
   callers perf work and every JS/Rust flow fix up to `8ed1b699b` → `b4753cbb7`, including the CSB
   pin `f29e51884` → `e8b31fc40`.
2. **MCP quick cut** `dev/mcp-semantic-surface` (`78bdb9169..85a9d2581`, 7 commits), cherry-picked
   clean. It forks from the stack at `78bdb9169`, so it lands after the whole stack
   (`85a9d2581` → `50e111233`).
3. `a763b994c` drop `codemod/ast-edit`, then `414016ea6` revert of it (see below). Kept both so
   the attempt and why it failed stay reviewable; squash them away if you prefer.
4. `2c23ea8d3` chore(bump): workspace version 2.1.0 → 2.2.0 (`Cargo.toml` + `Cargo.lock`, the same
   two files Mo's 2.1.0 bump touched; npm `package.json` stays `0.0.0` and is set at publish).
5. `57be6c639` style: `cargo fmt` of the `ast_grep` module list from conflict 1.
6. `aeadddb90` style(mcp): `oxfmt` three MCP files that came in unformatted from the MCP branch.
7. This file.

## Dropped, and why

- **`repo.*` helpers (Dev's rule: none at runtime or in the MCP).**
  - `538e9ecc4` (repo.def/refs/callers/outline) and `e3689e801` (binding them to
    `codemod/workflow`'s `repo`): not in either source branch (they are only on
    `dev/mcp-csb-profiles` / `dev/mcp-runtime-repo`), so there was nothing to drop. The runtime
    `repo` from `dev/runtime-repo-helpers` (T-352) is not in the stack either.
  - `f6120822c` (MCP prototype, added `mcp/src/repo.ts` incl. `repo.sh`): **kept**, because it is
    the commit that creates the MCP server and every later MCP commit builds on it. `85a9d2581`
    deletes `mcp/src/repo.ts` and the `repo.*` docs, and its `intent.test.mjs` checks `repo.*` is
    gone. At the tip, a `git grep` for `repo.(sh|read|grep|def|refs|callers|outline|edit|write|...)`
    finds nothing outside that test. If no `repo.*` anywhere in history matters, squash the 7 MCP
    commits into one.
- **Nothing else was dropped.**

## Mo's builders vs our `codemod/ast-edit`

Our `cd31f5c81` (`6601519fd` here) has two parts: strict `commitEdits` / `root.edited()`, and the
experimental `codemod/ast-edit` module (templates `code(...)`, list- and comment-aware
`replace`/`remove`/`insertBefore`/`insertAfter`, `ensureImport`, `freshName`, and grammar
`builders(lang)`).

- I first dropped all of `codemod/ast-edit` for Mo's `root.builder` (`a763b994c`). The PQC smoke
  then failed at step 3-pre: every callback failed to load with
  `Error loading module 'codemod/ast-edit'`. The audit's model packages import it: 118 non-test
  files in codemod-models use `replace` (85), `code` (52), `remove` (50), `ensureImport` (35),
  `insertAfter` (21), `insertBefore` (16) and `freshName` (15); `builders` is used in
  `hono/3-to-4`, `orpc/1` and `orpc/2`.
- `root.builder` only covers `builders(lang)`. There is nothing in Mo's API for templates,
  `ensureImport`/`freshName` or list-aware inserts and removals. So I reverted the drop
  (`414016ea6`) and `codemod/ast-edit` ships whole, next to `root.builder`.
- **Overlap left for Dev:** `builders(lang)` in `codemod/ast-edit` vs `root.builder`. They don't
  collide (different modules, no shared names), but there are now two ways to build nodes. If
  Mo's should win outright, port the three codemod-models users to `root.builder`, then remove
  `builders` (and the `cargo xtask grammars` builder types) from ast-edit.

## Conflicts and how they were resolved

Conflicts came up in only two cherry-picks; every other commit applied clean (some auto-merged
context).

| Commit | File | Resolution |
|---|---|---|
| `19861ed94` semantic lookups | `.oxfmtrc.json` | Union: Mo's builder tables ignore + our semantic fixture ignore. |
| | `crates/codemod-sandbox/src/ast_grep/mod.rs` | Union: Mo's `mod builders` + our `mod analysis`. |
| `cd31f5c81` strict commitEdits / ast-edit | `ast_grep/sg_node.rs` `replace()` | **Mo's API**: `replace(text)` takes a string or a built node (`replacement_text`); our `JsEdit` fields (`ast_edit`, `tree`) set around it. |
| | `types/modules/ast-grep.d.ts` | **Mo's** `replace(text: string \| Built)`; ours for `commitEdits(edits, { overlaps })` and `edited()`. |
| | `tests/snapshots/stable-api.d.ts` | Same union as the `.d.ts`. |
| | `docs/community/jssg/reference.mdx` | Mo's `replace` text (links Building Nodes) + our `commitEdits(edits, options?)` / `edited` rows. |

Wherever the two APIs met, Mo's won, and semantic didn't need anything changed.

## Checks (at `414016ea6`, the code this file describes)

- `cargo fmt --check`, `cargo clippy --tests --no-deps -- -D warnings`: pass.
- `cargo test` (whole workspace, run before the revert) and `cargo test -p codemod-workflow
  -p codemod-sandbox` after it (849 passed): **1 failure**,
  `codemod-workflow` `callback_file::commits_to_the_file_come_back_as_its_text_and_other_files_fail`
  (`commitChanges(): 'a.ts' is not a file of the target`). **Pre-existing on the stack:** I ran it
  at `8ed1b699b` in a throwaway worktree and it fails the same way there.
- `pnpm --filter codemod typecheck`: pass.
- `pnpm --filter codemod test`: 129/131. The 2 failures (`runCallback resolves definitions with
  semantic analysis`, `runCallback answers data-flow and call-graph queries`) both expect
  `semanticAnalysis: "none"` to turn lookups off, which the stack's `7525639a4` ("lookups always
  see the workspace") made a no-op. They're stale tests from the stack, not from Mo's code. I
  didn't rerun them at `8ed1b699b`.
- MCP (`mcp/`, `npm test`): client 34/34 PASS, `intent.test.mjs` 5/5.
- `pnpm lint`: 0 errors. `oxfmt --check` on tracked files: clean after `aeadddb90`.

## PQC smoke (node-oidc-provider, the cheapest of the four)

Round-10 setup: audit pin `df88e68`, target `48924b4`, same env isolation as `run-serial.zsh`,
nice 19, scored with the unchanged round-10 `score.mjs` and the OIDC all-key file.

| CLI | exit | time | findings | strict positives | negative hits |
|---|---|---|---|---|---|
| R10 report from `f29e51884` (re-scored) | 0 | 60 s | 579 | 77/119 | 0/37 |
| pre-rebase `8ed1b699b` (T-420 pin, SHA `596cd100…`) | 0 | 65 s | 580 | 78/119 | 0/37 |
| **2.2.0 candidate** | 0 | 63 s | 580 | **78/119** | 0/37 |

Pre and post `pqc-report/` (findings.json, cbom.json, REPORT.md, report.html) are byte-identical.
The +1 over R10 is `8ed1b699b`'s K101, which T-420 already reported. The brief's "OIDC 69/119"
predates round 10.

## Left for Dev before publishing

- Remove this file. Squash `a763b994c` + `414016ea6` if you'd rather not keep the attempt.
- Decide the `builders(lang)` vs `root.builder` overlap (above).
- Fix or update the 1 Rust and 2 npm stale tests (they also fail on the stack).
- `CHANGELOG.md`, `docs/community/workflows/changelog.mdx` and `docs/community/api-stability.mdx`
  ("Changes in 2.1") describe the stack as 2.1 / Unreleased. Mo's 2.1.0 didn't ship it: re-head
  as 2.2.0 and reconcile with Mo's 2.1.0 notes.
- The MCP history still contains `repo.*` (see above); squash if that matters.
- Wish skill-docs in `codemod-app` may need the 2.2 module layout and `root.builder`; check them.
