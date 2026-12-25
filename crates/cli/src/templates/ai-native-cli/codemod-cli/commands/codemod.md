Treat any text passed with `/codemod` as a codemod task. Use the installed `codemod` skill as the source of truth. Run `codemod` when it is on PATH; `npx codemod` needs network.

First classify intent:
- If the user wants to author and publish SDK/library version-migration packages and provided source version, target version, and a changelog/migration guide, follow the `sdk-migration` skill instead of improvising a one-off plan.
- Creating, building, scaffolding, writing, improving, testing, or publishing a codemod or codemod workspace is an authoring request. Read `codemod ai docs codemod-creation-workflow` first, then `jssg-gotchas` and `ast-grep-gotchas` before writing transform code.
- A one-off change or search in this repo, where text can't tell the sites apart or one edit repeats over many files: follow the skill's "Start here": project tooling, then the registry, then a local workflow. No package is needed.
- Anything else is discovery or execution: run `codemod search <words>`, pick the best package, read its README, dry-run it, and apply it only after verification. If the project already has codemods or helper libraries for this change (list `.codemod/` and installed codemod packages such as `node_modules/@codemod-models/`; search can skip hidden or gitignored folders), use them before writing matchers by hand.
- Work on the user's Codemod platform account (Grep across their repositories, Insights dashboards, campaigns) uses the Codemod MCP at `https://app.codemod.com/api/v1/mcp`. If its tools are not available, ask the user to connect it.

Non-negotiable:
- Search the registry before proposing a custom codemod plan, unless the user asked to create a codemod.
- If no package fits, write a local workflow, or a package when it should be reused or published, rather than editing every file by hand. A package: `codemod init <path> --no-interactive --project-type ast-grep-js --package-manager npm --language <language> --description "<one-line summary of the change>" --author "<author>" --license <license>`, a JSSG transform in its `src/workflow.ts` with fixtures, and `npm test` in the package until green. Take description, author and license from the user or task when given; otherwise a one-line summary, the name from `codemod whoami`, and the repository's license. Do not invent repository metadata.
- When a match depends on what a name refers to (imports, aliases, which method, where a value flows), use `codemod/semantic` (`symbols`, `types`, `dataflow`, `callGraph`); see `codemod ai docs jssg`.
- Stay AST-first with JSSG for parser-backed formats; use `codemod ai dump-ast` and `codemod ai node-types` when shape is unclear.
- When authoring, do not stop until `codemod workflow validate -w <package-dir>`, `codemod ai call validate_codemod_package --input '{"package_path":"."}'`, and the package's default tests all pass, and make the transform, fixtures, README, `codemod.yaml`, and workflow entry point describe the same migration.
- Do not commit or push unless the user asked for git operations.
