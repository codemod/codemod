# Codemod MCP prototype

A local stdio server over the Codemod workflow runtime. This is separate from the published
`codemod mcp` server. Use a CLI built from this branch and Node.js 22+.

```sh
pnpm -C mcp install --ignore-workspace --no-lockfile
CODEMOD_CLI=/absolute/path/to/codemod CODEMOD_MCP_PROFILE=primitives node mcp/src/server.mjs
```

Use the same command, arguments, and environment in your MCP client's local server settings.
Change `CODEMOD_MCP_PROFILE` and restart the MCP server to switch:

| Profile | Tools |
| --- | --- |
| `primitives` (default) | `search` and `execute` |
| `intent` | Same tools, plus `definition`, `references`, `calls`, and `call_path` |

Both profiles run the same engine primitives. `search` returns runnable recipes and imports.
The intent implementation is also importable from [`recipes/semantic.ts`](recipes/semantic.ts)
in a local workflow; call `inspect` inside `step`.
`execute` accepts a workflow or the body of `main(ctx)`, with a dry-run diff by default.
Use `apply: true` to write to the target, or `sandbox: true` to write to a throwaway copy.
Sandboxes share installed `node_modules` by symlink; commands writing through those links can
touch the original. Workflows may request explicit shell, network, and AI grants via `allow`.
Use normal agent tools for ordinary file reads, text search, or shell commands.

## Semantic locations

Give each intent tool an absolute `target` and a `file:line[:col]` (relative to the target, 1-based)
or `{ "file": "src/index.ts", "snippet": "fetchUser(" }` with unique single-line text.
For example:

```json
{ "target": "/work/app", "at": "src/index.ts:12:10", "direction": "callers", "depth": 3 }
```

`call_path` takes `from` and `to` instead of `at`. A bare name only lists numbered
declaration candidates; pass a location or a returned `node:…` ID to select one.
IDs can be passed to another intent call for the same target and are valid only while the
source is unchanged. Results show at most 50 rows plus an omitted count.

Intent reads reuse a bounded, short-lived answer cache for each server process, invalidated by
workspace changes. Cache misses still start a CLI run; the engine does not expose a persistent
semantic provider to this server. Resolved call edges come from the engine, so dynamic dispatch or
unsupported language features may be missing.

## Checking the prototype

```sh
CODEMOD_CLI=/absolute/path/to/codemod pnpm -C mcp test
pnpm -C mcp typecheck
pnpm lint mcp
```
