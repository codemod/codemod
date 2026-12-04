# codemod MCP v2: prototype

A local MCP server with two tools:

- **`search({ query })`**: how the agent learns the APIs. Searches the 2.1 type declarations
  (`crates/cli/npm/types/modules/*.d.ts`), the `repo.*` helpers and `docs/community/**`. It
  returns signatures, short docs, docs sections and one example.
- **`execute({ code, target, apply?, allow?, approve?, resume? })`**: runs the agent's code as the
  body of a workflow's `main` in the 2.1 workflow runtime (`codemod workflow run`). It returns
  `output`, logs, notices, errors and the diff.

The aim is for this server to replace an agent's built-in file and shell tools for **coding work
in a repository**: reading and searching code, navigating symbols, editing source and config,
running the repo's tests and scripts, and checking the diff. General shell use, system work and
files outside a repo are out of scope; the built-in tools stay for those.

`execute_cloud` (same runtime and APIs, run in Codemod's cloud over its index) is not built. Its
seam is in `src/server.mjs`: the tool is registered only when a signed-in session exists.
[INVENTORY.md](./INVENTORY.md) maps every tool of the legacy MCP and the current remote MCP onto
`search`, `execute` or `execute_cloud`.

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
| `CODEMOD_MCP_REPO` | The codemod checkout whose types and docs `search` indexes. Default: this repo. |

As an MCP server entry: `{ "command": "node", "args": ["<repo>/mcp/src/server.mjs"], "env": { "CODEMOD_CLI": "…" } }`.

Test (an SDK client over stdio; every target is a scratch git repo it creates):

```bash
CODEMOD_CLI=/path/to/codemod-2.1 node test/client.mjs [--mid <scratch git repo>]
```

## `execute`

```ts
execute({
  code: string,            // body of main(ctx), or a whole workflow.ts with `export default`
  target: string,          // absolute path of the repo to run on
  apply?: boolean,         // default false: dry run, nothing written, diff returned
  allow?: ("shell" | "network" | "ai")[],   // default none
  approve?: true | string[],                // answers approval() questions, e.g. ["approval:1"]
  resume?: string,         // run id of a saved apply run paused at an approval
  emitWorkflow?: boolean,  // also return the generated workflow.ts
  timeoutSeconds?: number, // default 300
})
// → { status: "succeeded" | "failed" | "pending" | "refused" | "error" | "timeout",
//     dry_run, applied, run_id, output, error, diff: { files, text } | null,
//     logs?, notices?, pending?: { question, message, how_to_continue },
//     refused?: { question, capability, what, fix }, timing_ms }
```

**Bindings.** Code can use these namespaces without imports. The server rewrites them to named
imports (see "Where the runtime had to be bent"), so the generated file is a plain `workflow.ts`:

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
| `repo` | prototype helpers, inlined | `repo.read`, `repo.list`, `repo.grep`, `repo.astSearch`, `repo.edit`, `repo.write`, `repo.move`, `repo.remove`, `repo.sh` |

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
  and `apply` is its explicit request to write there.

## Example agent session

These are taken from `test/client.mjs`, and every call passes.

```text
→ search { query: "find all callers of a function" }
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
| **Read** (a file, a line range) | `repo.read(path, { offset, limit })` | Works (helper). Prototype-only: needs to ship as a runtime API (e.g. `files.read` with a range, usable without wrapping in `step`). |
| **Glob** | `repo.list("src/**/*.ts")` (`files.list` in a step) | Works. `.gitignore` is respected; there is no way to include ignored files. |
| **Grep** (text, regex) | `repo.grep(pattern, { regex, glob, ignoreCase })` | Works (helper over `forEachFile`, one JS callback per file; 0.34 s over 190 TS files). Needs an engine-side grep API for big repos (`containing` prefilters plain text only). |
| **Grep** (AST pattern) | `repo.astSearch("useState($A)", { language })`, or `forEachFile(glob, astGrep(rule, { findings: true }))` | Works. Findings come as byte ranges; the helper turns them into lines. |
| **Symbol navigation** (no built-in equivalent) | `semantic.symbols(lang).definition/references`, `semantic.callGraph(lang).callers` | Works, inside a step. The 2.1 API is node-based: getting the node for "the function named X" takes a `parse` + `find`. A `symbols.byName(...)`-style entry point would cut that. |
| **Edit** (exact string replace, any file type) | `repo.edit(path, old, new, { replaceAll })` | Works (helper: `forEachFile` + `file.write(text, { check: false })`). Needs a runtime API: there is no plain-text edit in 2.1. AST edits (`astEdit`, `commitChanges`) work for code. |
| **Write** (create / overwrite) | `repo.write(path, text)`; `files.createFile` + `commitChanges` | Works. Needs API: overwrite takes `forEachFile`, because `commitChanges([deleteFile(p), createFile(p, …)])` is rejected even though its doc says a commit may delete and recreate a file. |
| **Move / delete** | `repo.move`, `repo.remove` (`moveFile`/`deleteFile` + `commitChanges`) | Works. |
| **Bash: tests and scripts** | `repo.sh("pnpm test")` with `apply: true, allow: ["shell"]` | Works, but needs a runtime mode: dry runs skip commands, so running tests forces `apply: true`, and there is no way to test dry-run edits before writing them. |
| **Bash: git status / diff** | `repo.sh("git status --short")` (shell); the run's own diff comes back in every result | Needs API: `codemod/git` has only `branch`/`commit`/`pullRequest` (and only with `--managed-git`). Read-only `git.status()`/`git.diff()` should not need the shell capability. |
| **Several of the above at once** | one `execute` with many awaits | Works, and this is where `execute` beats single-shot tools: read + edit + test + status in one call (0.9 s). |

### Gaps that block replacing the built-in tools for coding

1. **Latency per call.** About 0.2 s of every call is starting the CLI and building the
   workflow; the steps themselves take a few ms. Built-in Read/Grep are much faster. A warm
   engine would fix this (see the numbers below).
2. **Dry-run by default vs running tests.** Commands never run in a dry run. A mode that applies
   the run's changes to a throwaway copy (a git worktree or an overlay of the target) and runs the
   commands there would let an agent test an edit before writing it, which the agent's own loop
   needs.
3. **No plain-text edit API, and reads only inside steps.** Both are bridged by inlined helpers.
   They should become runtime APIs (`files.edit`, `files.read` with ranges) so the same code works
   in a real `workflow.ts`. Today the `repo.*` helpers exist only inside `execute`.
4. **No git read APIs.** Status and diff go through the shell capability.
5. **Apply runs return per-step diffs.** 2.1 emits `run_diff` (the whole run) only for dry runs;
   apply runs emit `step_diff` per step, so a file changed by two steps appears twice.
6. **No state between calls.** Each call is a new run. Values (a parsed index, a list of nodes)
   cannot be kept between calls, except as JSON the agent passes back in its code.

### Latency (this Mac, under other load)

| Call | Time per call |
| --- | --- |
| `codemod workflow run` of a trivial workflow (CLI alone, no MCP) | 0.20–0.21 s |
| `execute` trivial read, fixture repo | 0.19–0.31 s (median of 5: 0.19 s on a quiet run, 0.31 s under load) |
| `execute` trivial read, mid-size repo (scratch copy of this repo's TS packages, 190 TS files) | 0.19–0.28 s |
| `execute` `semantic.callGraph` callers for 5 functions, same repo | 0.23–0.45 s |
| `execute` text grep over `**/*.ts`, same repo | 0.20–0.34 s |
| `search` | ≤ 0.04 s (index of 847 entries built in ~30 ms) |

The ranges come from two test runs: one while other heavy work was running on this Mac, and a
quieter one.

Inside a run, a read step takes 3–6 ms. A warm engine process, kept between calls and holding
the parsed workflow runtime and the semantic index, would make trivial calls ~10–30 ms (an
estimate: step time plus JSON-RPC), and repeated semantic lookups would stop paying for the
index each call. That is the difference between replacing Read/Grep and not.

## Where the runtime had to be bent

| Rule in 2.1 | What the prototype does |
| --- | --- |
| `files.*` and semantic lookups in the workflow body are build errors ("use it inside step(() => ...)") | The `repo.*` helpers wrap each read in a step. Agents writing raw APIs get the build error, mapped to their own line (`code:L:C`). |
| `import * as workflow from "codemod/workflow"` is a build error, and `workflow.step(() => …)` through an object fails at run time ("write the function inline") because the build finds callbacks by imported name | The server rewrites `ns.member` to named imports before running. |
| Helpers that call `step()` with a callback must be in the workflow file ("callbacks are only extracted from the workflow file") | The helpers are inlined into the generated file (prefixed `__repo_`). |
| No plain-text edit; `commitChanges` rejects delete + create of the same path | `repo.edit`/`repo.write` use `forEachFile` + `file.write(text, { check: false })`. |
| Dry runs skip `shell` | `repo.sh` needs `apply: true`. A dry run with a shell step returns a notice. |
| Apply runs stop at a dirty tree (uncommitted-changes question) | `apply: true` approves it. |
| An `approval()` in a dry run exits 1 without `--control` | `--control stdio` + `stop`/`later` give a clean `pending` result. |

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
- Output is truncated at fixed sizes (output 20k chars, diff 30k, logs 6k).
- The approval/refusal mapping covers the 2.1 question ids it saw (`shell`, `http`, `agent*`,
  `approval`, `uncommitted-changes`). Any other id is rejected.

## Open design questions

1. **Warm engine between calls.** Options:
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
3. **Testing before writing.** Should `execute` get a sandbox mode (apply to a worktree or
   overlay, run `shell` there, return the diff plus the command results)? This is the missing
   piece for an agent's edit-test loop under dry-run-by-default.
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
