# Review of dev/2.2.2-pqc-regression

Reviewed on 2026-12-12. The branch is one commit, 5968e58 "fix(compat): code that imports
codemod/semantic keeps 2.2's module resolution", diffed against `origin/dev/2.2.2-integration`
(398f357).

**What it does:** in 2.1 compatibility mode (a package whose `codemod.yaml` has no `engine`, or
one below 2.2), modules are resolved the way 2.1 did, where `./verify.js` does not find
`verify.ts`. That lost every caller that a TypeScript file reaches through a `.js` import, which
is how `@codemod/pqc-audit@2.0.1` lost its RSA and EdDSA findings. The branch keeps 2.2's
resolution when the code imports `codemod/semantic`:

```rust
// crates/workflow/src/api_compat.rs
pub fn resolves_modules_as_2_1(compat: bool, code: &str) -> bool {
    // matches `from "codemod/semantic"`, `import("codemod/semantic")`, and `codemod:semantic`
    compat && !SEMANTIC.is_match(code)
}
```

`code` is the callback's module text in `workflow run` (with the analyses that its relative
helpers import, which the build appends), and only the entry file's text in `jssg run` and
`jssg test`.

**Verdict:** I suggest merging, with one fix first. The direct case pqc-audit hit is fixed:
an RSA wrapper called from a test through `../src/rest.js`, and an Ed25519 check called through
`./verify.js`, both come back. But the decision rests on reading import text, and three ways of
reaching `codemod/semantic` still get 2.1 resolution and lose callers with no error. P1 is the
one I'd fix before release, because `jssg test` is how authors check a transform and it now
disagrees with `workflow run`.

## Results at a glance

| # | Finding | Severity | Backed by |
|---|---------|----------|-----------|
| P1 | `jssg run` and `jssg test` only read the entry file, so a transform whose helper imports `codemod/semantic` gets 2.1 resolution there and 2.2 in `workflow run` | Medium | failing test + manual runs |
| P2 | A helper imported by package name (`node_modules/…`, a workspace package) is not followed, so its callers are still lost | Medium | failing test + manual run |
| P3 | `import * as semantic from "codemod/semantic"` used as `semantic["callGraph"]` (or passed around) is not seen as using an analysis | Low | failing test + manual run |

The three failing tests are in `review-2.2.2-branches/pqc-regression.patch`
(`crates/cli/tests/review_compat_semantic_resolution.rs`). Each expects the right answer:

```json
{"assertEd25519PublicKey":["src/install.ts:3"],"signParams":["test/rest.test.ts:4"]}
```

## Checks

| Check | Result |
|-------|--------|
| `cargo fmt --all --check` | clean |
| `cargo clippy -p codemod-workflow -p codemod --tests -- -D warnings` | clean |
| `cargo test -p codemod-workflow api_compat` | 4 passed |
| `cargo test -p codemod-workflow --test compat` | 49 passed |
| `cargo test -p codemod --test review_compat_semantic_resolution` (added) | 3 failed, as expected |

## Manual runs

The target has the two pqc-audit shapes: `test/rest.test.ts` calls `signParams` (an RSA
`createSign` wrapper) through `../src/rest.js`, and `src/install.ts` calls
`assertEd25519PublicKey` through `./verify.js`. The package has no `engine`, so it runs in
compatibility mode. "Right" means both callers are found.

| How the workflow reaches `codemod/semantic` | integration (398f357) | this branch |
|---|---|---|
| imports it in the workflow file | empty | right |
| through a relative helper (`./lib/reach.ts`) | empty | right |
| through a helper imported by package name | empty | **empty** |
| through a namespace import used as `semantic["callGraph"]` | empty | **empty** |
| workflow.yaml `js-ast-grep` step with `semantic_analysis: workspace` | empty | right |
| `jssg run`, call in the entry file | none, none | right |
| `jssg run`, call in a relative helper | none, none | **none, none** |
| `jssg test` (snapshot dir, 4 files), call in the entry file | 2 of 4 fail | 4 of 4 pass |
| `jssg test` (snapshot dir, 4 files), call in a relative helper | 2 of 4 fail | **2 of 4 fail** (callers "none") |

With `engine: "2.2"` in `codemod.yaml`, the package-name and namespace variants are right on this
branch, so those losses come from the compatibility decision, not from the lookups.

## P1. `jssg run` and `jssg test` decide from the entry file alone

`workflow run` follows a callback's relative imports to see whether they use an analysis.
`jssg run` and `jssg test` read only the file you pass:

```rust
// crates/cli/src/commands/jssg/run.rs (this branch)
let resolution_2_1 = codemod_workflow::api_compat::resolves_modules_as_2_1(
    compat_mode,
    &std::fs::read_to_string(js_file_path).unwrap_or_default(), // entry file only
);
```

So this transform gets 2.2 resolution in a workflow, and 2.1 in `jssg run` and `jssg test`:

```ts
// scripts/codemod.ts
import { callersOf } from "./lib/reach.ts"; // reach.ts imports codemod/semantic
export default function transform(root) {
  // ... appends "// signParams <- " + callersOf(fn)
}
```

```text
$ codemod jssg run scripts/codemod.ts --language typescript --target T --semantic-workspace T
src/rest.ts: // signParams <- none          (workflow run finds test/rest.test.ts:4)
```

An author who writes a snapshot test with `jssg test` will record "none" as the expected
answer, and the test passes while the package is wrong. The fix is to use the same check
`workflow run` uses, which follows relative imports (`helper_analyses` / `imported_text` in the
build), for the jssg entry file too. Failing test:
`review_jssg_run_resolves_as_workflow_run_does_for_a_helper_that_imports_codemod_semantic`.

## P2. Helpers imported by package name are not followed

The build follows relative specifiers only. A shared helper package is a common way to reuse
semantic code across codemods:

```ts
// workflow.ts
import { callersOf } from "reach-helper"; // node_modules/reach-helper/index.ts imports codemod/semantic
```

This runs with 2.1 resolution, and both callers are missing. Failing test:
`review_a_helper_package_that_imports_codemod_semantic_keeps_2_2_resolution`.

A simpler rule would avoid P2 and P3: keep 2.2 resolution whenever a compat-mode run actually
calls an analysis (the provider knows when `callGraph`, `dataflow` and the others are first
used), not when the source text says so. 2.1 packages never call them, so nothing they rely on
changes.

## P3. A namespace import that doesn't spell `ns.callGraph(`

```ts
// lib/reach.ts
import * as semantic from "codemod/semantic";
const { callers } = semantic["callGraph"]("typescript");
```

The build only counts a namespace import when `semantic.callGraph(` appears literally, so this
helper keeps 2.1 resolution. Rare in hand-written code, but bundled or generated helpers write
it this way. Failing test:
`review_a_helper_that_uses_a_semantic_namespace_keeps_2_2_resolution`. The rule suggested under
P2 fixes this too.

## What I couldn't check

- **The real `@codemod/pqc-audit@2.0.1`.** `app.codemod.com` and `registry-cdn.codemod.com` are
  refused from this machine, so I couldn't download it. The registry metadata loaded, but not
  the source. Whether 2.0.1 gets its findings back depends on how its workflow reaches
  `codemod/semantic`: directly or through a relative helper, yes; through a package or a
  namespace, no. The fixture above reproduces both of its lost shapes.
- I didn't search published packages for helpers imported by package name, because registry
  sources can't be fetched from here.

## Docs

The branch updates `changelog.mdx` and `upgrade-from-1x.mdx`. If P1 is fixed, the upgrade page
can say `jssg test` resolves the same way as `workflow run`.
