# Profiles

One server, three shapes, chosen with `CODEMOD_MCP_PROFILE`. They exist to be compared on the CodeScaleBench
scoreboard: same runtime, same fixes, different surface.

| Profile | Tools | Instructions (system prompt) |
| --- | --- | --- |
| `codefirst` (default) | `api_docs`, `execute` | rule of thumb → a `forEachFile` search → **one-line `repo.*` helpers** → recipes → API orientation → gotchas (2,472 words) |
| `lookup` | `api_docs`, `execute`, `definition`, `references`, `callers`, `grep`, `outline` | same, with a **lookup-tools** section in place of the helpers (2,487 words) |
| `bench` | same as `lookup` | `lookup`'s, plus "working on a task in this repo"; tool descriptions say when to reach for each tool during a coding task (2,678 words) |

`bench` is the benchmark profile. It carries no task-specific hints and no benchmark knowledge: the text is about
finding, understanding and changing code in any repository.

## Selecting a profile

```bash
CODEMOD_CLI=/path/to/codemod-2.1 \
CODEMOD_MCP_PROFILE=bench \
CODEMOD_MCP_TARGET=/path/to/repo \
node mcp/src/server.mjs
```

| Env | Meaning |
| --- | --- |
| `CODEMOD_MCP_PROFILE` | `codefirst` (default), `lookup` or `bench`. Anything else stops the server with an error. |
| `CODEMOD_MCP_TARGET` | The repository tools run on when a call gives no `target`. Default: the server's working directory. |
| `CODEMOD_CLI` | The `codemod` binary (2.1+). |
| `CODEMOD_MCP_REPO` | The codemod checkout whose types, `docs/community` and `docs/cookbook` feed `api_docs` and the instructions. Default: this repo. |
| `CODEMOD_MCP_STATE_DIR` | Generated workflows, saved results, the run store. Default `<tmpdir>/codemod-mcp`. |

As an MCP config entry (Claude Code `--mcp-config`, one per arm):

```json
{ "mcpServers": { "codemod": {
  "command": "node",
  "args": ["<codemod>/mcp/src/server.mjs"],
  "env": { "CODEMOD_CLI": "<codemod-2.1 binary>", "CODEMOD_MCP_PROFILE": "bench", "CODEMOD_MCP_TARGET": "<repo checkout>" }
} } }
```

When the server runs from a copy of `mcp/` (the CSB `vendor/` layout), set `CODEMOD_MCP_REPO` to the copy's root and
copy `docs/cookbook/` next to `crates/cli/npm/types` and `docs/community`: the instructions are built from the
cookbook at start-up.

## What each tool answers

- **`api_docs({ query })`** (all profiles; was `search`): the Codemod API reference (type declarations, `repo.*`
  helpers, docs), worked examples per API (`docs/cookbook/apis.md`) and the 25 cookbook recipes (`recipe 11`). It
  does not search the codebase. A query that names something from the code (`RoomHeaderButtons`, `build_attrs`,
  a path) gets a pointer and a ready-to-run `forEachFile` snippet instead of API docs; a query with no API words
  gets that pointer first and the API matches after it.
- **`execute({ code, target? })`** (all profiles): the workflow runtime, as before. New in every profile:
  - `repo.def(q)`, `repo.refs(q)`, `repo.callers(q)`, `repo.outline(file)`: `q` is a name or `"file:line[:col|:name]"`.
    Thin wrappers over `forEachFile` + `parse` + `symbols(lang)`, JS/TS and Python. Rows are
    `{ path, line, col, kind, text, alias?, caller?, of? }`; the array's `.meta` says what was searched, the scope
    (`cross-file (semantic)`, `semantic, all results in one file`, `text matches (semantic found none)`, `none found`)
    and notes.
  - `repo.grep(pattern, { glob, regex, ignoreCase, max })` returns an array (`.matches` kept), on `forEachFile` with
    `containing` (also for regexes that have a required literal).
- **`definition({ symbol })`, `references({ symbol })`, `callers({ symbol })`, `grep({ pattern, glob?, regex? })`,
  `outline({ file })`** (`lookup`, `bench`): the same `repo.*` helpers run through `execute`, printed compactly:

  ```text
  6 references of "RoomHeaderButtons" of src/components/views/right_panel/RoomHeaderButtons.tsx:133, cross-file (semantic)
  src/components/views/right_panel/RoomHeaderButtons.tsx:265: if (RoomHeaderButtons.THREAD_PHASES.includes(this.state.phase)) {  [ref]
  src/components/views/right_panel/RoomHeaderButtons.tsx:298: isHighlighted={this.isPhase(RoomHeaderButtons.THREAD_PHASES)}  [ref]
  src/components/views/rooms/RoomHeader.tsx:31: import RoomHeaderButtons from '../right_panel/RoomHeaderButtons';  [import]
  src/components/views/rooms/RoomHeader.tsx:576: <RoomHeaderButtons  [jsx, in RoomHeader.renderButtons]
  test/components/views/right_panel/RoomHeaderButtons-test.tsx:22: import RoomHeaderButtons from "../../../../src/…/RoomHeaderButtons";  [import]
  test/components/views/right_panel/RoomHeaderButtons-test.tsx:47: return render(<RoomHeaderButtons  [jsx, in getComponent]
  same thing in execute: return await repo.refs("RoomHeaderButtons")
  ```

  50 rows a page (`limit` up to 200); a `more: references({ symbol: …, offset: 50 })` line when there are more.

## Fixes shared by every profile

From the CSB pilot traces (30 of 32 forced calls wasted):

| Pilot failure | Now |
| --- | --- |
| `search` answered code questions with API docs | renamed `api_docs`, described as API-only; code questions get a pointer + `forEachFile` snippet |
| `await forEachFile(...)` outside a step returned `{ selector, callback }`, `.outputs` undefined | runs as `step("forEachFile", forEachFile(...))`, with a notice |
| `forEachFile` silently `[]` | a notice: "matched no files (selector …)" or "visited N file(s) but returned nothing …" |
| `step(() => { await repo.grep(...) })` failed: "uses 'step' inside a function step" | the callback runs directly (steps can't nest), with a notice; the instructions no longer say "reads go inside step" for helpers |
| `repo.grep` result not iterable; `repo.defs(...)` without `await` → "not a function" | `repo.grep` returns an array; an un-awaited `repo.*` throws "returns a Promise: write `await repo.def(...)`" |
| errors without a next step | a one-line `fix` on the common errors (nested step, reads outside a step, captured functions, non-JSON returns, missing `await`, non-node lookups) |

Also:
- **`import { x as y }`**: a reference edge for an aliased import is the whole specifier; rows now point at `x`
  (line/col) with `alias: "y"`. MCP-side.
- **Python `from m import x as y`**: the engine's references stop at the import (uses of `y` are not edges of `x`).
  The helpers follow the alias's own references in the importing file (`via: "alias y"`). MCP-side; the engine fix is
  an ask (below).
- **Python across modules**: definitions and references resolve across modules of the target (django: 72 references
  of `CsrfViewMiddleware` in 9 files; definition from `django/views/decorators/csrf.py:4` lands on
  `django/middleware/csrf.py:165`). Answers say so (`scope`), and say when they are not: a definition that stops at an
  import binding is labelled single-file ("the module does not resolve inside the target"), and a reference set in
  one file says so.
- **One semantic provider per step**: a step runs the provider of the literal language in its callback, so mixing
  `symbols("python")` and `symbols("typescript")` in one callback sent Python files to the TS parser. The lookups run
  one step per language; declarations by name run without a provider (0.3 s instead of 1.1 s on django).

### Engine asks (not fixed here)

1. Python references don't continue through `from m import x as y` to the uses of `y` (worked around in the helpers).
2. TS references don't include class members used as `this.x` / `obj.x` (`onRoomSummaryClicked` on element-web: 0
   references, 1 real use). The helpers fall back to whole-word text matches, labelled.
3. A step's semantic provider is picked from the literal languages in its callback; a callback that uses both
   `symbols("python")` and `symbols("typescript")` silently analyses Python as TypeScript. It should either serve
   both or throw.
4. Explicit globs and `files.list` walk git-ignored directories (still worked around per call).

## Smoke test

`test/smoke-profiles.mjs` starts the server per profile with `CODEMOD_MCP_TARGET` set, makes 5 representative calls
and records latency and answer size. Mac (M-series), `codemod` 2.1 CLI, Dec 6 2026; repos exported from the pilot's
CSB images (`ccx-vuln-remed-166`: django, 7,013 tracked files, Python; `element-web-roomheaderbuttons-can-crash-fix-001`:
element-web, 2,536 tracked files, TS/TSX).

**django (Python)**

| Profile | Call | ms | chars | answer |
| --- | --- | ---: | ---: | --- |
| codefirst | `api_docs("where is CsrfViewMiddleware defined")` | 20 | 713 | pointer + forEachFile snippet |
| codefirst | `execute` forEachFile text search `csrf_token` in `**/*.py` | 346 | 4,645 | 85 lines (first 50 returned) |
| codefirst | `execute` `repo.def("CsrfViewMiddleware")` | 373 | 383 | 1 declaration |
| codefirst | `execute` `repo.refs("CsrfViewMiddleware")` | 1,260 | 2,694 | 72 refs, cross-file |
| codefirst | `execute` `repo.callers("constant_time_compare")` | 1,226 | 3,034 | 21 call sites |
| lookup | `grep("csrf_token", "**/*.py")` | 381 | 4,241 | 85 lines, page 1 of 2 |
| lookup | `definition("CsrfViewMiddleware")` | 312 | 253 | 1 |
| lookup | `references("CsrfViewMiddleware")` | 1,254 | 7,125 | 72, page 1 of 2 |
| lookup | `callers("constant_time_compare")` | 1,229 | 2,987 | 21 |
| lookup | `outline("django/middleware/csrf.py")` | 251 | 2,179 | 43 declarations |
| bench | same 5 as lookup | 375 / 320 / 1,264 / 1,370 / 269 | same | same |

**element-web (TS/TSX)**

| Profile | Call | ms | chars | answer |
| --- | --- | ---: | ---: | --- |
| codefirst | `api_docs("where is RoomHeaderButtons defined")` | 20 | 706 | pointer + snippet |
| codefirst | `execute` forEachFile text search `RightPanelPhases.RoomSummary` | 238 | 5,276 | 41 lines |
| codefirst | `execute` `repo.def("RoomHeaderButtons")` | 261 | 427 | 1 |
| codefirst | `execute` `repo.refs("RoomHeaderButtons")` | 495 | 1,034 | 6 refs (import, jsx, ref), cross-file |
| codefirst | `execute` `repo.callers("onRoomSummaryClicked")` | 507 | 849 | 0 calls; note: 1 other reference (text match: `onClick={this.onRoomSummaryClicked}`) |
| lookup | `grep("RightPanelPhases.RoomSummary", "**/*.{ts,tsx}")` | 281 | 4,904 | 41 |
| lookup | `definition("RoomHeaderButtons")` | 234 | 294 | 1 |
| lookup | `references("RoomHeaderButtons")` | 495 | 966 | 6 |
| lookup | `callers("onRoomSummaryClicked")` | 499 | 654 | 0 + the note |
| lookup | `outline(".../RoomHeaderButtons.tsx")` | 208 | 1,543 | 25 declarations |
| bench | same 5 as lookup | 265 / 230 / 470 / 482 / 199 | same | same |

Server start: 65–71 ms. Every answer is under 7.2k characters. The Python semantic calls (~1.2 s) are the provider
starting per call; a warm engine would remove most of it (see README, open question 1).

Reproduce:

```bash
cd mcp && npm install
node test/client.mjs                                    # 72 checks, all three profiles
node test/smoke-profiles.mjs <django checkout> --symbol CsrfViewMiddleware --fn constant_time_compare \
  --file django/middleware/csrf.py --text csrf_token --glob "**/*.py"
node test/smoke-profiles.mjs <element-web checkout> --symbol RoomHeaderButtons --fn onRoomSummaryClicked \
  --file src/components/views/right_panel/RoomHeaderButtons.tsx --text RightPanelPhases.RoomSummary --glob "**/*.{ts,tsx}"
```

## Instructions and `api_docs` come from the cookbook

`docs/cookbook/` (25 recipes, `README.md` index, `apis.md` worked examples per API) is the one source:
- the instructions are `src/instructions/frame.md` + the profile's section (`codefirst.md`, `lookup.md`, `bench.md`)
  + recipes 1, 5, 8, 11, 19, 22, 23 in compact form (problem, what grep gets wrong, code, why);
- `api_docs` indexes every recipe (by API, language and task) and every `apis.md` example.

Recipes that use APIs that don't exist yet say so (`proposed`): 8 and 9 (`languageServer().diagnostics`), 18
(framework model), 19 (security-facts model), 20 (crypto-inventory model), 21 (API-diff model), 22 (registry
results in `api_docs`), 24 (model packages from the registry inside `execute`). The `repo.*` helpers are MCP-only
today, proposed as runtime APIs.
