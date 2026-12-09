<p align="center">
  <a href="https://codemod.com">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/codemod/codemod/main/apps/docs/images/intro/codemod-docs-hero-dark.jpg">
      <source media="(prefers-color-scheme: light)" srcset="https://raw.githubusercontent.com/codemod/codemod/main/apps/docs/images/intro/codemod-docs-hero-light.jpg">
      <img alt="Codemod CLI" src="https://raw.githubusercontent.com/codemod/codemod/main/apps/docs/images/intro/codemod-docs-hero-light.jpg">
    </picture>
  </a>

  <p align="center">
    <br />
    <a href="https://go.codemod.com/app">Platform</a>
    ·
    <a href="https://go.codemod.com/community">Community</a>
    ·
    <a href="https://docs.codemod.com">Docs</a>
  </p>
</p>

# Codemod CLI

[![Community](https://img.shields.io/badge/slack-join-e9a820)](https://go.codemod.com/community)
[![License](https://img.shields.io/github/license/codemod/codemod)](https://github.com/codemod/codemod/blob/main/LICENSE)
[![npm version](https://img.shields.io/npm/v/codemod.svg)](https://www.npmjs.com/package/codemod)

**Codemod CLI** is an open-source command-line tool for building, testing, and running **codemod packages**—automated code transformations that help teams modernize codebases, upgrade frameworks, and refactor at scale.

Whether you're an individual developer tackling tech debt, an OSS maintainer shipping upgrade paths, or a platform team coordinating migrations across hundreds of services, Codemod CLI gives you the tools to automate repetitive code changes reliably.

## Installation

Codemod 2.0 is published under the `next` tag, and `latest` is still 1.x, so install or run `codemod@next`:

```bash
npm install -g codemod@next
```

Or use via `npx` without installation:

```bash
npx codemod@next
```

In an interactive terminal, bare `npx codemod@next` opens a launcher that asks whether to create a package or run one from the registry. In non-interactive contexts, it prints next steps and exits with status `1`.

## Quick Start

```bash
# 1. Start with the launcher or scaffold directly
npx codemod@next

# 2. Create a codemod package
npx codemod@next init my-codemod
cd my-codemod

# You can create codemod packages with the help of AI using Codemod MCP or Studio

# 3. Run it locally
npx codemod@next workflow run -w . -t /abs/path/to/repo

# 4. Publish to registry
npx codemod@next login
npx codemod@next publish

# 5. Run from registry
npx codemod@next @your-org/my-codemod
```

## What are Codemod Packages?

**Codemod packages** are portable, reusable code transformation units that can range from simple find-and-replace operations to complex, multi-step migration workflows. Each package includes:

- **Transformation logic** – Written in JavaScript/TypeScript (jssg), YAML ast-grep rules, or shell scripts
- **Workflow definition** – Orchestrates steps, handles dependencies, and manages execution
- **Package manifest** – Defines metadata, target languages, and publishing configuration

Packages are **fully portable**: run them locally during development, in CI/CD pipelines, or share them via the [Codemod Registry](https://go.codemod.com/registry) for your team or the community.

## Why Codemod CLI?

- **🎯 Built for Automation** – Scaffold, test, and publish codemod packages from your terminal
- **📦 Registry Integration** – Share codemods via the [Codemod Registry](https://go.codemod.com/registry) or run community packages instantly
- **⚡ Powerful Engines** – Leverage ast-grep (YAML + jssg) for fast, accurate AST-based transformations
- **🤖 AI-Powered Creation** – Use [Codemod MCP](https://go.codemod.com/mcp-docs) in your IDE or [Codemod Studio](https://go.codemod.com/studio-docs) to build codemods with AI assistance
- **🧪 Built-in Testing** – Validate codemods with snapshot testing before running on production code
- **🔧 Runs Anywhere** – Run on your machine, in CI, or from your own Node.js scripts

## Core Concepts

### Codemod Packages

A **codemod package** is a directory containing:

- `codemod.yaml` – Package metadata (name, version, description, target languages)
- `src/workflow.ts` – The workflow: its steps, written in TypeScript
- `src/scripts/` – Transforms and shell scripts the workflow runs
- `tests/` – Fixtures and the workflow test

Packages can be as simple as a single transformation or as complex as multi-step migration workflows combining TypeScript transforms, shell commands, approvals, and AI-assisted steps. Packages with a 1.x `workflow.yaml` still run, and `npx codemod@next workflow upgrade` converts them to `workflow.ts`.

[Learn more about codemod packages →](https://docs.codemod.com/community/workflows#package-structure)

### jssg (JavaScript ast-grep)

**jssg** enables you to write codemods in JavaScript/TypeScript that transform code in **any language** supported by ast-grep (JavaScript, TypeScript, Python, Rust, Go, Java, C++, and more).

```typescript
// Example: Replace console.log with logger.info
// Run it with `npx codemod@next jssg run`, or from a workflow's forEachFile step
import type { Codemod } from "codemod/ast-grep";
import type TSX from "codemod/ast-grep/langs/tsx";

const codemod: Codemod<TSX> = (root) => {
  const rootNode = root.root();

  // Find all console.log calls
  const consoleCalls = rootNode.findAll({
    rule: { pattern: "console.log($$$ARGS)" }
  });

  if (consoleCalls.length === 0) {
    return null; // No changes needed
  }

  // Create edits
  const edits = consoleCalls.map((node) => {
    const args = node.getMatch('ARGS')?.text() || '';
    return node.replace(`logger.info(${args})`);
  });

  return rootNode.commitEdits(edits);
};

export default codemod;
```

jssg combines the power of AST transformations with the flexibility of JavaScript, making complex transformations intuitive and testable.

[Learn more about jssg →](https://docs.codemod.com/community/jssg)

### Workflow Orchestration

A workflow is a TypeScript function. Each `step` is recorded, so a run can stop for an approval and resume where it left off:

```ts
import { step, forEachFile, shell, approval } from "codemod/workflow";
import updateApi from "./scripts/update-api.ts";

export default async function main() {
  await step("Update API calls", forEachFile({ language: "typescript", include: ["**/*.ts", "**/*.tsx"] }, updateApi));
  await step(approval("Format and test?"));
  await step("Format code", shell("npx prettier --write ."));
  await step("Run tests", shell("npm test"));
}
```

[Learn more about workflows →](https://docs.codemod.com/community/workflows/reference)

## CLI Commands

### Package Management

| Command | Description |
|---------|-------------|
| `npx codemod@next init [path]` | Create a new codemod package with interactive setup |
| `npx codemod@next publish [path]` | Publish package to the Codemod Registry |
| `npx codemod@next login` | Authenticate with the registry (browser or API key) |
| `npx codemod@next logout` | Logout from registry |
| `npx codemod@next whoami` | Show current authentication status |
| `npx codemod@next search [query]` | Search for packages in the registry |
| `npx codemod@next unpublish <package>` | Remove a package from the registry |

### Workflow Commands

| Command | Description |
|---------|-------------|
| `npx codemod@next workflow run -w <path>` | Run a codemod workflow on your codebase |
| `npx codemod@next workflow validate -w <path>` | Validate workflow syntax and structure |
| `npx codemod@next workflow upgrade [path]` | Convert a 1.x `workflow.yaml` to `workflow.ts` |
| `npx codemod@next workflow resume -i <id>` | Resume a paused workflow |
| `npx codemod@next workflow status -i <id>` | Show workflow execution status |
| `npx codemod@next workflow list` | List recent workflow runs |
| `npx codemod@next workflow cancel -i <id>` | Cancel a running workflow |

### jssg Commands

| Command | Description |
|---------|-------------|
| `npx codemod@next jssg run <file> <target> --language <lang>` | Run a jssg codemod directly |
| `npx codemod@next jssg test <file> --language <lang>` | Test jssg codemod with single-file or directory-snapshot fixtures |

### Cache Management

| Command | Description |
|---------|-------------|
| `npx codemod@next cache info` | Show cache statistics |
| `npx codemod@next cache list` | List all cached packages |
| `npx codemod@next cache clear [package]` | Clear cache for package or all |
| `npx codemod@next cache prune` | Remove old or unused cache entries |

**For detailed options and examples, see the [full CLI reference →](https://docs.codemod.com/community/cli/reference)**

## TypeScript types

A codemod package can depend on `codemod` directly: its scripts and `npx codemod` then run that
CLI, pinned to your `package.json`, and editors get the matching types for writing codemods and
workflows, the `codemod:*` modules (`codemod/workflow`, `codemod/git`, `codemod/ai`, `codemod/ast-grep`, `codemod/semantic`, `codemod/files`, `codemod/runtime`, ...)
and the per-language node types:

```bash
npm install --save-dev codemod@next
```

```json
{ "compilerOptions": { "types": ["codemod"] } }
```

Type-only imports: `codemod/ast-grep` (`SgRoot`, `SgNode`, ...) and `codemod/ast-grep/langs/<language>`. (`codemod/main` and `codemod/langs/<language>` are deprecated aliases of them.)
`@codemod.com/jssg-types` mirrors the same declarations for existing projects.

## Testing workflows

`codemod/testing` runs workflows from your test runner (`node:test`, Vitest, Bun) on a copy of a
fixture or on inline files, and compares the files they leave. TypeScript workflows run in the test
process, so breakpoints, coverage and module mocks work in their code:

```ts
import { test } from "node:test";
import { assertTree, fixtures, runWorkflow } from "codemod/testing";

for (const fixture of fixtures("tests")) {
  test(fixture.name, async () => {
    const run = await runWorkflow("workflow.ts", { target: fixture.input, params: fixture.params });
    assertTree(run, fixture.expected);
  });
}
```

`until` stops after one step and `given` replaces a step's result, to test steps on their own. See
[Testing workflows](https://docs.codemod.com/community/workflows/testing).

## Running workflows from Node.js

`codemod/host` runs a TypeScript workflow inside your Node.js or Bun process, for scripts and tools
built on codemods:

```ts
import { runWorkflow } from "codemod/host";

const report = await runWorkflow("./my-codemod", { target: "./src" });
```

Capabilities are not enforced on this host: run packages you did not write with the CLI, which runs
them sandboxed. See
[Run workflows from Node.js](https://docs.codemod.com/community/workflows/node).

## Ecosystem & Platform

The Codemod CLI is part of a larger ecosystem designed to help teams modernize code at scale:

### Open-Source Tools

- **[Codemod CLI](https://docs.codemod.com/community/cli)** (this package) – Build, test, and run codemod packages
- **[Codemod MCP](https://go.codemod.com/mcp-docs)** – Build codemods with AI assistance in your IDE
- **[Public Registry](https://go.codemod.com/registry)** – Discover and share community codemods

### Enterprise Platform Features

For teams coordinating migrations across multiple repositories:

- **[Codemod Studio](https://go.codemod.com/studio)** – AI-powered web interface for creating codemods
- **[Campaigns](https://docs.codemod.com/enterprise/campaigns)** – Multi-repo orchestration with progress tracking
- **[Insights](https://docs.codemod.com/enterprise/insights)** – Analytics dashboards for measuring migration impact
- **Private Registry** – Secure, organization-scoped codemod packages

[Learn more about the platform →](https://app.codemod.com)

## Resources

### Documentation
- **[Full Documentation](https://docs.codemod.com)** – Comprehensive guides and tutorials
- **[CLI Reference](https://docs.codemod.com/community/cli/reference)** – Detailed command documentation
- **[Codemod Packages](https://docs.codemod.com/community/workflows#package-structure)** – Learn more about codemod packages and workflows
- **[jssg Documentation](https://docs.codemod.com/community/jssg)** – JavaScript ast-grep reference

### Get Help
- **[Slack Community](https://go.codemod.com/community)** – Ask questions and share codemods
- **[GitHub Discussions](https://github.com/codemod/codemod/discussions)** – Long-form Q&A
- **[GitHub Issues](https://github.com/codemod/codemod/issues)** – Report bugs or request features

### Explore
- **[Codemod Registry](https://go.codemod.com/registry)** – Browse community codemods
- **[Codemod Studio](https://go.codemod.com/studio)** – Try creating codemods with AI
- **[Example Codemods](https://github.com/codemod/codemod/tree/main/test-codemods)** – Reference implementations

## Contributing

Contributions are welcome! Help make codemod automation better for everyone.

**Ways to contribute:**
- 🐛 Report bugs via [GitHub Issues](https://github.com/codemod/codemod/issues)
- 💡 Suggest features on [Feedback Board](https://feedback.codemod.com)
- 📝 Improve documentation
- 🔧 Submit pull requests
- 🌟 Star the repo and spread the word

Read our [Contributing Guide](https://github.com/codemod/codemod/blob/main/CONTRIBUTING.md) and [Code of Conduct](https://github.com/codemod/codemod/blob/main/CODE_OF_CONDUCT.md).

## License

MIT License - see [LICENSE](https://github.com/codemod/codemod/blob/main/LICENSE) for details.

---

<p align="center">
  <strong>Built with ❤️ by <a href="https://codemod.com">Codemod</a> and the <a href="https://github.com/codemod/codemod/graphs/contributors">open-source community</a></strong>
</p>
