---
name: codemod
description: Make one change across many files with a script, or find every site a text search can't tell apart (one name on unrelated objects, aliased or re-exported imports). Use for library and framework migrations and upgrades, deprecated APIs, renames that follow imports, and codebase-wide security or cleanup sweeps. Runs a codemod the project or registry already has, or a local workflow you write and run in place with no package. Also for authoring and publishing codemod packages and for AST inspection. For a few files or a short grep, your own tools are faster. For SDK version-migration packages from a changelog, use the sibling sdk-migration skill.
allowed-tools:
  - Bash(codemod *)
  - Bash(npx codemod *)
argument-hint: "<migration-intent>"
---

# Codemod Migration Assistant

codemod-compatibility: mcs-v1
codemod-skill-version: 1.3.0

## Start here

Commands run `codemod` (check `codemod --version`); `npx codemod` downloads it, so offline, ask the user.

1. **What the project already has**: `ls -a .codemod node_modules/@codemod-models` and other installed codemod packages. Search can skip hidden or gitignored folders, so list them. Read the README of any that fit this change and the installed versions; see "Existing packages" below.
2. **Registry**, when online: `codemod search <words>`.
3. **Otherwise a local workflow** (next section), offline too. No package or `codemod init` unless it should be reused or published.

## Local workflow

1. In a scratch folder outside the code you change, write `workflow.ts` and a `codemod.yaml` holding `engine: "2.2"`. Without that line the run uses 2.1 compatibility mode and prints a notice saying so.
2. One `classify` decides each site: `edit`, `skip` (out of scope) or `unresolved` (no definition, or the file failed, for example on a parse error). Inventory, apply and verify all use it. Unresolved is never clean.
3. Inventory: `codemod workflow run -w <folder> -t . --no-interactive`. Until no site is left, it fails and lists the first 20.
4. Apply: add `--param apply=1`. Run with `--dry-run` first (it ends with the whole diff, so save the output to a file and read its end), then without. If it stops on uncommitted changes, it names the files: don't commit or stash edits you didn't make, ask; `--allow-dirty` writes over them.
5. Verify: rerun step 3, then the project's own tests.

```ts
import { fail, forEachFile, step } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
import { symbols } from "codemod/semantic";

export default async function main({ params }: { params: { apply?: string } }) {
  const { outputs, failures } = await step("classify", forEachFile({ include: "src/**/*.ts", containing: "<text>" }, (file) => {
    const root = parse(file).root();
    const sites = root.findAll("$NAME.$METHOD($$$)").map((node) => ({ node, kind: classify(node) }));
    const edits = sites.filter((s) => s.kind === "edit").map((s) => s.node.replace(rewrite(s.node)));
    if (params.apply && edits.length) file.write(root.commitEdits(edits));
    return sites.map((s) => `${s.kind} ${file.path}:${s.node.range().start.line + 1}`);
  }));
  const left = [...outputs.flat().filter((site) => !site.startsWith("skip")), ...failures.map((f) => `unresolved ${f.path}: ${f.error}`)];
  if (!params.apply && left.length) fail(`${left.length} sites left`, { output: left.slice(0, 20) });
}

function classify(node) {
  const [def] = symbols("typescript").definition.get(node.getMatch("NAME")) ?? [];
  return !def ? "unresolved" : inScope(def) ? "edit" : "skip";
}
```

You write `inScope` and `rewrite`, or call a framework package's helpers there. `definition` follows imports and aliases; its `kind` is `local`, `external` (another file of this repo) or `import` (an installed package; `def.node` is the import binding). The first lookup indexes the whole target, so skip lookups when the pattern alone separates the sites. `dependencies()` from `codemod/deps` reads manifests and lockfiles.

## Existing packages

Many are libraries of finders and edit helpers to call from `classify` and `rewrite`, not workflows to run. For one that runs, `codemod workflow inspect -w <dir> --format json` lists its params and steps and whether it runs shell, HTTP or agents; its README gives manual steps and what it writes, dependency manifests included. `--dry-run` writes nothing, but it is not a sandbox: it runs the workflow's code, and HTTP steps marked to run in a dry run. Project facts such as a dependency graph or a test map help pick consumers and checks only when current and relevant; confirm them in source, since a declared graph is not behavior.

Everything below runs through the Codemod CLI. For work on the user's Codemod platform account (Grep across their repositories, Insights dashboards, campaigns, organizations), use the Codemod MCP at `https://app.codemod.com/api/v1/mcp`. If its tools are not available, ask the user to connect it (setup: https://docs.codemod.com/enterprise/codemod-mcp); do not substitute these CLI commands for platform data.

## CLI commands

- Search the registry: `codemod search <words>` (several words are one query)
- Dry-run a package: `codemod run <package-id> --dry-run`
- Scaffold a package: `codemod init <path> --no-interactive --project-type ast-grep-js --package-manager npm --language <language> --description "<one-line summary of the change>" --author "<author>" --license <license>` (this CLI requires all of these with `--no-interactive`)
- Test a package from `codemod init`: `npm test` in it (fixtures under `tests/`); a standalone transform file: `codemod jssg test -l <language> <transform-file>`
- Run a local workflow on this repo: `codemod workflow run -w <folder> -t . --no-interactive` (`--dry-run` first)
- List docs: `codemod ai docs`
- Read a doc: `codemod ai docs <name>`, for example `codemod ai docs codemod-creation-workflow`
- Dump AST: `codemod ai dump-ast src/App.tsx` or `echo 'const x = 1;' | codemod ai dump-ast --`
- Node kinds and fields: `codemod ai node-types tsx`
- Validate a package: `codemod ai call validate_codemod_package --input '{"package_path":"."}'`
- Report a platform gap, only after the user consents: `codemod ai feedback --category <category> --message "<short message>"`

## Which doc to read

| When you | Run |
| --- | --- |
| Author a codemod package (read first), or need more of the workflow API than the local workflow (`forEachFile`, parameters, `fail`) | `codemod ai docs codemod-creation-workflow`. It is long: find its headings (lines starting with `#`) and read only the sections you need |
| Write transform or mining code (read before coding) | `codemod ai docs jssg-gotchas`, then `codemod ai docs ast-grep-gotchas` |
| Implement the transform once a package exists | `codemod ai docs jssg` |
| Need Node/LLRT APIs, capability-gated modules, or multi-file JSSG work | `codemod ai docs jssg-runtime-capabilities` |
| JS/TS/Java transforms (imports, style, renames, bindings) — read before hand-rolling | `codemod ai docs jssg-utils` |
| Symbol origin, aliases, generic method names, cross-file rename, or transform data (`{ edit, data }`, labels) | `codemod ai docs jssg` |
| Run or discover codemods, or need exact command syntax | `codemod ai docs codemod-cli` |
| Maintain a codemod monorepo or a multi-hop version series | `codemod ai docs codemod-maintainer-monorepo` |
| Split a large migration into multiple PRs | `codemod ai docs sharding` |
| Hit errors or unexpected behavior | `codemod ai docs codemod-troubleshooting` |

The Performant codemods section of `jssg-gotchas` is required reading for any JSSG package: discriminating selectors or token gates, no per-file full-repo walks, and a timed no-op vs real run on the same entry path (`workflow run` when the package uses selectors/globs; otherwise `jssg run --language`) before you claim it is done.

For mining / Insights metrics packages, Insights loads the `js-ast-grep` script of the one bound workflow step: return `{ edit: null, data }` from that script, not only from a package-entry file or helper import.

## SDK version migration packages

When the user wants to **author and publish** codemods for an SDK or library upgrade and provides a source version, target version, and a changelog / migration guide / helpful link: use the sibling `sdk-migration` skill at `sdk-migration/SKILL.md` (same skills root as this file). If it is not installed, fetch and follow `https://raw.githubusercontent.com/codemod/codemod/main/skills/sdk-migration/SKILL.md` before scaffolding.

That workflow's outputs are: a public-by-default migration plan (with author name/email from `codemod whoami --detailed` or the user), locally built packages, tested packages with fix-and-retest until green, then `codemod publish`. Packaging defaults live in `sdk-migration`: **one multi-step package per SDK version bump** unless the user asks to split.

## Authoring rules

- Keep transforms AST-first. Parser-backed formats (JavaScript, TypeScript, TSX, Python, Rust, Go, Java, HTML, XML, CSS, Kotlin, C#, C, C++, PHP, Ruby, Elixir, JSON, YAML, TOML) use a `js-ast-grep` step: AST queries select the nodes, `node.replace(...)` edits them, `root.root().commitEdits(...)` applies the edits.
- `commitEdits` throws when two edits overlap, and a write that adds a syntax error fails its file. Skip matches inside another match (`not: { inside: ... }`) rather than passing `{ overlaps: "first-wins" }`, and fix the edit rather than passing `{ check: false }`.
- Do not use regex, line splitting, whole-file `.replace(...)`, or Python, shell, or Node `fs` rewrites for those formats, and do not use JSSG only as a file walker around such rewrites. Do not add a shell step to reach a related file when JSSG can make that hop. Use raw text only for unsupported plain-text formats, document the fallback, and cover it with fixtures.
- Run `codemod ai dump-ast` before broadening heuristics and `codemod ai node-types` when node kinds or fields are unclear.
- Prefer `@jssg/utils` over hand-rolled import pattern lists, style string building, and bare identifier renames. Add the dependency when used.
- Use `symbols(lang)` lookups (always on in workflows) when matching generic method names, renaming symbols, or following aliases; use binding-aware checks (`importBindingOf` / `renameReferences` / `definition`) instead of filename-level import gates alone. `types(lang)` says which method `x.m()` is, `dataflow(lang)` with `crawl()` where a value goes, and `callGraph(lang)` who calls what. Read `codemod ai docs jssg` for the API.
- Count edits by returning `{ edit, data }` from the transform. `data` can be any JSON value; for edit counts, return an entry per real edit with a field such as `kind` so the workflow can group by variant. Snapshot `data.json` in standalone JSSG fixtures. For read-only mining, return `{ edit: null, data }`.
- Registry package `name` (in `codemod.yaml` / `package.json`): optional `@scope/`, then only `[A-Za-z0-9\-_]`. **No dots** — hyphenate version segments (`pkg-1-2-to-1-3`, not `1.2-to-1.3`).
- Keep each transform focused on one exact change. For SDK/library version bumps, follow `sdk-migration` (one multi-step package per bump by default). For other authoring, prefer one focused package unless the request is clearly open-ended.
- Inspect only 1-3 representative repo files before you settle the transform shape.
- In non-interactive `codemod init`, `--description`, `--author` and `--license` are required. Use metadata the user or task gave you; otherwise describe the change in one line, use the user's name from `codemod whoami` (or the repository's owner), and the repository's license. Do not invent `--git-repository-url`; leave it out.
- Define positive, negative, edge, and no-op fixtures before deep implementation, then replace the starter transform, README, and fixtures.
- Before stopping, make the transform, fixtures, README, `codemod.yaml`, workflow entry point, and `package.json` scripts describe the same migration and target files. Keep the workflow's file selectors explicit and aligned with `codemod.yaml` `targets.languages`. Do not leave stale metadata after a rename or other package-surface change.
- After any material change to an existing package (transforms, fixtures, workflow, README, name, keywords, or other publishable metadata), bump `version` in both `codemod.yaml` and `package.json` (semver: patch for fixes, minor for new steps/features, major for breaking package behavior). Bump before republishing; do not republish the same version with different contents.
- Keep the scaffold's package manager in scripts and README commands, and the repository's dependency and lockfile conventions.
- Do not stop while `validate_codemod_package` reports starter scaffold markers, missing package surface updates, missing real test cases, or failing default tests.
- Do not default reusable codemods to private registry access unless the user asked for it.
- Do not commit or push unless the user asked for git operations.

## Feedback

When you find a Codemod platform gap, ask the user for consent before running `codemod ai feedback`. Use a category such as `jssg`, `workflow`, `ai-docs`, `mcp`, `cli`, `registry`, `package-validation`, or `other`. Keep the message short and thematic, with no source code, secrets, tokens, private repository paths, user identity, or transcripts.
