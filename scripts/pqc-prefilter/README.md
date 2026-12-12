# pqc-audit prefilter patch

A ready patch for `@codemod/pqc-audit` 2.0.1 (not published): `--param prefilter=on`
keeps the audit's semantic steps to the files that can hold a finding, using
`forEachFile({ semanticScope: "selection" })` (codemod 2.2.2+, an older engine
rejects the option). Measurements and the reasoning are in `PREFILTER.md` on
`dev/2.2.2-pqc-prefilter`.

What the patched workflow does with `prefilter=on`:

- Step `2b` reads the code files (`.ts/.tsx/.mts/.cts/.js/.cjs/.mjs/.jsx/.rs/.py`)
  and picks the **candidates**: a file that imports a modeled module, uses a
  public-key API token, or has a scan-crypto candidate line (step 2). Minified
  bundles (`*.min.js`, or a line over 5,000 characters in a file over 100 KB) are
  left out of the semantic steps.
- It takes the **closure**: importers 2 hops out and imports 1 hop out, by a regex
  import graph. If that fits the budget (`--param prefilterBudget`, 3000 files),
  the semantic steps get the closure (lossless on every repo measured), else the
  candidates alone (lossless on every repo measured, but a wrapper call site or
  caller in a file with no crypto-looking text would be missed).
  `--param prefilterHops=0|2` forces one.
- 3-pre gets the framework files (Express, Hono, Next.js, Koa hints); 3, 3d-pre,
  3d and 3e get the chosen files. All of them run with `semanticScope: "selection"`.
  JS/TS tests are handed to 3-pre and 3 and skipped by the callbacks, so wrapper
  call sites in tests are still seen.
- The choice is recorded: `coverage.prefilter` in `findings.json`, and a line
  under "What this audit does not do" in `REPORT.md`.

## Files

- `prefilter-core.js`: candidate predicate and import-graph closure, no dependencies.
- `patch-workflow.mjs`: `node patch-workflow.mjs <2.0.1 workflow.ts> <out workflow.ts>`.
- `measure.mjs`, `bigfiles.mjs`: candidate/closure counts and large or minified files of a clone.
- `run.sh`, `compare.mjs`, `table.mjs`: one capped audit in a systemd scope (Linux), findings
  diff between two runs, and the results table. They expect a scratch dir with `node/`,
  `pkg/` (the 2.0.1 package), `clones/<owner>__<repo>`, and the built `codemod` at
  `../target/own/release/codemod` (or `BIN=...`).

```sh
node patch-workflow.mjs pkg/workflow.ts pkg-pf/workflow.ts && cp pkg/codemod.yaml pkg-pf/
./run.sh base <repo> pkg
./run.sh pf <repo> pkg-pf --param prefilter=on
node compare.mjs base pf <repo>
```
