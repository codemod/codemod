# 2.2.2 pending-branch review

Base: `origin/dev/2.2.2-integration` at `398f3576740fd8a01b67c442c18e92f9e3635c87`. Line numbers refer to the reviewed branch tip unless noted. Static review and `git merge --no-commit --no-ff` trials only; no Cargo builds or tests. The only trial that opened a merge was aborted.

## `origin/dev/2.2.2-ai-dx` — `785ed2732f0f2cf1a6ae3b96c6298ffd58a82fb1`

- **High — skill 1.3.0's fallback command cannot scaffold on this branch.** The command in `skills/codemod/SKILL.md:26` (and the packaged copy) omits `--description`, `--author`, and `--license`; `crates/cli/src/commands/init.rs:378–391` rejects the invocation before creating any files. The new no-registry-match flow and slash command both rely on this example (`skills/codemod/SKILL.md:65`, `skills/codemod/commands/codemod.md:11`). Land the init defaults first and exercise the exact documented command, or fix the examples before shipping 1.3.0.
- **Med — the hook can overwrite a project-owned `.gitignore` without consent.** `crates/cli/src/commands/harness_adapter.rs:962–976` replaces any non-identical content with a two-line file. Preserve existing rules and add only the stamp entry. Also report the new file: the code writes it without adding it to `tracked_paths` or `updated_paths` (lines 877–898), so a hook upgrade can make an unreported untracked file. An already tracked stamp still gets modified because Git ignores only untracked files. Qualify the changelog claim “no longer leaves changes in git” (`CHANGELOG.md:23`), and test upgrade with an existing ignore file and a tracked stamp. The new test at line 6244 covers clean setup and repeat setup, not migration.
- **Med — a credential-bearing registry URL can reach retry logs and the final error.** The new search retry path calls the shared redactor at `crates/core/src/registry.rs:321–344`, which strips query/fragment but retains URL userinfo (line 247). Search also retains the pre-existing raw registry URL debug line at `crates/cli/src/suitability.rs:174` and raw error-body output at line 216. No direct bearer-header logging found. Strip userinfo as well as query/fragment and cover a failed search against a custom registry to prove the URL secret never appears; treat response bodies as untrusted diagnostic text.
- **Low — search's quoted whitespace behavior changed without a changelog note.** `crates/cli/src/commands/search.rs:105–113` trims each argument and drops empty strings; previously a single quoted value was sent as-is. Preserve the bytes of a single positional argument if exact quoted queries are part of the contract, or document the normalization. Add a test for option flags between query words; the existing tests only put flags before or after the words (line 272).
- **Low — retry test gaps and a flaky fixture.** `crates/cli/src/suitability.rs:397–401` assumes one TCP read contains the request line; TCP does not guarantee that. Read through the header terminator. The new search tests cover 503→200 and refused connection (lines 423–453), not a stalled response hitting the timeout, a 4xx terminating the loop, or query and authorization surviving the retry. The changelog has the main search and hook changes, but should say 10 s connect / 30 s request **per attempt**: with four attempts, the latter can add up to about 123.5 s.
- **Low — Windows verification gap.** The new relative paths use slash-delimited components and reconstruct with `Path::join` (`crates/cli/src/commands/harness_adapter.rs:2624–2644`); the legacy absolute-path test is Unix-only. Add coverage for Windows drive and UNC paths. The hook still uses `check-updates.sh`, a POSIX runner, and `$CLAUDE_PROJECT_DIR` (lines 68, 1291–1314, 1360–1363), inherited from integration. Don't claim it works with native PowerShell/CMD-only installs without checking the harness launcher.

**Merge trial:** clean against integration; aborted. Both changelogs already cover the three headline changes.

## `origin/dev/2.2.2-review-fixes-retry` (T-679) — not pushed

No exact remote ref; no branch findings or merge test. Don't substitute `origin/dev/2.2.2-review-fixes` (a distinct agent-config branch) or `origin/dev/2.2.2-tear2-retry` (already merged by `bc7ccfeae`).

**Retry reconciliation:** On the inspected refs, integration already contains the private `get_with_retry` loop for package info/downloads (`crates/core/src/registry.rs:294` on ai-dx). Ai-dx adds only `get_registry_with_retry` at line 333: a search-facing wrapper that turns the same helper's result into status/body or a redacted error. It does not add a second loop. Once T-679 is pushed, drop any replay of the package-download retry patch, keep one core loop, and accept only net-new fixes/tests and one public wrapper. Preserve search's per-attempt timeouts, rebuilt query/auth, final status/body and sanitized errors. Don't merge the missing branch sight unseen.

## `dev/2.2.2-init-e2e` — local WIP at `398f3576740fd8a01b67c442c18e92f9e3635c87`

No pushed ref. Local committed tip is exactly integration; merge trial reported already up to date. Nothing to review or clear yet. For the real diff, verify the exact skill 1.3.0 scaffold command, explicit metadata overrides, interactive behavior, and `--skip-install` with no package-manager executable on PATH. Check Windows package-manager launch and require a changelog line for each public change.

## `dev/2.2.2-cli-diag-fixes` — local WIP at `398f3576740fd8a01b67c442c18e92f9e3635c87`

No pushed ref. Local committed tip is exactly integration; merge trial reported already up to date. No diff to assess for correctness, changelog, tests, path/quoting or secrets. Recheck with ai-dx for overlap in registry diagnostics and changelogs once pushed.

## `dev/2.2.2-metrics-compat` — local WIP at `398f3576740fd8a01b67c442c18e92f9e3635c87`

No pushed ref. Local committed tip is exactly integration; merge trial reported already up to date. No diff to assess for correctness, changelog, tests, path/quoting or secrets. Recheck the legacy metrics output contract and fixtures when the real commits arrive.

## Recommended merge order

1. Keep integration's existing registry retry. Inspect T-679 if it arrives; land only genuinely new changes, with one retry implementation, before ai-dx if they affect the same helper.
2. Land reviewed init defaults before ai-dx's skill update, or correct the skill's command independently. Fix the destructive ignore-file write and sanitize the new search retry diagnostic path before merging ai-dx.
3. Review and trial-merge diagnostics and metrics once their refs actually contain changes; if independent, either order is fine. No meaningful pairwise conflicts can be cleared from the present three zero-diff WIP tips and the missing T-679 ref. Rerun trials on the latest integration before merging.
