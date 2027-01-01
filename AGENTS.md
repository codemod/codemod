# Agent Rules

This repository is the Codemod monorepo: a Rust CLI and workflow engine, a JavaScript/TypeScript
JSSG sandbox, shared TypeScript packages, semantic-analysis providers, and Mintlify docs.

## Repo Map

- `crates/cli`: Rust `codemod` binary, command handlers, templates, auth, publishing, workflow
  commands, and report server.
- `crates/workflow`: the code-first workflow engine (`workflow.ts`): build, runtime, tasks, and
  the workflow.yaml compatibility translator.
- `crates/core`, `crates/models`, `crates/state`, `crates/runners`: services the engine and CLI
  use (registry, JSSG runner, git, diffs, reports), workflow.yaml schemas, run storage adapters,
  and the shell runner.
- `crates/codemod-sandbox`: Rust and TypeScript JavaScript sandbox used by JSSG, ast-grep
  integration, WASM/native packaging, and runtime module shims.
- `crates/language-*`, `crates/semantic-factory`, `crates/tree-sitter-loader`: semantic providers,
  provider factory, and parser loading.
- `crates/cli/npm/types`: the public type declarations (the `codemod/*` modules, also importable as `codemod:*`, and languages), shipped
  in the `codemod` npm package; `packages/jssg-types` mirrors them for existing users.
- `crates/cli/npm/testing`: `codemod/testing`, helpers for testing workflows from a test file
  (`codemod init` scaffolds `tests/workflow.test.ts` with `node:test`). TypeScript workflows run in
  the test process on the Node.js host; with `host: "quickjs"` (and for YAML) they run the CLI's
  hidden `workflow harness` command (`crates/cli/src/workflow_test.rs`).
- `crates/agents`: coding-agent adapters (Claude Code, Codex, Cursor, Gemini, OpenCode, ...): how to
  launch each headlessly, normalize its streamed output into `AgentEvent`s, and detect running
  inside one. Used by `agent(...)` workflow steps and the report server's feedback drafts. Recorded
  output for the parsers lives in `crates/agents/tests/fixtures`; `tests/live.rs` runs installed
  agents when `CODEMOD_AGENTS_LIVE` is set.
- `crates/node`: the native addon (`codemod.node`, napi) behind the Node.js/Bun host: hosted runs
  over `codemod_workflow::HostedRun` and the `codemod/ast-grep` API. Its JavaScript side is
  `crates/cli/npm/src` (`codemod/host`, the Node.js `codemod/*` modules, `codemod/testing`,
  `codemod/register` for the older `codemod:*` spelling, `codemod/vite`).
- Runtime JavaScript is written in TypeScript that only needs its types removed (no enums,
  namespaces or parameter properties). The engine's own files are `crates/workflow/src/js/*.ts`:
  the engine strips their types when it loads them (`crates/workflow/src/js.rs`), so `cargo build`
  needs no Node.js. The npm package's are `crates/cli/npm/src/**/*.mts`, built by
  `pnpm --filter codemod build` (tsc) into `runtime/`, `testing/`, `register.*` and `vite.*`,
  which are not committed. The orchestrator (`crates/workflow/src/js/orchestrator.ts`) is shared
  by both hosts: the npm build copies it in, and the host checks the addon was built from the
  same one. After changing it, rebuild both (`cargo build -p codemod-node` and
  `pnpm --filter codemod build`).
- `packages/jssg-utils`, `packages/tsconfig`: public TypeScript utilities and shared TS config
  for codemod authors.
- `docs`: Mintlify docs.
- `scripts`: repository maintenance checks used by CI.

## Area Rules

- Read the nearest nested `AGENTS.md` before changing files in an area. Nested rules are intentionally
  narrow and override this file for their subtree.
- Keep changes scoped to the touched domain. Do not mix CLI, engine, docs, package, and semantic
  provider refactors unless the request requires it.
- Do not edit generated outputs unless the request is specifically about generated artifacts:
  `dist/`, `target/`, `crates/cli/npm/runtime/`, `crates/cli/npm/testing/`,
  `crates/codemod-sandbox/js/factory.js`,
  `crates/codemod-sandbox/sandbox.wasm`, tree-sitter WASM files, or
  package manager generated folders.
- When a Rust change affects exported workflow models or schemas, run `cargo xtask schema` and check
  for resulting committed schema changes.
- TypeScript and JavaScript formatting/linting are handled by `oxfmt` and `oxlint` from the repo root.
  Rust formatting/linting uses `cargo fmt` and `cargo clippy --tests --no-deps -- -D warnings`.
- Prefer targeted validation first, then broader validation when the change crosses crate or package
  boundaries.

## Docs gate (end of every user-facing change)

Before claiming feature or bugfix work done, classify impact and update docs. Load
`.agents/skills/codemod-docs/SKILL.md` when editing Mintlify or deciding the docs corpus.
See also `docs/AGENTS.md`.

| If the change affects… | Update in this repo | Also required |
|------------------------|---------------------|---------------|
| Human-facing CLI, JSSG, workflows, registry, or enterprise product behavior/concepts | Matching pages under `docs/` (+ `docs/docs.json` if nav changes) | — |
| Wish / in-app agent SDK, chat tools, or agent operating policy | — (skill-docs live in `codemod-app`) | **Heads-up the user** to update `codemod-app` → `packages/modern-ai/src/global-chat/skill-docs/` |
| Both | Mintlify here | Heads-up for Wish skill-docs in `codemod-app` |
| Neither (internal refactors, tests-only, no user/Wish surface) | Skip docs | Say so briefly |

### Cross-repo heads-up (required when Wish skill-docs may need changes)

Agents in this workspace usually cannot edit `codemod-app`. When Wish skill-docs may need an
update, **do not silently skip**. End the response with an explicit heads-up, for example:

> **Docs follow-up (`codemod-app` repo):** This change affects Wish / in-app agent contracts.
> Please update skill-docs under `packages/modern-ai/src/global-chat/skill-docs/` (and
> `skillRegistry` if needed). Open the `codemod-app` workspace (or ask me there) to apply the
> `wish-skill-docs` skill.

Never put Wish SDK method dumps, `load_skill` / `execute` contracts, or agent consent policy into
Mintlify beyond a short human Wish overview.

## CLI releases

Publish the CLI by running the **Run: Release CLI** workflow with the new version; see
[`RELEASING.md`](RELEASING.md). **Auto: publish other npm packages** is Changesets.

Release CLI writes the changelog entry from PR titles (`feat`, `fix`, `perf` under
`crates/`), so write them for CLI users. `CHANGELOG.md` only links
to the published docs changelog; don't add release entries by hand.

## CI workflows

- Workflow names start with how they are used: **Run:** a person starts it, **Test:** an automatic
  check, **Auto:** automatic upkeep such as caches and publishing. Some **Test:** and **Auto:** workflows
  also have a **Run workflow** button, for re-running them by hand.
- **Test: CI** runs each job only when its path filter in `.github/workflows/ci.yml` matches. If a job starts
  reading a new file, add that file to its filter.
- `.github/scripts/*` tests run in its **CI Scripts** job. Editing those scripts doesn't start the Rust
  jobs, except for the ones that choose and run the affected Rust packages.
- Deleting or renaming a workflow file leaves its old entry Active on GitHub. Disable the entry with
  `gh workflow disable`, unless another branch still has the file.

## Standard Validation

- Rust formatting: `cargo fmt --check`
- Rust lint: `cargo clippy --tests --no-deps -- -D warnings`
- Rust tests: `cargo test` or `cargo test -p <crate>`
- Repo health (one crossterm in `codemod`, no `codemod@latest` in docs and messages): `cargo run -p codemod -- workflow run -w .codemod/workflows/health.ts --target . --no-interactive` (CI: **Test: repo health**, `.github/workflows/maintenance.yml`)
- Runtime TypeScript (engine and npm package) and public types: `pnpm --filter codemod typecheck`
- npm package tests, on both hosts (build `codemod` and `codemod-node` first):
  `pnpm --filter codemod test`
- TypeScript/JavaScript lint: `pnpm lint`
- TypeScript/JavaScript format: `pnpm format`
- JSSG utils tests: `pnpm --filter @jssg/utils test`

## Output Discipline

- Only the CLI package may write user-facing output to the terminal. All other crates and packages
  must return structured data, errors, events, reports, or logs for `crates/cli` to route.
- Do not call `println!`, `eprintln!`, `console.log`, `console.error`, or write directly to
  stdout/stderr from engine, sandbox, semantic-provider, package, or utility code.
- Direct terminal writes outside the CLI can leak to stdout while the TUI is shown and can bypass the
  JSONL formatter. Treat that as a correctness bug, not just noisy output.
- TUI/quiet mode owns the terminal. While `WorkflowOutputSettings.quiet` is true, route workflow
  logs, agent output, prompts, spinners, and progress through workflow/TUI events and task logs.
- Non-quiet text runs may print only through CLI-owned output paths.

## Repo-Local Skills

Use these skills when the task matches the area:

- `.agents/skills/codemod-rust-workspace/SKILL.md`: Rust workspace, workflow engine, models,
  state, runners, schema, and CI parity.
- `.agents/skills/codemod-cli-tui/SKILL.md`: CLI commands, TUI, terminal output, templates, auth,
  package publishing, and npm wrapper behavior.
- `.agents/skills/codemod-jssg-sandbox/SKILL.md`: JSSG sandbox, ast-grep bindings, QuickJS/WASM,
  runtime modules, JSSG TypeScript packages, and codemod author APIs.
- `.agents/skills/codemod-semantic-providers/SKILL.md`: semantic analysis providers, language
  factory, tree-sitter loader, goto-definition/reference behavior, and provider tests.
- `.agents/skills/codemod-docs/SKILL.md`: Mintlify documentation, docs navigation, end-of-dev docs
  gate, and cross-repo heads-up when Wish skill-docs in `codemod-app` also need updates. Human
  product docs only for in-repo edits (see `docs/AGENTS.md`).
