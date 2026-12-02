# Handoff: docs pass for Codemod 2.0 stable

Status as of 2026-12-02: **done and merged.** Nothing is in progress and nothing is unpushed.

## Goal

Dev asked (Nov 30): "make whatever improvments needed in docs for stable 2.0. make sure docs dont refer to alpha". Later in the same thread Dev asked to "Fix the hint": the post-upgrade CLI hint that suggested installing 1.x.

Scope was the codemod/codemod repo: `docs/` (Mintlify), the root and npm READMEs, and the one CLI hint. The semantic query API (callGraph, dataflow, crawl) was deliberately left out of the docs.

## What's done

All commits are authored as Dev Agrawal, with no Claude attribution. They were pushed as fast-forwards to `engine/code-first`, which then landed on `main` as the squash merge of PR #2485 (652c16d, https://github.com/codemod/codemod/pull/2485). `engine/code-first` no longer exists on GitHub. `codemod-cli@2.0.0` is tagged at ece316b.

| Commit (pre-squash) | What it did |
|---|---|
| 664dad3 docs: run 2.0 with npx codemod@next | ~250 commands switched to `npx codemod@next` / `npm install codemod@next`. One note in the quickstart and an Install section in cli.mdx say why: `latest` is still 1.x. package.json script examples keep bare `codemod jssg test`, because the package depends on `codemod`. |
| 2248a82 docs: drop alpha-era notes from the 2.0 docs | Removed alpha.N mentions from the upgrade, exit-code, CLI, reference, migrate, control, first-workflow and ci-and-agents pages, and one doc comment in workflow.d.ts. |
| 005e38c docs(changelog): open with the 2.0.0 stable release | community/workflows/changelog.mdx opens with a 2.0.0 "Stable release" entry (deliberately undated). Alpha entries are kept below it as history. |
| c470304 docs: lead with workflow.ts for registry packages and the workflow reference | enterprise/registry.mdx uses `codemod("@org/pkg")` from workflow.ts first and keeps YAML second. The quickstart "Workflow reference" card describes workflow.ts. |
| f238c74 docs: run semantic analysis examples from workflow.ts | jssg/semantic-analysis.mdx examples use `forEachFile({ semanticAnalysis: "workspace" })`. It also notes that `root.write()` throws in forEachFile callbacks. Also: campaigns next steps, performance `-w`, and an Insights MCP link fix. |
| d1dfbbf docs: say how to add codemod 2.0 to an upgraded package | metrics.mdx wording, plus a line in the upgrade tutorial (that page was later rewritten by the upgrade-as-workflow work). |
| ea0837d docs(studio): say how Studio's workflow.yaml projects run on 2.0 | Studio still creates workflow.yaml projects (checked codemod-app), so the page keeps that. It now says 2.0 runs them unchanged, links `workflow upgrade`, and says the Run CLI command uses `@latest` (1.x): change it to `@next`. |
| 3d7455f docs(guides): run migration recipes with npx codemod@next | The five guides/migrations pages. Fixed the Zod guide's broken `npx codemod jssg run zod-3-4` to `npx codemod@next zod-3-4`. |
| 8b0bd58 fix(cli): suggest installing the running codemod version after an upgrade | crates/cli/src/commands/workflow/upgrade.rs: the hint now says `npm install --save-dev codemod@<running version>` via `codemod_package()`. New test `the_install_hint_installs_the_running_version`. Upgrade tests passed and clippy was clean. |
| 64e04cb docs(readme): show workflow.ts and run 2.0 with codemod@next | README.md and crates/cli/npm/README.md: `codemod@next`, a workflow.ts example, removed the false "launcher refreshes to latest" claim and the Docker/Podman claim, and added `workflow upgrade` to the command table. |

How it was checked:
- I built the CLI and ran the upgrade tutorial end to end (dry run, upgrade, validate, run, jssg test). The output matched the page.
- A link checker over every nav page and internal link found everything resolves.
- `git grep` on main shows no "alpha" in docs outside the changelogs.

## What's not done (outside this thread's scope, not started)

1. **Studio's Run CLI button gives `npx codemod@latest <pkg>@<ver>`**, which runs 1.x. It's in codemod-app `packages/api/src/models/core/ast-grep-studio-session.ts:225` (`generateCodemodCliCommand`). The fix is to return `npx codemod@next ...` while `latest` is 1.x.
2. **Studio still scaffolds and requires `workflow.yaml`** (codemod-app `apps/nextjs/src/app/(studio)/studio/_hooks/_utils/get-store-defaults.ts`, `_utils/workflow-validation.ts`). Moving Studio to workflow.ts is product work.
3. **The `zod-3-4` registry package looks like an unfinished starter.** Its README describes removing console.log, and its workflow has an npm-install step and a "Remove console.log statements" step. Meanwhile docs/guides/migrations/zod-3-4.mdx promises a Zod 3 to 4 migration. Someone needs to check the package or the guide.
4. **When `latest` moves to 2.x**, every `codemod@next` in docs and READMEs (about 300) should go back to `codemod`, along with the "why @next" notes in oss-quickstart.mdx, cli.mdx, upgrade-from-1x.mdx, the changelog note and both READMEs. To find them:
   ```bash
   git grep -n 'codemod@next' -- docs README.md crates/cli/npm/README.md
   git grep -n -i "\`next\` tag" -- docs README.md crates/cli/npm/README.md
   ```
5. The anchor `/community/package-structure#package-metadata-codemod-yaml` (used in cli.mdx and registry.mdx) wasn't verified against Mintlify's slug rules.

## Decisions waiting on Dev

- **Date on the 2.0.0 changelog entry**: options are (a) keep "Stable release" with no date, or (b) add the publish date now that `codemod-cli@2.0.0` is tagged. My pick is (b), with the date the npm publish happened.
- **Studio Run CLI `@latest`** (item 1 above): options are (a) switch to `@next` now, (b) wait until `latest` is promoted, or (c) pin `codemod@2.0.0`. My pick is (a): it's a one-line change and keeps Studio users on 2.0.

## To resume

Nothing needs resuming. For follow-ups:

```bash
git clone https://github.com/codemod/codemod && cd codemod   # main has all of it
# Studio fix (codemod-app):
git clone https://github.com/codemod/codemod-app && cd codemod-app
rg -n 'npx codemod@latest' packages/api/src/models/core/ast-grep-studio-session.ts
# CLI hint test:
cargo test -p codemod --bin codemod the_install_hint
```

## Where things live

- Code and docs: codemod/codemod `main` (squash 652c16d of PR #2485). The original commits are listed above.
- This doc: /mnt/project-files/handoff/docs-pass-for-2-0-stable.md, with a copy as HANDOFF.md on branch `claude/project-thread-c41v65` of codemod/codemod.
- Task: "Docs pass for 2.0 stable" in the codemod channel.
- No bundles were needed. /mnt/project-files/docs-stable/ was never created.
