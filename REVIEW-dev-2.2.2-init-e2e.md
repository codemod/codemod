# Review of dev/2.2.2-init-e2e

Reviewed on 2026-12-12. The branch is one commit, bcfd34a "fix(cli): make noninteractive init
scriptable and test offline", diffed against `origin/dev/2.2.2-integration` (398f357).

**What it does:** `codemod init <path> --no-interactive` (or any run without a terminal) no
longer fails when flags are missing. It fills in defaults:

| Flag | Default without a terminal |
|------|----------------------------|
| `--project-type` | `ast-grep-js`, with the line "Using default project type: ast-grep-js (JSSG)" |
| `--language` | `typescript` |
| `--package-manager` | `npm` |
| `--description` | `Transform legacy code patterns` |
| `--author` | `Author <author@example.com>` |
| `--license` | `MIT` |

A new `--skip-install` flag writes the files without running the package manager. Then
`package.json` has no `packageManager` pin, and the next steps say
`Run npm install in <path>`. The e2e test now scaffolds offline.

**Verdict:** I suggest merging. Every case I tried worked, and the checks are clean. I found
nothing wrong in the code. There are three notes, and the first needs a decision before
this branch and `dev/2.2.2-ai-dx` both land, because they contradict each other.

## Results at a glance

| # | Finding | Severity | Backed by |
|---|---------|----------|-----------|
| I1 | The `codemod` skill on `dev/2.2.2-ai-dx` says these flags are required; this branch makes them optional | Medium (cross-branch) | reading both branches |
| I2 | An agent or CI run now gets the placeholder author and description with no warning, and nothing stops them at publish | Low | manual run + reading |
| I3 | `codemod init . --no-interactive` fails: "Could not determine project name from path ." | Low | manual run |

## Checks

| Check | Result |
|-------|--------|
| `cargo fmt --all --check` | clean |
| `cargo clippy -p codemod --tests -- -D warnings` | clean |
| `cargo test -p codemod --test noninteractive_e2e` | 2 passed |
| `cargo test -p codemod --bin codemod init` | 20 passed |
| Manual, with stdin from `/dev/null` (no terminal) | see below |

Manual runs with the branch's binary:

| Command | Result |
|---------|--------|
| `init a1 --no-interactive --skip-install` | ast-grep-js package; `Run npm install in a1`; `workflow validate -w a1/src/workflow.ts` passes |
| `init a2 --skip-install` (no terminal, no `--no-interactive`) | same as above |
| `init w1 --workspace --no-interactive --skip-install` | workspace; `Run npm install in w1` |
| `init s1 --skill --no-interactive --skip-install` | skill package; no install step, as expected |
| `init h1 --project-type hybrid --package-manager pnpm --no-interactive --skip-install` | `Run pnpm install in h1`; no `packageManager` pin |
| `init --no-interactive` (no path) | "Path argument is required without a terminal to ask on" |
| `init . --no-interactive` | fails, see I3 |

---

## I1. The skill on `dev/2.2.2-ai-dx` says these flags are required (Medium, cross-branch)

`dev/2.2.2-ai-dx` changes the `codemod` skill (1.3.0) to say:

```text
npx codemod init <path> --no-interactive --project-type ast-grep-js --package-manager npm
  --language <language> --description "<one-line summary of the change>" --author "<author>"
  --license <license>  (this CLI requires all of these with `--no-interactive`)
...
In non-interactive `codemod init`, `--description`, `--author` and `--license` are required.
```

With this branch, none of them is required. The skill isn't wrong to pass them, since real
metadata beats placeholders. But "requires" will be false, and the MCP server's
instructions on the same `ai-dx` branch still say the opposite ("pass only user- or
task-provided metadata flags and rely on CLI defaults").

**Fix:** whichever branch lands second should change the skill's wording to something like
"Pass `--description`, `--author` and `--license` so the package doesn't ship with
placeholders", and make the MCP instructions say the same. That covers
`skills/codemod/SKILL.md`, `skills/codemod/commands/codemod.md`, their copies under
`crates/cli/src/templates/ai-native-cli/`, and `crates/mcp/src/lib.rs`.

## I2. Placeholders reach agents and CI silently (Low)

Before this branch, `codemod init foo` without a terminal stopped and listed the missing
flags. Now it writes `author: "Author <author@example.com>"` and
`description: "Transform legacy code patterns"` to `codemod.yaml` and `package.json`,
says nothing about it, and runs `npm install`. The interactive prompt offers the same
defaults, so the values aren't new. The difference is that a person sees them before
pressing Enter, and an agent doesn't.

I found no check at publish time for the placeholder author or description
(`crates/cli/src/commands/publish.rs`), so they can reach the registry.

**Fix (either one):**

```rust
// init.rs, when a default is used without a terminal
println!("Using placeholder author {DEFAULT_AUTHOR}; set it in codemod.yaml before publishing");

// publish.rs, before upload
if manifest.author == DEFAULT_AUTHOR {
    bail!("codemod.yaml still has the placeholder author; set `author` before publishing");
}
```

## I3. `init .` can't name the project (Low)

`codemod init . --no-interactive` fails with "Could not determine project name from path
.". The current directory has a name, and agents often scaffold into the folder they're in.
`--name` works around it. **Fix:** canonicalize the path before taking `file_name()`.

## Docs and changelog

- `CHANGELOG.md`: one line in the 2.2.2 block, accurate.
- `docs/community/cli/reference.mdx`: each flag's default is listed, `--skip-install` is
  documented, and the "Required in `--no-interactive` mode" notes are gone. Accurate.
- **Docs follow-up (`codemod` repo):** this branch changes user-facing CLI behavior. If the
  Mintlify pages under `docs/` repeat the old "required in `--no-interactive` mode" notes
  (for example a quickstart or CI guide for `codemod init`), they need the same change.

## Review tests

None. I found nothing in the code to back with a failing test. I1 is about wording and
needs a decision. I2 and I3 are suggestions.
