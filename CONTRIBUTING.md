# Contributing to Codemod

Thank you for your interest in contributing to Codemod! This guide will help you get started.

This repository contains **Codemod's open-source tooling**: the CLI and core libraries that power code migrations, framework upgrades, and large-scale changes. We welcome contributions from the community to help make code modernization accessible to everyone.

> **Note:** This repository focuses on the open-source CLI and core libraries. Codemod platform (web app) is part of Codemod's enterprise features and is maintained by the Codemod core team.

## Table of Contents

- [Code of Conduct](#code-of-conduct)
- [Ways to Contribute](#ways-to-contribute)
- [Getting Started](#getting-started)
- [Development Setup](#development-setup)
- [Project Structure](#project-structure)
- [Making Changes](#making-changes)
- [Testing](#testing)
- [Submitting Changes](#submitting-changes)
- [Releasing the CLI](#releasing-the-cli)
- [Getting Help](#getting-help)

## Code of Conduct

This project follows our [Code of Conduct](./CODE_OF_CONDUCT.md). By participating, you are expected to uphold this code.

## Ways to Contribute

We welcome contributions in several areas:

### 📚 Documentation

Help improve our documentation (`docs/`) to make Codemod more accessible:

- **Documentation improvements** – Fix typos & inaccuracies, clarify explanations, add examples
- **Tutorials and guides** – Share your knowledge with the community

### 🛠️ Tooling

> We especially welcome bug fixes and moderate improvements to existing tooling. Drastic changes to user experience or major feature additions typically require broader alignment, as they affect many users and workflows—these are often discussed with the core team internally first.  
>
> If you have a cool new idea or want to explore bigger changes, please **ping us in the [community channel](https://codemod.com/community)** before submitting a PR. We’d love to chat and help shape the direction together!

Help improve the core tools that power Codemod:

#### CLI (`crates/cli/`)

The Rust-based CLI is the heart of Codemod. Contributions welcome for:

- New features and commands
- Performance improvements
- Bug fixes
- Better error messages and user experience


#### JSSG & workflows (`crates/core/`, `crates/codemod-sandbox/`)

The workflow engine and JavaScript ast-grep execution:

- **Workflow engine** (`crates/core/`) – Core execution engine improvements
- **JSSG execution** (`crates/codemod-sandbox/`) – JavaScript/TypeScript codemod execution
- **Workflow features** – New step types, better error handling, performance optimizations

#### Codemod MCP (`crates/mcp/`)

The Model Context Protocol server for AI-powered codemod creation:

- **MCP tools** – New analysis and transformation tools
- **AI improvements** – Improvements to AI-powered codemod generation
- **IDE support** – Better integration with AI-powered IDEs

### 📦 Registry

The best way to contribute to the registry is by **publishing codemods**:

- **Publish codemods** – Share your transformations with the community
- **Improve existing codemods** – Submit improvements to community codemods
- **Document codemods** – Help others discover and use codemods effectively

Learn more about publishing codemods in the [Registry documentation](https://docs.codemod.com/enterprise/registry).

[Explore Codemod Registry ->](https://codemod.com/registry)

## Getting Started

### Prerequisites

- **Node.js** >= 24.x
- **pnpm** >= 10.x
- **Rust** (latest stable) – for CLI and core development

## Development Setup

### Run Documentation Local Server

```bash
# Install Mintlify CLI
npm i -g mint

# Run documentation site (in docs/)
mint dev
```

### Install Dependencies

```bash
# Install Node.js dependencies
pnpm install

# Rust dependencies are automatically managed by Cargo
# No separate installation needed
```

### Build the Project

```bash
# Build the Rust CLI (from project root)
cargo build --release

# Or build specific crates
cargo build --release --package codemod
cargo build --release --package codemod-sandbox
```

### Test the CLI

```bash
# Build the CLI
cargo build --release --package codemod --bin codemod

# Test CLI commands
./target/release/codemod --help
./target/release/codemod workflow --help
./target/release/codemod jssg --help
```

### Check compatibility with existing codemods

Changes to the workflow engine, the JSSG runtime or the `workflow.yaml` translation can change what existing codemods do. Before releasing them, run codemod packages' fixtures with the released CLI and your build, and compare:

```bash
# The released CLI to compare against (macOS arm64 shown)
npm pack @codemod.com/cli-darwin-arm64@latest && tar xzf codemod.com-cli-darwin-arm64-*.tgz

node scripts/compat-sweep.mjs --old package/codemod --new target/release/codemod \
  --corpus ~/src/codemods --upgrade --out .compat
```

`--corpus` is any directory of codemod packages with `tests/` fixtures (repeat it for several). For every fixture, the sweep runs the package's workflow with both CLIs and compares the files left, the run status, the metrics and the transforms' warnings, and checks each against the fixture's `expected/` files. `--upgrade` also converts each package with `codemod workflow upgrade` and checks the `workflow.ts` gives the same result as the `workflow.yaml`. Read `.compat/summary.md` for the differences; each run's output is under `.compat/runs/`. `--filter <text>` and `--exclude <text>` pick fixtures by id, and `--retry .compat/report.json` re-runs only the ones that differed (write it to another `--out`).

Packages need their dependencies installed (`pnpm install` in the package) for fixtures that import them; without them both CLIs fail, and the released one may hang until `--timeout`.

## Project Structure

This monorepo contains the open-source Codemod CLI and core libraries:

### Core Components

- **`crates/cli/`** – Main Rust-based CLI
- **`crates/core/`** – Workflow engine (butterflow-core)
- **`crates/codemod-sandbox/`** – JavaScript/TypeScript execution sandbox for JSSG
- **`crates/mcp/`** – Model Context Protocol server for AI-powered codemod creation
- **`crates/models/`** – Workflow models and data structures
- **`crates/runners/`** – Container runners (Docker, Podman)
- **`crates/state/`** – Workflow state management
- **`crates/telemetry/`** – Telemetry and analytics

### Semantic Analysis

- **`crates/language-core/`** – Language provider core abstractions
- **`crates/language-javascript/`** – JavaScript/TypeScript semantic analysis
- **`crates/language-python/`** – Python semantic analysis
- **`crates/semantic-factory/`** – Semantic analysis factory
- **`crates/llrt-capabilities/`** – LLRT capabilities module

### Testing

- **`crates/testing-utils/`** – Shared testing utilities for Rust crates

### Shared Packages

- **`crates/cli/npm/types/`** – TypeScript types for codemods and workflows, shipped in the `codemod` npm package (`packages/jssg-types/` mirrors them as `@codemod.com/jssg-types`)
- **`packages/jssg-utils/`** – Utility functions for JSSG codemods
- **`packages/tsconfig/`** – Shared TypeScript configuration
- **`packages/codemod-utils/`** – Public utilities for codemod authors
- **`packages/utilities/`** – Internal shared utilities

### Applications

- **`docs/`** – Documentation website (Mintlify)

## Making Changes

### Development Workflow

1. **Make your changes** in the appropriate directory
2. **Write or update tests** for your changes
3. **Run tests** to ensure everything passes
4. **Lint your code**:
   ```bash
   # TypeScript/JavaScript
   pnpm lint
   pnpm format
   
   # Rust
   cargo fmt --check
   cargo clippy
   ```
5. **Format your code**:
   ```bash
   # TypeScript/JavaScript
   pnpm lint:fix
   pnpm format:fix
   
   # Rust
   cargo fmt
   ```

### Code Style

- **TypeScript/JavaScript**: We use [oxlint](https://oxc.rs/docs/guide/usage/linter) for linting and [oxfmt](https://oxc.rs/docs/guide/usage/formatter) for formatting
- **Rust**: We use `rustfmt` (configured in `rustfmt.toml`) and `clippy`
- **Documentation**: Follow existing patterns and use clear, concise language
- Write clear, self-documenting code
- Add comments for complex logic

## Testing

### Run Tests

```bash
# Run all Rust tests
cargo test

# Run tests for a specific crate
cargo test --package codemod-sandbox
cargo test --package butterflow-core
```

### Writing Tests

- Write tests for new features and bug fixes
- Aim for good test coverage
- Use descriptive test names
- Test both happy paths and edge cases
- For CLI changes, test the actual command execution

### Testing CLI Changes

```bash
# Build the CLI
cargo build --release --package codemod --bin codemod

# Test a command
./target/release/codemod workflow validate -w path/to/workflow.yaml
./target/release/codemod jssg run script.js --target ./test-dir
```

## Submitting Changes

### Before Submitting

1. **Update documentation** if you've changed functionality
2. **Add a changelog note** in [`.changelog/`](./.changelog/README.md) if CLI users will notice the change
3. **Ensure all tests pass**
4. **Ensure linting passes**
5. **Rebase on latest main**:
   ```bash
   git fetch upstream
   git rebase upstream/main
   ```

### Commit Messages

We use [Conventional Commits](https://www.conventionalcommits.org/):

- `feat:` for new features
- `fix:` for bug fixes
- `docs:` for documentation changes
- `refactor:` for code refactoring
- `test:` for test changes
- `chore:` for maintenance tasks
- `perf:` for performance improvements

Examples:
```
feat(cli): add support for custom workflow paths
fix(jssg): handle edge case in TypeScript parsing
docs: update CLI reference with new commands
```

### Pull Request Process

1. **Push your branch** to your fork:
   ```bash
   git push origin feature/your-feature-name
   ```

2. **Create a Pull Request** on GitHub:
   - Use a clear, descriptive title
   - Fill out the PR template
   - Link any related issues
   - Describe what changes you made and why

3. **Respond to feedback**:
   - Address review comments
   - Make requested changes
   - Keep the discussion constructive

### PR Checklist

- [ ] Code follows the project's style guidelines
- [ ] Tests pass locally
- [ ] Documentation updated (if needed)
- [ ] Commit messages follow Conventional Commits
- [ ] Changes are focused and atomic
- [ ] No breaking changes (or clearly documented)

## Contributing to Specific Areas

### CLI Development

The CLI is written in Rust. Key areas:

- **Commands** (`crates/cli/src/commands/`) – Add new commands or improve existing ones
- **Workflow execution** (`crates/cli/src/workflow_runner.rs`) – Workflow execution logic
- **Engine integration** (`crates/cli/src/engine.rs`) – Integration with execution engines

### Workflow Engine

The workflow engine (`crates/core/`) orchestrates multi-step codemod execution:

- **Execution logic** – How workflows are parsed and executed
- **Step types** – Support for new step types
- **Error handling** – Better error messages and recovery

### JSSG

JavaScript ast-grep execution (`crates/codemod-sandbox/`):

- **Execution engine** – JavaScript/TypeScript code execution
- **Module resolution** – Better handling of imports and dependencies
- **TypeScript support** – Enhanced TypeScript parsing and transformation

### Documentation

Documentation is in `docs/`:

- **MDX files** – Documentation content
- **Examples** – Code examples and snippets
- **Images** – Screenshots and diagrams

## Releasing the CLI

Publishing `codemod` to npm is a maintainer task. Follow [RELEASING.md](./RELEASING.md).

The default stable path is: land the code on `main` with its [changelog notes](./.changelog/README.md), run the **Version Bump** workflow with the new version, then merge the PR titled `chore(bump): Bump codemod crates version to vX.Y.Z`. That PR carries the dated changelog entries, written from the notes. The merge tags `codemod-cli@X.Y.Z` and starts **Cargo Release**. The **NPM Release** workflow on `main` publishes Changesets packages such as `@jssg/utils`. CLI packages stay ignored in `.changeset/config.json`, so that workflow is not the CLI publish.

## Getting Help

- **Documentation**: [docs.codemod.com](https://docs.codemod.com)
- **Community Slack**: [codemod.com/community](https://codemod.com/community)
- **GitHub Issues**: For bug reports and feature requests

## Contribution Terms

By submitting a contribution to this project, you agree that:

- You own or are authorized to contribute the submitted material.
- You grant Codemod and its successors and assigns a perpetual, worldwide, non-exclusive, royalty-free, irrevocable, transferable and sublicensable copyright license to use, reproduce, modify, distribute, commercialize and relicense your contribution under any licensing terms.
- You grant the patent rights specified in Section 3 of the Apache License 2.0.
- You have obtained any necessary permissions from your employer or other rights holders.
- You retain copyright ownership of your contribution.
- Your contribution is provided without warranties.

Contributions to this repository remain available under the project's open-source license.

## Thank You! 🎉

Thank you for contributing to Codemod! Your contributions help make code modernization accessible to everyone. Whether you're fixing a typo, adding a feature, or publishing a codemod to the registry, every contribution makes a difference.