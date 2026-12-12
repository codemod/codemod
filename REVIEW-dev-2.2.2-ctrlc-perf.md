# Review of dev/2.2.2-ctrlc-perf

Reviewed on 2026-12-12. The branch is four commits on 418e560:

| Commit | What it does |
|--------|--------------|
| e6f7c29 | `files.list` leaves out files `.gitignore` ignores, "as forEachFile does" |
| ebe7bb2 | semantic lookups stop re-parsing, re-reading and rescanning per answer |
| dfd358c | Ctrl-C stops a run promptly and exits 130; a second Ctrl-C quits at once |
| a102c52 | changelog and docs |

The branch is not rebased on `origin/dev/2.2.2-integration` (398f357), which is 22 commits
ahead of its base. A trial merge conflicts only in `docs/community/workflows/changelog.mdx`, and
the merged tree builds.

**Verdict:** the Ctrl-C and performance commits are ready. I suggest fixing C1 in the
`files.list` commit before release. The `.gitignore` default is right for `node_modules` and
build output, but as written it also drops ignored files that the glob names on purpose, such
as `.env.local`, with no error and no way to opt back in yet. `forEachFile` keeps those files,
so the commit's claim that `files.list` now matches it is not true for them.

## Results at a glance

| # | Finding | Severity | Backed by |
|---|---------|----------|-----------|
| C1 | `files.list` drops ignored files that its glob names, which `forEachFile` keeps; `files.exists` still says they exist | Medium to High | failing test + measured on a real app |
| C2 | A pause now exits 130 instead of 1 (also on SIGTERM, where 143 is the usual code) | Low | manual run |
| C3 | Branch is 22 commits behind integration; one changelog conflict | Low | trial merge |

The failing test is in `review-2.2.2-branches/ctrlc-perf.patch`
(`review_list_finds_an_ignored_file_its_glob_names_as_for_each_file_does` in
`crates/codemod-sandbox/src/sandbox/engine/target_files.rs`).

## Checks

| Check | Result |
|-------|--------|
| `cargo fmt --all --check` | clean |
| `cargo clippy` (sandbox, workflow, cli, with tests) `-D warnings` | clean |
| `cargo test -p codemod-sandbox` | 156 passed, 1 failed (the review test) |
| `cargo test -p codemod-sandbox target_files` | 4 passed, 1 failed (the review test) |
| `cargo test -p codemod --test control_e2e` (Ctrl-C tests) | passed |
| `cargo test -p language-javascript` | passed |
| Trial merge into 398f357 + `cargo build -p codemod` | one conflict (changelog.mdx), builds |

## C1. `files.list` drops ignored files its glob names

**How much it drops on a real app.** I took `demos/canvas-ui` from dataflow-handoff, ran
`pnpm install --frozen-lockfile` and `pnpm build`, and added `apps/web/.env.local` (every demo
app's `.gitignore` ignores `.env` and `.env.local`). Then a step returned
`files.list(...).length`:

| Call | before (418e560) | this branch |
|------|------------------|-------------|
| `files.list("**/*")` | 8,759 | 189 (8,570 fewer: 8,565 in `node_modules`, 4 in `apps/web/dist`, and `apps/web/.env.local`) |
| `files.list("**/.env*")` | `["apps/web/.env.local"]` | `[]` |
| `files.list("apps/web/.env.local")` | 1 | **0** |
| `files.exists("apps/web/.env.local")` | true | true |
| `forEachFile({ include: ["**/.env*"] })` | selects 1 file | selects 1 file |

The `node_modules` and `dist` drops are what the change is for, and they are a big win (the walk
used to take minutes on large repos). The `.env.local` drop is the problem.

**Why `forEachFile` keeps it and `files.list` doesn't.** `forEachFile` turns its include globs
into ignore overrides, so a glob that names an ignored file selects it. `files.list` walks with
the `.gitignore` rules and matches the glob afterwards, so an ignored file never reaches the
match:

```rust
// target_files.rs, this branch
let mut walk = ignore::WalkBuilder::new(&self.root);
walk.standard_filters(false).git_ignore(true) /* ... */;
for entry in walk.build() {
    // `.env.local` was already skipped by the walk; the glob never sees it
    if glob.is_match(relative) { paths.insert(slash(relative)); }
}
```

**What breaks.** A CRA-to-Vite codemod renames `REACT_APP_` variables to `VITE_` in every env
file:

```ts
import { files } from "codemod/files";
for (const path of files.list("**/.env*")) {
  // before: .env, .env.local, .env.production.local
  // now:    .env only. The local files keep REACT_APP_ names, and the app
  //         reads undefined for them at run time. The run reports success.
}
```

The same holds for anything a project keeps out of git but a codemod should still touch:
`.env*.local`, `*.local.json`, a generated `next-env.d.ts`, local `docker-compose.override.yml`.
And `files.exists(p) === true` followed by `files.list(p)` returning `[]` is confusing on its
own.

`workflow upgrade` rewrites `fs` file discovery into `files.list` (per `migrate.mdx`), so
packages upgraded from 2.1 get this behavior without choosing it.

**Suggested fix.** Build the walk the way `forEachFile` does: core's `file_walker` with the glob
as an override, so ignored directories are still pruned (keeping the speedup), but a glob that
names an ignored file still finds it. The review test expects exactly that:

```rust
assert_eq!(files.list("**/.env*").unwrap(), [".env.example", "apps/web/.env.local"]);
assert_eq!(files.list("apps/web/.env.local").unwrap(), ["apps/web/.env.local"]);
```

With overrides, `files.list("**/*")` still leaves out `node_modules`, so the 8,759 to 189 win
stays. If the opt-in you mentioned lands in the same release, it could cover the rest
(`files.list(glob, { ignored: true })`). A changelog line saying `files.list` changed in a
patch release would help authors who rely on it.

## C2. Ctrl-C now exits 130

What I ran: a 1,500-file `forEachFile` step that calls `callGraph` per file, and a `shell` step
that ignores SIGTERM (`trap '' TERM; sleep 25`).

| Case | before (418e560) | this branch |
|------|------------------|-------------|
| one SIGINT mid-step | paused, exit 1 | paused, exit **130**, stops in under a second |
| resume after that | — | succeeded, 1,500 files, no empty answers |
| one SIGINT during the shell step | paused after the 3 s grace period, exit 1 | same, exit 130 |
| two SIGINTs 1 s apart during the shell step | second ignored, exit 1 after 3 s | quits at 1 s, exit 130, child killed, run shows `interrupted` |
| resume an `interrupted` run | — | exit 3: "step 0 (slow) may already have run … --rerun-step 0 or --skip-step 0" |
| SIGTERM mid-step | paused, exit 1 | paused, exit 130 |

All of this matches the new `exit-codes.mdx` row, and resuming kept every answer: no file came
back with an empty semantic result after the pause. Two notes:

- A script or CI job that treats exit 1 as "paused, resume me" now sees 130. That is the usual
  shell convention for Ctrl-C, so I think it's right, but it is a change in a patch release and
  belongs in the changelog's "behavior changes" wording.
- SIGTERM also exits 130. The usual code for SIGTERM is 143 (128 + 15), and some process
  managers read 143 as "stopped on request". Not a blocker; the docs already say 130 for all
  three signals.

Two things I read in the code that are not bugs today: the "stop analyses" flag is
process-wide and never reset (fine for a CLI that exits, worth a comment if the runner is ever
reused in a long-lived process), and the checker now remembers a file it couldn't open for the
rest of the step (a file created mid-step by a command is not seen by later questions in that
step; the next step starts fresh).

## Semantic answers before and after the performance commit

No answer changed. I ran the 69 semantic-dogfood fixtures (29 TypeScript, 24 Python, 16 Rust:
258 answers, 177 of them non-empty) with the base and the branch, and compared every
answer, the entry-point sets and each step's status:

| | base (418e560) | this branch |
|---|---|---|
| fixtures with the same answers | — | 65 of 69 |
| fixtures whose answers differ only in order | — | 4 (all Python `refs`) |
| fixtures with a different answer | — | 0 |
| total time | 724 s | 698 s |

The 4 order differences are not from this branch: rerunning one fixture three times gives a
different order on each run, on the base too. Python `refs` come back in a random order, which
a codemod that writes them into a report will show as churn. Worth a separate issue (sort the
references by file and position), not a blocker here. `rs-non-utf8-file` panics inside
rust-analyzer on both binaries ("Unable to fetch file text for FileId(28)"), so it is an older
bug too.

These fixtures are small, so they don't show the speedup: total time is about the same, and a
1,500-file `callGraph` run took 6.1 s and 142 MB before and 6.2 s and 143 MB after. The commit's
gains are for long runs on large repos, which I couldn't reproduce here (see below).

## C3. Base

The branch starts at 418e560. Merging it into 398f357 conflicts only in the changelog, and the
merged tree builds. I didn't run the full test suite on the merged tree.

## What I couldn't check

- The profile in ebe7bb2 (pqc-audit on codemod-app, 13 min and 2 to 3.5 GB on 2.2.1): the
  package can't be downloaded here (`registry-cdn.codemod.com` is refused), and I don't have
  that codebase's run to compare against.
- macOS. The case-folded file index only matters on a case-insensitive file system; I tested on
  Linux.

## Docs

The branch updates `exit-codes.mdx` (the 130 row), `reference.mdx` (`files.list` leaves out
ignored files) and the changelog. If C1 is fixed, the `files.list` row should say a glob that
names an ignored file still finds it.
