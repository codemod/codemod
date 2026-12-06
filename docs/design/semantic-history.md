# Semantic history

Status: `apiDiff` and `timeline` implemented for TypeScript. Not a Mintlify page.

A queryable history of semantic changes. For each commit: the symbols added, removed, renamed
and moved; signature changes; export and public-API changes; call-graph edges gained and lost;
and dependency major bumps. Identities are followed across renames and moves, so a question
about `charge` still finds it after it became `chargeAll` in another file.

```ts
const h = history("typescript", { from: "v4.0.0", to: "HEAD" });
h.symbol("src/billing/charge.ts:charge").timeline();
h.apiDiff("v4.0.0", "v5.0.0");
h.changes({ kind: "signature", since: "30 days" });
h.coChange({ minCommits: 3 });
h.introduced({ calls: "crypto.createECDH" });
```

## What shipped: `apiDiff(from, to?, options?)`

- Core: `crates/language-javascript/src/api_diff/` (Rust, oxc).
  - `source.rs` reads a ref's files from git objects: one `git ls-tree`, one
    `git cat-file --batch`. No checkout, no temp worktree, nothing written. `to: None` reads
    the working tree.
  - `surface.rs` lists the public API:
    - the package's entry files (`exports` / `types` of the package.json) by specifier;
    - every `declare module "name"` block;
    - followed through `export *`, `export { a } from`, `export * as ns`, imports re-exported,
      and the package's own specifiers;
    - each entry has a kind, a normalized signature, overloads, type parameters, heritage,
      `@deprecated` / `@experimental`, and members (classes, interfaces, object type aliases,
      inline object return types: `symbols().definition`).
  - `diff.rs` matches and classifies (below).
- Engine: `apiDiff` in `codemod/semantic`, a read-only step (`tasks/api_diff.rs`), like
  `languageServer().format`. It is in `codemod/semantic` and not a new `codemod/history`
  module because:
  - 2.1 puts language tooling that runs as a step of the body there (`languageServer`);
  - a new module costs a module class in the build, runtime registration, an npm export and
    types for one function;
  - `codemod/history` should arrive with `history()` itself, when there is a store to query.
    `apiDiff` then becomes `history(...).apiDiff` with the same result shape, and the
    `codemod/semantic` export stays as the one-off form.
- Release gate: `cargo xtask api-diff` writes `docs/upgrade/2.0-to-2.1-api-diff.{json,md}`,
  and `cargo xtask api-diff --check` fails on a breaking change missing from the JSON. That is
  the CI hook: a breaking change has to be listed, so the upgrade kit has to look at it.

### Identity matching

In order:

1. **Exact**: (module specifier, qualified name, kind). Qualified names are container paths:
   `SgNode.definition`, `symbols().definition`, `ns.inner.fn`. Function overloads are one entry.
2. **Module renames**: a module that is gone, with at least half of its top-level names in one
   new module, maps to it; its entries are compared there.
3. **Moves**: same name and kind, another module or container. Top-level moves always pair; a
   member needs a signature likeness ≥ 0.75. A method that became a lookup property in a new
   container pairs too (`SgNode.definition()` → `symbols().definition`, scored 0.5). Between
   equal scores, the module spelled alike wins (`codemod:a` → `codemod:b`).
4. **Renames**: same module, container and kind, another name, likeness ≥ 0.8:
   - functions: the parameter/return shape without names, or an identical normalized body
     (source files);
   - containers: member-name Dice;
   - values: type-token Dice.
5. The rest is removed or added. Members of a removed, added or moved container are not
   listed one by one.

One declaration is often exported by several modules (`codemod/ai` and `codemod:ai`). Changes
with the same kind, symbol and declaration on both sides merge, listing every module. A
declaration that moved through one alias moved through all of them.

### Breaking or not

For a consumer that imports and calls the API:

- **Breaking**:
  - an export or member removed, renamed or moved;
  - a required parameter added; a parameter removed or made required; a parameter type
    narrowed (union members dropped, or `A` → `A & B`);
  - a return type widened;
  - a type parameter added without a default, removed or re-constrained;
  - any other type change.
- **Roles** come from the AST, with polarity. A type named by a parameter is an input; by a
  return type or value, an output; a parameter of a function type flips it. Roles propagate
  through members. Then:
  - a required member added to a pure input type breaks callers;
  - one added to an output, or to a class, does not.
- **Not breaking**: an optional parameter, overload, member or export added; a type alias or
  input widened; `@deprecated` added. An old overload still covered by a new one (same or
  wider parameters, extras optional) is not a break.
- **Implicit exports** (declaration files export undeclared-`export` names) are reported, but
  never as breaking.
- `experimental: true` marks changes to declarations that were `@experimental` at `from`.
  `summary.breakingStable` counts the rest.

Limits (the next precision step is the TS 7 checker that `types()` already drives):
- Types are compared as written. A conditional type that only grew a branch (`Frozen`,
  `JsonCompatible` in 2.1) shows as "changed", breaking.
- Renamed type references are not resolved: `X` → `import("m").X` reads as a change.
- `.ts` sources without return annotations have no return type. `types(lang).typeOf` could fill
  it in.

### First real use: 2.0 → 2.1

`docs/upgrade/2.0-to-2.1-api-diff.json`:

- 183 changes, 15 breaking: 2 to stable 2.0 API (`Frozen`, `JsonCompatible`: both widenings
  read as changes), 13 to `@experimental` ones.
- The breaking ones:
  - `SgNode.definition()` / `references()` → `symbols().definition` / `.references`;
  - `codemod/llm` removed, its `generate` and types now in `codemod/ai`;
  - `DefinitionKind` and `DefinitionResult` → `codemod/semantic`;
  - `DefinitionOptions` and `FileReferences` gone;
  - `SemanticAnalysis` reshaped;
  - `Edit.kind` gained `"script"`.
- Deprecations: `ForEachFileOptions.semanticAnalysis`, `Files.create`, `codemod:llm`'s
  `generate`.
- The module renames (`codemod/langs/*` → `codemod/ast-grep/langs/*`) kept deprecated aliases,
  so they list as non-breaking.

This list is what the workflow upgrade kit (`codemod workflow upgrade` and the build's
moved-export hints in `crates/workflow/src/build.rs`) must cover.

## Slice 2: `timeline(target, { from?, to? })`

The one-off workflow API is in `codemod/semantic`; the later `history()` facade is still
a design. The first-parent query starts at the newest matching file or declaration in the
range. It walks in both directions, so it can trace a symbol from its old or new path and name.
The file's own exports are tracked separately from declaration identity, including while
the declaration is private. Barrels and package entry points are not resolved by this query.

Each walk uses a literal-path Git log with old/new blob IDs, batches blob reads via the
`apiDiff` Git helper, and caches the parsed local declarations for the query. Only on a
possible transition does it inspect other changed files in the same commit. It uses Git
file renames and `apiDiff`'s shape/body similarity; tied heuristic matches don't create an
identity link. Nothing is checked out or written. See [the real-repo demo](semantic-history-timeline.md).

## Storage on top of the persistent index

The index prototypes (`~/codemod/work/index-proto`) already store facts per git blob
(`index/objects/<aa>/<blob>.<kind>.json`), so most of a commit's facts are shared with its
parent. History builds on the same store:

- **Per blob** (content-addressed, computed once): the file's API entries, as `surface.rs` makes
  them before resolution: declarations, members, signatures, doc tags, body hashes. Add its
  call edges and its imports.
- **Per commit** (keyed by commit id): only what depends on the whole tree:
  - path → blob (from `git ls-tree`, as `files.json`);
  - resolved imports (as `resolved.json`);
  - the resolved public surface;
  - its diff against each parent.
- **Incremental**: a commit whose tree changed `k` files parses only the `k` new blobs.
  - Resolution is redone for those files, or for all of them when a `package.json`, `tsconfig*`
    or the path set changed. This is the prototype's rule.
  - The surface is re-resolved only for modules whose re-export closure reaches a changed file
    (the reverse import map the index already keeps).
- **Big repos**: tags and merge commits first, then fill in between on demand.
  - Most queries (`apiDiff` between releases, "when was X introduced", bisection) start
    coarse and narrow.
  - `introduced(...)` bisects over the stored commits, and computes only what the bisection
    visits.
- **Identity across commits**: a symbol id is (first commit, module, qualified name). Each
  commit's diff carries `renamed`/`moved` pairs. A timeline follows those pairs forward and
  backward, so `h.symbol("src/billing/charge.ts:charge")` finds the same symbol by its current
  or any past name.
- **Shape**: append-only JSON per commit (`index/history/<commit>.json`) until the query layer
  needs more. Prototype B answers from memory in under 1 ms, and history facts load the same
  way.

## Next slices

1. **`coChange({ minCommits })`**: symbol pairs (not files) changed in the same commits, from the
   per-commit diffs plus body hashes, so whitespace-only edits don't count. Needs function-body
   hashes for every declaration, which `surface.rs` already computes for sources.
2. **`introduced({ calls })`**: the first commit where a call edge to the target exists.
   Bisect over stored commits with `callGraph` facts per blob. "Removed" is the same query
   reversed.
3. **Python**: the same surface from the Ruff/ty provider (`__all__`, package `__init__`
   re-exports, `typing` signatures), behind the same `apiDiff` result shape.
4. **Checker-backed comparison**: ask the TypeScript 7 checker (`ts_api.rs`) for assignability
   of old to new parameter and return types. That replaces "changed" with real
   narrowed/widened.
5. **Dependency majors**: per commit, the lockfile's resolved versions (`dependencyGraph`
   already parses them). A change of major is a `dependency` change linked to the commit.

## Consumers

- **The 2.1 CI gate**: `cargo xtask api-diff --check` in the maintenance workflow fails on an
  unlisted breaking change of `crates/cli/npm/types`. With `breakingStable`, a later gate can
  fail only on stable breaks.
- **The upgrade kit**: each `moved` / `renamed` / `removed` entry is a rewrite rule or a build
  hint. `moved` carries both specifiers and both qualified names, which is what
  `MOVED_TO_SEMANTIC`-style tables in `build.rs` are written from today by hand.
- **Library model diffs between majors**: run `apiDiff` on a library's own repo (or on its
  published `.d.ts`) between two majors to draft the migration's model. The draft lists what was
  renamed and moved, which signatures need argument changes, and what is gone.
- **Benchmark scenario mining**: `coChange` over PR chains finds symbol groups that change
  together across commits. Those are candidates for multi-step migration scenarios with a known
  ground truth (the later commit).
- **CodeScaleBench debug and incident tasks**: `timeline` plus `introduced` produce "this
  behaviour changed in commit X when Y's signature narrowed" tasks, with the answer recorded.
- **Security, "when was X introduced"**: `introduced({ calls: "crypto.createECDH" })` gives the
  commit, author and PR where a risky call first appeared, and every symbol that has reached it
  since.
- **Release notes**: the non-breaking `added` and `deprecated` entries, with their doc comments,
  are a first draft of the "new APIs" and "deprecated" sections. The breaking ones draft the
  "upgrading" section.
