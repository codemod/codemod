# tree-sitter-typescript (patched)

The TypeScript and TSX grammars the engine parses with: upstream
[tree-sitter-typescript](https://github.com/tree-sitter/tree-sitter-typescript)
**0.23.2** (the latest release) with `patches/codemod.patch` applied to
`common/define-grammar.js`. The root `Cargo.toml` swaps it in for the
crates.io release with `[patch.crates-io]`, so ast-grep, JSSG and every other
crate that links `tree-sitter-typescript` gets these parsers.

## What the patch changes

- **Generic calls after an operator.** `await post<T>(x)`, `!f<T>(x)`,
  `a + f<T>(x)` parsed as a call of `await post` / `!f` / `a + f`
  (`call_expression` with an `await_expression` as its `function`). Now the
  operator wraps a `call_expression` whose `function` is `post` / `f`, as in
  TypeScript. A generic call whose function is a primary expression gets a
  dynamic precedence of 1; `new C<T>(x)` gets 2 so it stays a `new_expression`.
  Not upstream yet.
- **`using` declarations** (`using x = f()`, `await using x = f()`,
  `for (using x of xs)`), as a `using_declaration` node, the shape upstream
  [#357](https://github.com/tree-sitter/tree-sitter-typescript/pull/357) takes
  from tree-sitter-javascript 0.25 (only this part of that PR; no JavaScript
  grammar bump). Upstream 0.23.2 read `using x = f()` as an assignment and
  turned `using(x)` and `function using() {}` callers into `ERROR`; `using` is
  now an identifier everywhere else.
- **`export type * from "m"`** and **`export type * as ns from "m"`**, from
  upstream [#360](https://github.com/tree-sitter/tree-sitter-typescript/pull/360)
  (same tree as [#358](https://github.com/tree-sitter/tree-sitter-typescript/pull/358)).

Known gap: `a < b && c > (d)` reads as a generic call (`b && c` lexes as two
`&` in a type), where TypeScript reads comparisons. It did not show up in the
4,000 TypeScript files the patch was checked on.

`await f<T>` without a call still parses as `instantiation_expression(await f)`,
as upstream does.

## Regenerating

`./regenerate.sh` clones upstream at `v0.23.2`, applies the patch, regenerates
both parsers with **tree-sitter-cli 0.24.4** (upstream's pinned version),
runs upstream's corpus tests and copies the results here. Needs git and
Node.js. After editing `common/define-grammar.js`, run
`./regenerate.sh --update-patch` first.

When upstream releases these fixes, drop this directory and the
`[patch.crates-io]` entry.
