# codemod MCP v2: prototype

A local MCP server, in three profiles (`CODEMOD_MCP_PROFILE`: `codefirst`, `lookup`, `bench`; see
[PROFILES.md](./PROFILES.md)). Every profile has:

- **`api_docs({ query })`** (was `search`): the Codemod API reference. Searches the 2.1 type
  declarations (`crates/cli/npm/types/modules/*.d.ts`), the `repo.*` helpers, `docs/community/**`
  and the cookbook (`docs/cookbook/`: 25 recipes and worked examples per API). It does not search
  the codebase: a code question gets a pointer and a ready-to-run `forEachFile` snippet.
- **`execute({ code, target, apply?, sandbox?, allow?, approve?, resume? })`**: runs the agent's
  code as the body of a workflow's `main` in the 2.1 workflow runtime (`codemod workflow run`).
  It returns `output`, logs, notices, errors and the diff, one per file. Three modes:
  - **Dry run** (the default): nothing is written.
  - **Sandbox**: changes go to a throwaway copy, and commands run there.
  - **Apply**: writes to the target.
- **`definition`, `references`, `callers`, `grep`, `outline`** (`lookup` and `bench` only): plain-argument
  lookups with compact `path:line: text` answers, each ending with the same query for `execute`.

The aim is for this server to replace an agent's built-in file and shell tools for **coding work
in a repository**: reading and searching code, navigating symbols, editing source and config,
running the repo's tests and scripts, and checking the diff. General shell use, system work and
files outside a repo are out of scope; the built-in tools stay for those.

`execute_cloud` (same runtime and APIs, run in Codemod's cloud over its index) is not built. Its
seam is in `src/server.mjs`: the tool is registered only when a signed-in session exists.
[INVENTORY.md](./INVENTORY.md) maps every tool of the legacy MCP and the current remote MCP onto
`search` (now `api_docs`), `execute` or `execute_cloud`.

## Where it lives and why

`mcp/` at the repo root is a standalone npm package. It is not in the pnpm workspace, so it adds
no lockfile churn, and it is not shipped in the published `codemod` package. It needs only the
official MCP SDK and a 2.1 `codemod` binary. Once the design settles, it belongs either in the
CLI as `codemod mcp`, replacing `crates/mcp` (Rust, `rmcp`, with a warm engine in-process; see the
open questions), or as a `codemod/mcp` entry in `crates/cli/npm` if it stays a Node wrapper.

## Run it

```bash
cd mcp && npm install            # node_modules and the lockfile are git-ignored
CODEMOD_CLI=/path/to/codemod-2.1 node src/server.mjs        # stdio MCP server
```

| Env | Meaning |
| --- | --- |
| `CODEMOD_CLI` | The `codemod` binary (2.1 or later). Default: `codemod` on `PATH`. |
| `CODEMOD_MCP_STATE_DIR` | Generated workflows and the run store for apply runs. Default: `<tmpdir>/codemod-mcp`. |
| `CODEMOD_MCP_REPO` | The codemod checkout whose types, docs and cookbook `api_docs` and the instructions use. Default: this repo. |
| `CODEMOD_MCP_PROFILE` | `codefirst` (default), `lookup` or `bench`. |
| `CODEMOD_MCP_TARGET` | Default `target` for calls that give none. Default: the server's working directory. |

As an MCP server entry: `{ "command": "node", "args": ["<repo>/mcp/src/server.mjs"], "env": { "CODEMOD_CLI": "…" } }`.

Test (an SDK client over stdio; every target is a scratch git repo it creates):

```bash
CODEMOD_CLI=/path/to/codemod-2.1 node test/client.mjs [--mid <scratch git repo>]
# the trackActivity rename, one call per step, on a scratch copy of codemod-app
CODEMOD_CLI=/path/to/codemod-2.1 node test/smoke-rename.mjs <scratch codemod-app> --new
```

## Instructions

The server's `instructions` (put in the agent's system prompt) are built at start-up from
`src/instructions/frame.md`, the profile's section (`codefirst.md`, `lookup.md`, `bench.md`) and
recipes 1, 5, 8, 11, 19, 22 and 23 of `docs/cookbook/`, about 2,500 words:
- when to use `execute` (a rule of thumb) and how to call it;
- a `forEachFile` search (text plus a structural match) as the first example;
- the `repo.*` helpers (`codefirst`) or the lookup tools (`lookup`, `bench`);
- the recipes, an API orientation and gotchas.

`test/client.mjs` runs the first example and checks the shape for every profile.

## `execute`

```ts
execute({
  code: string,            // body of main(ctx), or a whole workflow.ts with `export default`
  target: string,          // absolute path of the repo to run on
  apply?: boolean,         // default false: dry run, nothing written, diff returned
  sandbox?: boolean,       // apply to a throwaway copy and run commands there; target untouched
  keepSandbox?: boolean,   // keep the copy and return its path
  allow?: ("shell" | "network" | "ai")[],   // default none
  approve?: true | string[],                // answers approval() questions, e.g. ["approval:1"]
  resume?: string,         // run id of a saved apply run paused at an approval
  emitWorkflow?: boolean,  // also return the generated workflow.ts
  timeoutSeconds?: number, // default 900
})
// → { status: "succeeded" | "failed" | "pending" | "refused" | "error" | "timeout",
//     dry_run, sandbox?, applied, run_id, output, error, diff: { files, text } | null,
//     logs?, notices?, pending?: { question, message, how_to_continue },
//     refused?: { question, capability, what, fix }, timing_ms }
```

**Bindings.** Code can use these namespaces without imports, and they stay bound when the code has
its own imports.
- The server rewrites them to named imports (see "Where the runtime had to be bent"), so the
  generated file is a plain `workflow.ts`.
- Bare names of those modules (`step`, `forEachFile`, `parse`, `symbols`, `commitChanges`, …) are
  imported when the code uses them without importing or declaring them. A few names too generic
  to guess are skipped: `number`, `list`, `code`, `replace`, `remove`, `join`, …
- Imports are merged and deduped; `codemod:x` and `codemod/x` count as one module.

| Namespace | Module | e.g. |
| --- | --- | --- |
| `workflow` | `codemod/workflow` | `workflow.step`, `workflow.forEachFile`, `workflow.shell`, `workflow.approval`, `workflow.commitChanges` |
| `semantic` | `codemod/semantic` | `semantic.symbols`, `semantic.callGraph`, `semantic.dataflow` |
| `astGrep` | `codemod/ast-grep` | `astGrep.parse`, `astGrep.astGrep` |
| `astEdit` | `codemod/ast-edit` | `astEdit.replace`, `astEdit.code`, `astEdit.ensureImport` |
| `files` | `codemod/files` | `files.files` (also `files.read(...)` for short), `files.createFile` |
| `deps` | `codemod/deps` | `deps.dependencies` |
| `ai` | `codemod/ai` | `ai.ask`, `ai.agent` |
| `git` | `codemod/git` | `git.branch`, `git.commit` |
| `repo` | prototype helpers, inlined | `repo.read`, `repo.list`, `repo.grep`, `repo.astSearch`, `repo.defs`, `repo.edit`, `repo.write`, `repo.move`, `repo.remove`, `repo.sh`, `repo.git.status`, `repo.git.diff` |

`repo.list`, `repo.grep`, `repo.astSearch` and `repo.defs` skip git-ignored paths. On every call
that uses them, the server passes in the target's ignored paths (`git ls-files -o -i --directory`,
cached for 15 s) as exclude globs. 2.1's explicit globs walk `node_modules` and other ignored
directories (see the runtime findings below).

**Sandbox** (`sandbox: true`): the run applies to a copy of the target, runs commands there, and
returns the diff and the command results. The copy is deleted after the call unless `keepSandbox`
is set. It lives in `<state dir>/sandboxes/<id>/tree`, not inside the target, for two reasons:
- A copy inside the target would be walked by the target's own tools (tsc, vitest, linters,
  watchers), and not all of them read `.gitignore`.
- It would need an ignore entry the user didn't write.

The state dir is under tmpdir, on the same APFS volume as the user's checkouts, so files are
cloned copy-on-write. What goes in the copy:
- **Copied:** every file git doesn't ignore, as it is on disk (dirty or not); ignored files
  (`.env`, generated files) and small ignored directories; and `.git`. For a linked worktree, its
  per-worktree git dir is copied, and objects and refs stay shared and are only read. Git
  commands in the copy never touch the target's index.
- **Linked:** ignored `node_modules` and `.pnpm-store` directories are symlinks to the target's.
  Cloning codemod-app's 270k `node_modules` files took 52 s. A command that writes into
  `node_modules` writes into the real one, so sandbox runs turn off pnpm's pre-run install check
  (`verifyDepsBeforeRun`) and set pnpm to offline. Without that, `pnpm exec` tried to reinstall
  through the links: 43 s, and it failed.
- **Left out:** build caches (`.next`, `.turbo`, `.cache`, `.swc`, `target`, `coverage`).
- **Not a git repo:** the whole directory is cloned.

Creating a sandbox takes 0.09 s on the fixture and 1.7–1.9 s on codemod-app (5,156 files plus a
5,540-file `.git`).

**Commands.** `repo.sh(command, { timeout, cwd, env, tail, check })`:
- Returns `{ exitCode, stdout, stderr }` and keeps the last `tail` characters of each (default
  6000; `truncated: true` when it cut).
- Stops the command at `timeout` (default `10m`).
- Commands get the server's environment: PATH and HOME are passed through, and HOME is isolated
  only when the server's own environment is (as in the tests).
- A run's logs keep their start and their end, so a test summary isn't cut off.

**Git.** `repo.git.status()` and `repo.git.diff({ paths, stat, cached })` need no `allow`:
- In a dry run they return the repository on disk, taken just before the run; the run's own
  changes are in `diff`.
- In sandbox and apply runs they run as shell steps, and the server approves only these exact
  read-only commands: `git status --porcelain=v1 --branch` and
  `git --no-pager diff --no-color --no-ext-diff [--cached] [--stat] [-- safe paths]`.

Normal imports work too (`import { symbols } from "codemod/semantic"`) and are hoisted. A name the
code imports itself shadows the namespace of the same name.

**Safety.**

- Every run is a dry run unless `apply: true`.
- The run goes through `--control stdio`, so each side effect arrives as a question, and the
  server answers it from the call's arguments:
  - `shell:*` is approved only with `allow: ["shell"]`, `http:*` only with `"network"`, and
    `agent*` only with `"ai"`. `"ai"` also passes `--allow-ai` for `ask()`.
  - Anything else (capabilities, pull requests) is rejected.
  - A rejected question ends the run with `status: "refused"` and says what to pass.
- An `approval()` returns `status: "pending"`, never hangs:
  - In a dry run, the run is cancelled (it is not saved) and the result says to re-run with
    `approve: ["approval:1"]`.
  - In an apply run, the run is left `awaiting-approval` in the run store, and the result says to
    call `execute({ resume: run_id, approve: [...] })`. Finished steps are not redone.
- `apply: true` approves the CLI's uncommitted-changes question: an agent works in a dirty tree,
  and `apply` is its explicit request to write there. A sandbox approves it for its copy.
- `sandbox` and `apply` can't be combined. Shell in a sandbox still needs `allow: ["shell"]`.

**Large results.** OpenCode shows at most 2,000 lines or 50 KiB of a Code Mode result (it moves
the rest to a file the agent has to read separately); the server used to cut `output` at 20k
characters mid-JSON itself. Now every response stays under 20,000 characters and 600 lines, and
nothing is cut mid-structure. When a result is bigger (`src/results.mjs`):

```ts
{
  status, dry_run, applied, run_id, error, notices,          // as before
  output,   // small fields whole; big arrays keep their first whole items, big strings their first chars
  diff: { totals: { files, additions, deletions, chars }, files: [/* stat of the first files */], text /* whole diffs of the first files */ },
  logs,     // first and last lines, "… [N lines omitted]" between
  resultId: "1a2b3c4d",
  truncated: {
    budget_chars: 20000,
    output: [{ path: ["rows"], unit: "items", total: 5000, shown: 97 }, { path: ["blob"], unit: "chars", total: 40000, shown: 6769 }],
    diff: { files_total: 150, stat_shown: 48, diffs_shown: 1, chars_total: 523400, chars_shown: 3388 },
    logs: { lines_total, head, tail },
    full_result: "<state dir>/results/1a2b3c4d.json",
    how_to_page: "execute({ resultId, part: \"diff\" | \"output\" | \"logs\", offset }) …",
  },
}
```

`execute({ resultId, part, path?, offset?, limit?, charOffset? })` pages through the saved result
without running anything. Each page carries `next` (the arguments for the following page, or
`null`):

- `part: "diff"`: whole file diffs from `offset`. A single diff over the budget comes in pieces,
  using `charOffset`.
- `part: "output"`: the value at `path`. Arrays page by item, objects by key, strings by
  character.
- `part: "logs"`: lines.

`search` results are trimmed to the same budget.

**Diffs.** Each changed file gets one whole-run diff, in every mode.
- Dry runs use 2.1's `run_diff` events.
- Apply and sandbox runs only get per-step `step_diff` events, so the server rebuilds each file's
  original by undoing its step diffs from the final contents, last first. It then diffs original
  against final with `git diff --no-index` (`src/rundiff.mjs`).
- If a diff doesn't undo cleanly, the server falls back to the per-step diffs, labelled.

## Example agent session

These are taken from `test/client.mjs`, and every call passes.

```text
→ api_docs { query: "find all callers of a function" }
← semantic.callGraph, semantic.dataflow, … + docs/community/jssg/dataflow.mdx#who-calls-this-callgraph-lang-callers-

→ execute { target, code:
    const sites = await workflow.step("callers of helper", () => {
      const root = astGrep.parse({ path: "src/b.ts", text: files.read("src/b.ts") }).root();
      const name = root.find("function helper($$$) { $$$ }")?.field("name");
      return (semantic.callGraph("typescript").callers.get(name) ?? []).map((e) => ({
        caller: e.node.field("name")?.text(), line: e.site.range().start.line + 1, call: e.site.text() }));
    });
    return sites; }
← succeeded [{caller:"main",line:4,call:"helper(1)"}, {caller:"main",line:4,call:"helper(2)"}, {caller:"other",line:6,call:"helper(3)"}]   (≈300 ms)

→ execute { target, code: return await repo.read("src/b.ts", { offset: 5, limit: 3 }) }
← "5: export function other() {\n6:   return helper(3);\n7: }"

→ execute { target, code: return { text: await repo.grep("helper("), ast: await repo.astSearch("helper($N)", { language: "typescript" }) } }
← { text: { matches: [{ path: "src/a.ts", line: 4, … }, …] }, ast: { matches: [{ path: "src/a.ts", line: 4, text: "helper(1)" }, …] } }

→ execute { target, apply: true, allow: ["shell"], code: return await repo.sh("npm test --silent") }
← { stdout: "", stderr: "expected retries 5, got 3\n", exitCode: 1 }

→ execute { target, code: return await repo.edit("config.json", '"retries": 3', '"retries": 5') }
← dry run, diff: -  "retries": 3 / +  "retries": 5

→ execute { target, apply: true, allow: ["shell"], code:
    await repo.edit("config.json", '"retries": 3', '"retries": 5');
    await repo.write("CHANGELOG.md", "- retries: 5\n");
    const test = await repo.sh("npm test --silent");
    const status = await repo.sh("git status --short");
    return { test: test.stdout.trim(), status: status.stdout.trim().split("\n") }; }
← { test: "1 test passed", status: ["M README.md", " M config.json", "?? CHANGELOG.md"] }

→ execute { target, apply: true, code: return await workflow.step(workflow.shell("touch pwned")) }
← refused { question: "shell:0", capability: "shell", fix: "re-run with allow: [\"shell\"]" }   (the file is not created)

→ execute { target, code: …; await workflow.step(workflow.approval("Rename helper across the repo?")); … }
← pending { question: "approval:1", how_to_continue: "nothing was written; re-run the same code with approve: [\"approval:1\"]" }
```

## Built-in tool → `execute` (coding work)

| Built-in | `execute` equivalent | Status |
| --- | --- | --- |
| **Read** (a file, a line range) | `repo.read(path, { offset, limit })` | Works (helper). Needs a runtime API to ship (`files.read` with a range, usable without wrapping in `step`). |
| **Glob** | `repo.list("src/**/*.ts")` | Works (helper), skipping git-ignored paths. Lists text files only (it walks with `forEachFile`): raw `files.list` walks `node_modules`. Needs API: an ignore-aware `files.list`. |
| **Grep** (text, regex) | `repo.grep(pattern, { regex, glob, ignoreCase })` | Works (helper), skipping ignored paths: 0.43–0.53 s on codemod-app (was 10.8–12.9 s). Needs an engine-side grep API for big repos (`containing` prefilters plain text only). |
| **Grep** (AST pattern) | `repo.astSearch("useState($A)", { language? })` | Works. Without `language` it tries typescript, tsx and javascript, each on its own files. Says why when nothing matches. |
| **Go to definition by name** | `repo.defs("trackActivity")` | Works (helper, kind-based rule, no pattern to get wrong). 0.28–0.37 s on codemod-app. |
| **Symbol navigation** (no built-in equivalent) | `semantic.symbols(lang).definition/references`, `semantic.callGraph(lang).callers` | Works, inside a step. Node-based: you need the name node (`parse` + `find`, or a pattern without `export`). |
| **Edit** (exact string replace, any file type) | `repo.edit(path, old, new, { replaceAll })` | Works (helper). Needs a runtime API: there is no plain-text edit in 2.1. AST edits (`astEdit`, `commitChanges`) work for code. |
| **Write** (create / overwrite) | `repo.write(path, text)` | Works (helper). Needs API: overwrite takes `forEachFile`, because `commitChanges([deleteFile(p), createFile(p, …)])` is rejected. |
| **Move / delete** | `repo.move`, `repo.remove` | Works. |
| **Bash: tests, scripts, lint** | `repo.sh("pnpm vitest run …", { timeout })` with `sandbox: true` (test before writing) or `apply: true`, plus `allow: ["shell"]` | Works. Sandbox mode is in the MCP, not the runtime: a 2.1 run can't apply to a copy itself. |
| **Bash: git status / diff** | `repo.git.status()`, `repo.git.diff({ stat, paths, cached })` | Works without the shell grant. Needs API: `codemod/git` has only `branch`/`commit`/`pullRequest`. |
| **Several of the above at once** | one `execute` with many awaits | Works, and this is where `execute` beats single-shot tools. Read + edit + test + status took one call (0.9 s); rename + lint + leftover grep + status in a sandbox on codemod-app took one call (3.8 s). |

### Gaps that still block replacing the built-in tools for coding

1. **Latency per call.** Every call spends about 0.2 s starting the CLI and building the
   workflow; the steps themselves take a few ms. A sandbox adds 1.7–1.9 s on codemod-app. A warm
   engine would fix the first (numbers below). A sandbox kept between calls, refreshed instead
   of rebuilt, would fix the second.
2. **The helpers are not runtime APIs.** `repo.*` exists only inside `execute`, so this code
   doesn't run unchanged in a real `workflow.ts`. The runtime needs:
   - `files.read` with ranges, callable outside a step;
   - a text edit;
   - an ignore-aware `files.list`;
   - read-only `git.status`/`git.diff`.
3. **Ignored files in the runtime.** `files.list` and explicit `forEachFile`/`astGrep` globs walk
   git-ignored directories (`node_modules`, `.turbo`). The server works around it per call.
4. **No state between calls.** Each call is a new run. Values (a parsed index, a list of nodes)
   can't be kept between calls, except as JSON the agent passes back in its code.
5. **Sandbox fidelity.** `node_modules` is shared through symlinks. A test that writes into
   `node_modules` (a cache) writes into the real one, and cross-package imports resolve through
   the links into the *target's* sibling packages (pnpm workspace links are relative to the real
   path), so an edit in package A isn't seen by package B's tests in the sandbox. A mode that
   clones `node_modules` too is exact but slow (52 s on codemod-app).

## Runtime findings (2.1 @ 78bdb916)

**`export function f(...)` patterns match the export statement.** This is what broke the A/B
rename. `export function trackActivity($$$) { $$$ }` matches codemod-app's `activity-tracker.ts`
through every API (`find`, `findAll`, `astGrep` rules, ts and tsx). The node it returns is the
`export_statement`, whose `.field("name")` is `null`. Passing that to
`symbols(...).references.get(name)` throws "expected an SgNode", and a guarded `?.` silently
finds nothing. Leave `export` out (`function trackActivity($$$) { $$$ }` matches exported
functions too), or take `.field("declaration")`. This is engine behaviour, not a bug: the guide in
`search` and the server instructions now say so, and `repo.defs(name)` avoids patterns
altogether. Two more ways to get zero matches, both documented:
- Parse a `.ts` file as `javascript` (type annotations become errors).
- Call `parse(text)` without a language, which throws.

**Bug: an incomplete pattern throws an error `try`/`catch` can't catch.** Minimal repro (run with
`codemod workflow run -w repro.ts --target <any dir> --dry-run --no-interactive`):

```ts
import { step } from "codemod/workflow";
import { parse } from "codemod/ast-grep";

export default async function main() {
  return await step("incomplete pattern", () => {
    try {
      return parse("typescript", "function f(a) { return 1; }").root().findAll("function f($$$ARGS) $BODY").length;
    } catch (e) {
      return "caught: " + String(e);
    }
  });
}
// Expected: "caught: <an error saying the pattern is not a complete node>"
// Actual:   the step fails with "Exception generated by quickjs: Uninitialized\"uninitialized\""
//           (or "[uninitialized]"); the catch block never runs.
```

**Bug: explicit globs walk git-ignored directories.** On codemod-app, `files.list("**/*")` returns
277,252 paths, 270,914 of them under `node_modules`, and takes 9 s. `forEachFile("**/*", …)` skips
`node_modules` but reads `.turbo/cache` and other ignored directories: 1,602 binary files in one
grep. `forEachFile({ language: "typescript" })` with no `include` respects `.gitignore`, and takes
0.5 s for the same search. The reference docs say `.gitignore` is respected.

**Bug: `commitChanges([deleteFile(p), createFile(p, text)])` is rejected** ("is created and also
created, moved or deleted in the same commit"), although its doc says a new file may exist when
the same commit deletes it.

**Apply runs report per-step diffs only** (`step_diff`), with no `run_diff`. The MCP merges them.

**Semantic references don't include object keys in mocks.** The rename found 26 references in 10
files and missed `trackActivity: vi.fn()` in `entity-html-urls.test.ts` (a `vi.mock` factory's
object key). That's arguably correct, but a rename needs a text grep afterwards; the guide's
rename recipe says so.

### Latency

Fixture and mid-size repo (scratch copy of this repo's TS packages, 190 TS files); ranges come
from several test runs, some with other heavy work on this Mac:

| Call | Time per call |
| --- | --- |
| `codemod workflow run` of a trivial workflow (CLI alone, no MCP) | 0.20–0.21 s |
| `execute` trivial read, fixture | 0.19–0.31 s |
| `execute` trivial read, mid-size repo | 0.19–0.28 s |
| `execute` `semantic.callGraph` callers for 5 functions, mid-size repo | 0.23–0.45 s |
| `execute` sandbox: edit + `npm test` + git status, fixture | 1.0 s (sandbox 0.09 s) |
| `api_docs` | ≤ 0.06 s |

The trackActivity rename on a scratch copy of codemod-app, one call per step, run with
`test/smoke-rename.mjs`. "Before" is the server at f6120822; "after" is this one:

| Call | Before | After |
| --- | --- | --- |
| search "rename a function across files" | 28–64 ms | 29–39 ms |
| `repo.grep("trackActivity")` | 12.1–12.9 s | 0.43–0.53 s |
| `repo.astSearch` of the definition | 0.53–0.86 s | 0.45–0.47 s |
| semantic references (26) | 1.66 s | 1.3–1.9 s |
| rename, dry run (10 files) | 1.33 s | 1.27–1.42 s |
| `repo.defs("trackActivity")` | n/a | 0.28–0.37 s |
| rename in a sandbox + `pnpm exec oxlint` on the 10 files + leftover grep + git status | n/a | 3.8 s (sandbox 1.7–1.9 s; 43.6 s before pnpm's install check was turned off) |

Inside a run, a read step takes 3–6 ms. A warm engine process, kept between calls and holding
the parsed workflow runtime and the semantic index, would make trivial calls ~10–30 ms (an
estimate: step time plus JSON-RPC), and repeated semantic lookups would stop paying for the index
each call (1.3–1.9 s here). That is the difference between replacing Read/Grep and not.

## Where the runtime had to be bent

| Rule in 2.1 | What the prototype does |
| --- | --- |
| `files.*` and semantic lookups in the workflow body are build errors ("use it inside step(() => ...)") | The `repo.*` helpers wrap each read in a step. Agents writing raw APIs get the build error, mapped to their own line (`code:L:C`). |
| `import * as workflow from "codemod/workflow"` is a build error, and `workflow.step(() => …)` through an object fails at run time ("write the function inline") because the build finds callbacks by imported name | The server rewrites `ns.member` to named imports, and imports bare `step`/`forEachFile`/… the code uses. |
| Helpers that call `step()` with a callback must be in the workflow file ("callbacks are only extracted from the workflow file") | The helpers are inlined into the generated file (prefixed `__repo_`), with three constants the server computes: ignored-path globs, dry run or not, and a git snapshot. |
| Explicit globs walk ignored directories | The server passes the target's ignored paths in as exclude globs. |
| No plain-text edit; `commitChanges` rejects delete + create of the same path | `repo.edit`/`repo.write` use `forEachFile` + `file.write(text, { check: false })`. |
| Dry runs skip `shell` | `sandbox: true` runs commands on a copy; `apply: true` on the target. A dry run with a shell step returns a notice. |
| Apply runs stop at a dirty tree (uncommitted-changes question) | `apply: true` approves it, and so does a sandbox for its copy. |
| An `approval()` in a dry run exits 1 without `--control` | `--control stdio` + `stop`/`later` give a clean `pending` result. |
| Apply runs emit per-step diffs only | The server merges them into one diff per file. |

## Prototype-only

- The server is Node and spawns the CLI on every call; there is no warm engine.
- `repo.*` helpers exist only inside `execute`, not as runtime APIs.
- Code is rewritten with regexes: namespace references inside strings get rewritten too, and
  imports are found only at the start of lines.
- `target` is any directory the caller names; there is no allow-list of roots.
- Apply runs are saved under `CODEMOD_MCP_STATE_DIR` and never cleaned up. Generated workflows
  pile up there too.
- `search` uses word scoring with a hand-written synonym list. It knows nothing about registry
  codemods or node types yet.
- Results over 20,000 characters are summarized and saved for paging (see "Large results"); saved results are kept for the last 100 and never expire otherwise. `repo.sh` keeps a 6k tail per stream.
- Sandboxes live under the state dir and are deleted after each call (`keepSandbox` keeps one; nothing cleans those up).
- The server loads its modules once. A running server picks up `repo.ts` edits (it re-reads that file per call) but not
  changes to the other modules: restart it after updating. `repo.ts` falls back when the constants a newer server
  injects are missing.
- The approval/refusal mapping covers the 2.1 question ids it saw (`shell`, `http`, `agent*`,
  `approval`, `uncommitted-changes`). Any other id is rejected.

## Open design questions

1. **Warm engine and warm sandbox between calls.** Options:
   - A long-lived `codemod mcp` process that hosts the runtime in-process: a QuickJS isolate per
     call, with semantic indexes cached per target and invalidated by file mtimes or watching.
   - The Node host (`codemod/host`), which already runs workflows in-process; but it has no
     semantic provider, so it would need the native addon to grow one.
   
   Either way, a call should cost about what its steps cost.
2. **Run ids and resume.**
   - Dry runs are not saved, so a `pending` dry run is "re-run with `approve`", which redoes every
     step.
   - Apply runs resume by id, but the agent must carry the id.
   - Should dry runs be resumable, perhaps as a saved "plan" that `apply` later commits exactly,
     instead of re-running? That would also give "preview, then apply the same diff" without the
     two runs drifting.
3. **Testing before writing.** The prototype's sandbox lives in the MCP: it is a copy plus an
   apply run.
   - Should the runtime own it instead, so `codemod workflow run --sandbox` means the same thing
     everywhere (CI, the CLI, `execute_cloud`)?
   - How exact should it be? Symlinked `node_modules` is fast but shares caches and
     cross-package links with the target; a full clone is exact but slow.
   - Should a passing sandbox run be promotable to the target as-is, instead of re-running with
     `apply`?
4. **Text edits and ranged reads as real APIs.** Is `files.edit(path, old, new)` /
   `files.read(path, { lines })` the right shape, and may they be called outside a step (reads
   recorded like steps)? Otherwise every agent call pays for the step ceremony.
5. **Search corpus.**
   - Add the 2.1 models (workflow.yaml schema), registry codemods (name, description, workflow
     summary, how to run them with `workflow.codemod()`), tree-sitter node types (the legacy
     `get_node_types` data) and the gotchas/troubleshooting text the legacy resources carry.
   - Rank with embeddings or keep it lexical?
6. **The `execute_cloud` seam.**
   - The same code runs against Codemod's index: which modules exist there (`codemod/cloud`:
     repos, grep, insights, campaigns) and which local ones don't (shell)?
   - How is `target` named (a repo id or a selection of repos), and how do approvals map onto
     the remote server's elicitation-based approval?
   - The tool appears after sign-in; does the server watch the CLI's auth state, or does sign-in
     go through `execute` itself?
7. **Capability names.** `allow: ["shell", "network", "ai"]` mirrors the CLI's questions, not its
   `--allow-*` flags (`--allow-fs`, `--allow-child-process`, `--allow-ai`). They should be one
   vocabulary.
8. **Where `target` may point.** Should there be roots the user configures, or should it default
   to the agent's working directory?
