# MCP inventory: legacy local MCP and current remote MCP

What each existing server exposes, and where it goes in the two-tool design (`search` +
`execute`, later `execute_cloud`). Mapping kinds:

- **search**: content the agent reads. It becomes part of the `search` corpus, not a tool.
- **execute**: already doable as workflow code with 2.1 APIs (or the prototype's `repo.*` helpers).
- **execute + API**: doable through `execute` once a small runtime API exists (named below).
- **execute_cloud**: an account/cloud feature. It becomes a runtime API that only `execute_cloud`
  (signed in) can reach, with the same call shape where a local equivalent exists.

## Legacy MCP (local, stdio): `codemod mcp`, `crates/mcp`

Rust (`rmcp`), started by `crates/cli/src/commands/mcp.rs`. 4 real tools, 14 deprecated
instruction aliases, 10 resources.

| Tool | What it does | New home |
| --- | --- | --- |
| `dump_ast(source_code, language)` | AI-friendly AST dump of a snippet | **execute**: `astGrep.parse(lang, src).root()` and walk `kind()`/`children()`/`isNamed()`. Worth a `dumpAst(node)` helper (**execute + API**) so it is one call. |
| `get_node_types(language)` | Compressed tree-sitter node types (`crates/mcp/src/data/node_types/*.txt`) | **search**: index those files (and the `ast-edit` builder types) as a corpus, so `search("tsx jsx_element fields")` answers. |
| `run_jssg_tests(language, codemod_file, tests[], timeout_seconds?, strictness?)` | Runs a JSSG transform on inline before/after cases | **execute + API**: a `codemod/testing`-style in-runtime check (run a transform on given text and diff against expected) so no shell is needed. Today: `shell("npx codemod jssg test …")` with `allow: ["shell"]`. |
| `validate_codemod_package(package_path?, run_default_test?, run_check_types?, …)` | Checks a package is real/complete/publishable (names, files, tests, types) | **execute + API**: a `validatePackage(path)` export (the logic is Rust in `crates/mcp/src/handlers/package_validation.rs`; expose it to the runtime). Today: shell. |
| `get_jssg_instructions`, `get_jssg_gotchas`, `get_ast_grep_gotchas`, `get_jssg_utils_instructions`, `get_jssg_runtime_capabilities_instructions`, `get_jssg_runtime_capabilities`, `get_codemod_cli_instructions`, `get_sharding_instructions`, `get_codemod_troubleshooting_instructions`, `get_codemod_troubleshooting`, `get_codemod_creation_workflow_instructions`, `get_codemod_creation_workflow`, `get_codemod_maintainer_monorepo_instructions`, `get_codemod_maintainer_monorepo` | Deprecated aliases returning the resources below | **search** (drop the tools). |

Resources (`jssg://instructions`, `jssg-gotchas://`, `ast-grep-gotchas://`, `jssg-utils://`,
`jssg-runtime-capabilities://`, `codemod-cli://`, `sharding://`, `codemod-troubleshooting://`,
`codemod-creation-workflow://`, `codemod-maintainer-monorepo://`): docs-backed guidance, mostly
generated from `docs/community/**`. → **search** (the prototype already indexes
`docs/community/**`; the gotchas/troubleshooting text that is not in docs needs adding to the corpus).

## Current MCP (remote, HTTP + OAuth): codemod-app `packages/api/src/entries/hono/mcp`

Tools are generated from oRPC procedures that declare `.meta(agentic({ mcp: { scope } }))`
(`discoverAgenticMcpTools`). The name is the router path in snake case unless overridden; writes
declare effects and destructive ones need approval (elicitation). Names below are derived from
the router paths (`root.ts` keys), so treat them as accurate to the derivation rule, not copied
from a live `tools/list`. 45 tools.

| Tool (scope) | What it does | New home |
| --- | --- | --- |
| `grep_search`, `grep_multi_search` (grep:read) | Indexed code search over connected repos | **execute** locally (`repo.grep`, `repo.astSearch`); **execute_cloud** with the same call over the index (e.g. `grep.search(query, { repos })`). |
| `grep_read_ranges` (grep:read) | Read line ranges from indexed repos | **execute** locally (`repo.read(path, { offset, limit })`); **execute_cloud** over the index. |
| `grep_list_files` (grep:read) | List files of an indexed repo | **execute** locally (`repo.list(glob)`); **execute_cloud**. |
| `grep_list_dependencies` (grep:read) | Dependencies of indexed repos | **execute** locally (`deps.dependencies()`); **execute_cloud**. |
| `grep_list_repositories`, `grep_repository_status`, `grep_list_snapshots` (grep:read) | Which repos are indexed, their status/snapshots | **execute_cloud** (`codemod/cloud` repos API). |
| `grep_get_settings` (grep:read), `grep_update_settings` (grep:write) | Grep settings | **execute_cloud**; the write behind `approval()`. |
| `grep_index_repository`, `grep_index_repositories`, `grep_delete_snapshot` (grep:write) | Index/delete | **execute_cloud**, approval-gated. |
| `grep_insights_dashboard_options` (grep:read), `grep_create_insights_dashboard` (grep:write) | Turn a search into an Insights dashboard | **execute_cloud** (`insights` API). |
| `insights_dashboard_get`, `_list`, `_list_recommended`, `_get_package_default_template`, `_describe_package_metrics`, `_get_packages_with_jssg`, `_widget_schema` (insights:read) | Read dashboards, templates, metric metadata | **execute_cloud** (`insights` API); the schemas also belong in **search**. |
| `insights_dashboard_preview_widget`, `_start_widget_preview`, `_resume_widget_preview` (insights:read) | Run a widget query (incl. inline JSSG metrics) and preview | **execute_cloud**: this is "run workflow code over indexed repos", i.e. `execute_cloud` itself; a local preview is **execute** on a checkout. |
| `insights_dashboard_create`, `_update`, `_promote_recommended` (insights:write) | Save dashboards | **execute_cloud**, approval-gated. |
| `registry_search`, `registry_get_package`, `registry_list_version_workflows`, `registry_get_workflow`, `registry_find_editable_source` (registry:read) | Find codemods and read their workflows/sources | **search** (registry packages as a corpus: name, description, workflow summary) plus **execute** to run one (`workflow.codemod("@scope/pkg")`, dry run by default). `find_editable_source` → **execute_cloud** (account-scoped). |
| `project_create_from_package` (campaigns:write) | Start a campaign from a package | **execute_cloud**, approval-gated. |
| `project_by_id`, `project_all_by_user` (campaigns:read) | Read campaigns | **execute_cloud**. |
| `automation_list`, `automation_get` (automations:read) | Read automations | **execute_cloud**. |
| `organizations_get_user_organizations`, `_get_details`, `_get_members` (organizations:read) | Account/org info | **execute_cloud**. |
| `git_providers_list_connected_repositories`, `_list_installations`, `_list_repositories_for_installation`, `_get_repository_with_owner` (repositories:read) | Connected repos | **execute_cloud** (`codemod/cloud` repos API). |

Server instructions (`guidance.ts`, `MCP_SERVER_INSTRUCTIONS`) → the new server's instructions
plus **search**.

## Summary

- Nothing in either server needs to stay a separate tool. Legacy: 2 tools become runtime APIs
  (`run_jssg_tests`, `validate_codemod_package`), 1 is already code (`dump_ast`), the rest is
  search corpus. Remote: every tool is a cloud runtime API behind `execute_cloud`, and the
  read-a-repo ones (grep/read/list/deps) already have local equivalents in `execute`.
- The cloud APIs want one module (say `codemod/cloud`: repos, grep, insights, campaigns,
  automations, orgs) whose calls are the same shape as the local ones where both exist, so code
  moves between `execute` and `execute_cloud` unchanged.
- The remote server's scopes and approval rules map onto the runtime's question/approval model:
  read scopes become capabilities of the cloud session, destructive effects become `approval()`.
