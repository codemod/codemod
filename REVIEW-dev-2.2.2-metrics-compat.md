# Review of dev/2.2.2-metrics-compat

Reviewed on 2026-12-12. The branch is one commit, b9dc021 "feat(jssg): codemod:metrics works
again in 2.1 compatibility mode", diffed against `origin/dev/2.2.2-integration` (398f357).

**What it does:** codemod 1.x's `codemod:metrics` module comes back in 2.1 compatibility mode.
Per the changelog, 296 public registry packages import it.

```ts
import { useMetricAtom } from "codemod:metrics";
const calls = useMetricAtom("calls");
calls.increment({ arg: "1" });      // labels, optional amount
calls.getEntries();                 // [{ cardinality: { arg: "1" }, count: 1 }]
```

- `jssg test` adds the counts up across a case's files and checks them against the case's
  `metrics.json`, as 1.x did. It writes the snapshot when it's missing, fails on a mismatch
  or a stale snapshot, and rewrites it with `--update-snapshots`.
- `jssg run` puts the counts in the browser report's `metrics`.
- The first use in a run prints a deprecation notice naming the package.
- 2.2 mode still refuses the import.

**Verdict:** I suggest merging after one fix. `jssg test` behaves as 1.x did, and the checks
are clean. `jssg run` lost 1.x's printed "Metrics:" table, though, so a package that only
counts (the usual metrics package) shows its counts nowhere unless `--report` is passed
(M1). The rest are small.

## Results at a glance

| # | Finding | Severity | Backed by |
|---|---------|----------|-----------|
| M1 | `jssg run` shows a counting-only 1.x package's counts nowhere without `--report` | Medium | failing e2e test + manual run |
| M2 | `jssg test` lists each case's metrics check as a second test (2 tests for 1 case) | Low | manual run |
| M3 | Labels are coerced with `String(value)`; 1.x threw for a non-string | Low (note) | reading |
| M4 | The MCP `run_jssg_tests` tool doesn't use compatibility mode, so these packages still fail there | Low (existed before) | reading |

What works: a 1.x package counts in `jssg test`, the snapshot is written, checked, and
rewritten as in 1.x, and the notice is printed once per run. The JSON matches 1.x's
(labels sorted, then counts). A negative amount now clamps to 0, where 1.x wrapped
around to a huge number. Importing the module in 2.2 mode is still an error.

## Checks

| Check | Result |
|-------|--------|
| `cargo fmt --all --check` | clean |
| `cargo clippy -p codemod-sandbox -p butterflow-core -p codemod --tests -- -D warnings` | clean |
| `cargo test -p codemod-sandbox --lib -- v1_metrics compatibility_mode` | 2 passed |
| `cargo test -p codemod --test jssg_test_v1_metrics` | 3 passed |
| `cargo test -p codemod --bin codemod jssg` | 20 passed |
| `cargo test -p codemod --test review_jssg_run_v1_metrics` | the review test fails as described in M1 |
| Manual: `jssg test` and `jssg run --no-interactive` with `--compat 2.1` on a standalone transform | M1 and M2 seen |

---

## M1. `jssg run` drops 1.x's "Metrics:" table (Medium)

- **Where:** `crates/cli/src/commands/jssg/run.rs:593-621`.
- **What:** 1.x ended `jssg run` like this (`652c16d^:crates/cli/src/commands/jssg/run.rs`):

  ```rust
  if should_show_report(args.report, args.no_interactive, &metrics_data, files_modified) {
      serve_report(report).await?;          // browser
  } else {
      print_metrics(&metrics_data);         // "Metrics:\n  calls:\n    arg=1: 2"
  }
  ```

  The branch only adds the counts to the report:

  ```rust
  if should_show_report(args.report, args.no_interactive, files_modified) {
      report.metrics = report_metrics(&v1_metrics);
      serve_report(report).await?;
  }                                         // no else
  ```

  `should_show_report` is false without a terminal, and it skips the prompt when no file
  changed. A metrics package counts and changes nothing, so its run ends with "Done" and no
  numbers, in CI and at a terminal alike. 1.x also counted metrics when deciding whether to
  offer the report. That check is gone too.

  Seen with the branch's binary:

  ```
  $ codemod jssg run x.ts --language typescript --target t --no-interactive --compat 2.1
  Running x.ts in 2.1 compatibility mode. ...
  x.ts: Deprecated: codemod/metrics — use return { edit, data } ...
  ✨ Done in 0.011s
  ```

- **Failing test:** `review_jssg_run_shows_what_a_1x_package_counted` in
  `crates/cli/tests/review_jssg_run_v1_metrics.rs`. It runs a counting-only package with
  `--no-interactive` and expects `calls` and `arg=1: 2` on stdout.
- **Fix:** print the table when the report isn't shown, as 1.x did. Also offer the report
  when something was counted:

  ```rust
  let counted = !v1_metrics.get_all().is_empty();
  if should_show_report(args.report, args.no_interactive, files_modified.max(counted as usize)) {
      ...
  } else {
      print_v1_metrics(&v1_metrics);   // 1.x's print_metrics: sorted by count, "k=v: n"
  }
  ```

## M2. The metrics check is listed as a second test (Low)

For one case with a `metrics.json`, `jssg test` prints:

```
test c               ... ok
test c: metrics.json ... ok
test result: ok. 2 passed
```

That's fine to read, but the count no longer matches the number of cases, which can surprise
scripts or CI that compare counts between versions. If that's intended, a line in the
changelog would help.

## M3. Labels are coerced to strings (Low, note)

`increment({ n: 3 })` now counts under `n: "3"`. 1.x threw (`value.get::<String>()` on a
number). Every package that worked on 1.x behaves the same, so this only makes more code
run. I mention it so it's a choice, not an accident.

## M4. MCP `run_jssg_tests` doesn't use compatibility mode (Low, existed before)

The MCP server's `jssg_test` handler calls `execute_codemod_with_quickjs` without a
compatibility setting, so these packages still fail to load there. An agent that tests
through MCP rather than the CLI gets "module not found". This wasn't introduced by the
branch, but the branch is the natural place to fix it.

## Docs and changelog

- `CHANGELOG.md` (2.2.2 block), `docs/community/jssg/metrics.mdx` and
  `docs/community/workflows/changelog.mdx` say "`jssg run` lists them in its report".
  That's true only with `--report` or at a terminal after the prompt. Update them with M1.
- **Docs follow-up (`codemod` repo):** user-facing. If the Mintlify upgrade-from-1.x page
  lists `codemod:metrics` as removed, it should say it works in compatibility mode,
  deprecated.

## How to run the review test

```bash
git apply review-2.2.2-branches/metrics-compat.patch
cargo test -p codemod --test review_jssg_run_v1_metrics
```
