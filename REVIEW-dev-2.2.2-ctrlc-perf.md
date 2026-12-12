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
| C4 | Tracked files inside an ignored folder (`.vscode/settings.json`) drop out of `files.list`, as they already do for `forEachFile` | Low | manual run on `codemod/codemod` |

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

## What the `.gitignore` default drops on real repos

I installed and built 9 real repos (the 7 dataflow-handoff demo apps, `codemod/codemod` and
`codemod/codemod-app`), then had one step call `files.list` with ten common globs on the base
and on this branch. "Dropped" is base minus branch. Every dropped file is one the repo's
`.gitignore` names.

| Repo (how it was set up) | `**/*` before | after | What was dropped |
|---|---|---|---|
| codemod-app (pnpm install; package builds failed offline) | 216,883 | 5,093 | 211,688 `node_modules`; 85 generated Panda CSS files (`apps/grep-web-public/styled-system/`); 17 husky hook files |
| acme-saas (pnpm install, turbo build) | 42,790 | 184 | 42,396 `node_modules`; 209 `.next`; 1 `.turbo` |
| relay-api (pnpm install, nest build) | 32,576 | 182 | 31,943 `node_modules`; 451 `dist` |
| aiforge (pnpm install, next build, uv sync) | 18,550 | 236 | 11,738 `node_modules`; 6,199 `.venv`; 289 `.next`; 88 `__pycache__` |
| legacy-express (npm ci) | 15,135 | 156 | 14,979 `node_modules` |
| codemod (pnpm install) | 11,360 | 1,666 | 9,676 `node_modules`; 17 husky hook files; 1 **tracked** `.vscode/settings.json`; 3 **tracked** test fixtures under `node_modules/` |
| shopfloor-django (uv sync, pytest) | 9,534 | 225 | 9,129 `.venv`; 176 `__pycache__`; 4 `.pytest_cache` |
| canvas-ui (pnpm install, build, `.env.local` added) | 8,759 | 189 | 8,565 `node_modules`; 4 `dist`; 1 `.env.local` |
| dispatch-fastapi (uv sync, pytest) | 5,662 | 201 | 5,272 `.venv`; 185 `__pycache__`; 4 `.pytest_cache` |

By glob, across the 9 repos:

| Glob | before | after |
|---|---|---|
| `**/*` | 361,249 | 8,132 |
| `**/*.js` | 121,286 | 227 |
| `**/*.ts` | 95,278 | 2,598 |
| `**/*.d.ts` | 68,560 | 121 |
| `**/*.py` | 11,102 | 439 |
| `**/package.json` | 7,254 | 108 |
| `**/tsconfig*.json` | 435 | 68 |
| `**/.env*` | 12 | 9 |

`files.list("**/*")` on codemod-app took 2,353 ms before and 137 ms after.

What this shows:

- **Almost everything dropped is what nobody wants a codemod to touch:** installed packages,
  virtualenvs, build output and caches. That's 85% of `**/*` on `codemod/codemod` and 96 to
  99% on the others, so the default is right.
- **Of the 3 `.env*` files dropped,** 2 are inside codemod-app's `node_modules`. The third is
  canvas-ui's `apps/web/.env.local`, the C1 case. The other demo apps had no local env file,
  because nobody had set them up to run; a developer's checkout almost always has one.
- **Generated code that is ignored is dropped; generated code that is committed is kept.**
  codemod-app's Panda CSS output (`styled-system/`, 85 files) is ignored and now drops out.
  Its committed generated files (`apps/website/content/generated/*.json`,
  `generated-*-content.ts`) are still listed. A codemod that renames a Panda import across the
  app still sees every source file that imports from `styled-system`, but not the generated
  `.d.ts` files themselves, which is what you'd want.
- **Vendored code:** none of these repos commits a `vendor/` folder, so I have no example of
  committed vendored code. Since only ignored paths are dropped, committed vendored code stays
  listed.
- **New case: tracked files inside an ignored folder are dropped too.** `codemod/codemod`
  commits `.vscode/settings.json` while `.gitignore` has `.vscode/`, and commits test fixtures
  under `node_modules/`. Git still tracks these files, and `files.exists` says they are there,
  but `files.list(".vscode/*")` now returns `[]`. `forEachFile` skips them as well, even with
  the exact path as its include, so this matches `forEachFile`, and the fix suggested for C1
  doesn't cover it (an override can't reach into a pruned folder). Committing
  `.vscode/settings.json` under an ignored `.vscode/` is common, so a codemod that migrates
  editor settings (ESLint to oxlint, Prettier to Biome) would skip it with no error. I'd note it
  in the docs rather than block on it.

**A real package on a real target.** `cjs-to-esm` (from `duet/codemods-batch-2`) calls
`files.list("**/*.js")` and `files.list("**/*.cjs")` and skips `node_modules/` itself. On
legacy-express (a CommonJS Express app) it gave the same result on both builds: 116 files
rewritten, the same 17 left for review, and identical trees afterwards. It took 0.90 s before
and 0.84 s after, because before it listed 8,402 `.js` files to throw away 8,287 of them.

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
