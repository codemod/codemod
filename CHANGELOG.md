# Changelog

All notable changes to this project will be documented in this file.

## [2.3.0] - 2026-12-22

- *(compat)* In 2.1 compatibility mode, `root.write()` on a root that `references()` or `definition()` gave works in `workflow run` (a workflow.yaml js-ast-grep step, or a workflow.ts without an engine marker), as it did in `jssg run`; it threw "root.write() is for files found through symbols(lang).definition or .references". `remove-statsig-feature-flag@1.1.0` failed 7 of its 16 multi-file cases there.
- *(semantic)* Rust `callers` on a workspace with `cfg` variants analyzes each variant once, and neighboring variants share unchanged analysis. It is faster than 2.2.1 on most crates and always uses less memory (a 2-file crate: about 3.6 s and 0.95 GB, from 7.3 s and 1.45 GB); a repository with nested Cargo workspaces can take longer per step (see the nested-workspaces entry). On trait-heavy code it can be somewhat slower, because it finds trait and macro callers 2.2.1 missed: the callers of rustls's `encrypt` take 27 s instead of 21.5 s (1.5 GB instead of 2.1 GB) and include 14 trait callers 2.2.1 didn't find.
- *(workflow)* The 2.1 compatibility-mode notice no longer says that 2.3 runs packages without an engine marker on the latest engine: 2.3 still runs them in compatibility mode, and the notice says a later release will change that.
- *(workflow)* `commitChanges()` deletes and moves files that are not UTF-8 text (images, binary snapshots, Latin-1 files), in real runs and dry runs, where it failed with "there is no such file" (#2579). A dry run lists such a file as `Binary file added/deleted/changed (N bytes)` instead of a diff, and its later steps see the file where earlier steps left it (`files.exists()`, `files.list()`), as a real run's do. A commit may delete a file and create it, or move another file onto its path, to replace it (the error said to, but refused). A file that is there but can't be read fails the step, naming it, where its change was dropped without a word.
- *(cli)* No panic when progress output shortens a filename with multibyte characters (#2561).
- *(semantic)* Python `definition` on a bare `self.x` or `cls.x` answers with the member of the enclosing class (a method, a class attribute, or an attribute assigned on `self`). `references` of a method include the `self.m()`, `cls.m()` and `super().m()` uses whose `definition` is the method, so a rename built on `references` reaches them; 2.1 compatibility mode is unchanged.
- *(semantic)* Python definition lookups parse each file once per text when they follow an answer past its imports, instead of re-parsing it on every lookup (most of 53 s over 10k lookups on a 734 KB module). Answers are unchanged.
- *(semantic)* Queries on large JavaScript and TypeScript files (bundles with 100k references) use indexes built on first use instead of scanning every symbol and reference. Answers are unchanged.
- *(ai)* The `codemod` skill lists `.codemod/` and installed codemod packages before searching (search can skip hidden or ignored folders), no longer tells an agent to commit or stash edits it didn't make, and starts with one short route: what the project has, the registry, then a local workflow. The skill and the MCP server's instructions no longer tell agents a change in a few files is faster by hand.
- *(semantic)* Faster dataflow on recursive code: summaries resolve each call once per query instead of again for every path through it (`@codemod/pqc-audit` on zod: 55.8 s to 18 s, same findings).
- *(workflow)* Experimental: `forEachFile({ semanticScope: "selection" })` keeps the step's whole-workspace lookups (`references()` of an export, callers, importers, entry points) to its selected files and what lookups resolve to, instead of reading every JavaScript, TypeScript and Python file of the target. The default, `"workspace"`, is unchanged. With it, `@codemod/pqc-audit` (prefilter patch) completes on repositories it ran out of memory on (6 GiB cap): heygen-com/hyperframes in 82 s at 1.3 GiB, apache/airflow in 355 s at 4.1 GiB.
- *(semantic)* Less memory on Rust workspaces: cfg-gated variants are analyzed one at a time when a workflow asks about most files; on Linux a finished step's freed memory goes back to the system and the allocator keeps one arena per CPU (`@codemod/pqc-audit` on a 660-file Rust repo: 6.3 GB peak to 2.7 GB).
- *(cli)* Ctrl-C pauses a run and exits `130`. If the run is still stopping, press it again at least 750 ms later to quit immediately; on Unix, this also kills the run's child processes.
- *(workflow)* `files.list(glob)` leaves out ignored files, as `forEachFile` does; `files.list(glob, { includeIgnored: true })` lists them, and tracked files in ignored folders are listed.
- *(semantic)* Definitions and references reuse parsed files, call graph and data flow avoid copying or re-resolving a file for each result, and type lookups reuse declaration files and `package.json`s. On macOS, the TypeScript checker no longer scans all known files on every read; the checker also doesn't repeatedly ask for a file it couldn't open.
- *(workflow)* Uncommitted changes stop a file step only for the files it would write, rename or delete; 2.2.1 refused on any uncommitted change. Steps that can change any file (shell, agent, `install-skill`, managed Git) still check the whole checkout. The uncommitted files are noted once, before the run's first write; edits made to other files after that aren't detected.
- *(workflow)* **Stricter:** on Unix, file steps refuse files with several hard links, even with `--allow-dirty`; 2.2.1 changed them.
- *(registry)* On the public registry, a bare package name resolves to `@codemod` first: `codemod pqc-audit` runs `@codemod/pqc-audit`, and the unscoped package only when there is no `@codemod` one. Applies to `codemod run`, `codemod` workflow steps and `codemod cache clear`; run output shows the short name, logs, JSON and telemetry the full one.
- *(registry)* `@/name` names the unscoped package (`codemod @/pqc-audit`, `source: "@/pqc-audit"`, `cache clear @/pqc-audit`). When a bare name runs `@codemod/<name>` and an unscoped `<name>` exists too, the run prints one line saying which ran and `Running codemod:` shows the full name; the `codemod search` table labels every unscoped package `@/<name>`.
- *(telemetry)* Compatibility-mode events (`codemodCompatMode`) report a package not downloaded from the registry as `local package`; since 2.2.1 they sent its `codemod.yaml` name, though the telemetry docs said they didn't.
- *(workflow)* 2.1 compatibility mode: `references()` stays under `semanticAnalysis.root`, as `definition()` already did; `workflow upgrade` keeps first-wins for `commitEdits([...edits])`.
- *(cli)* No data folder: the package cache falls back like the config folder (then the temp folder) instead of panicking in `workflow run`.
- *(semantic)* `publicSpecifiers` no longer takes a `types` export target (`dist/types/index.d.ts`) as build output of `src/types/index.ts`.
- *(testing)* `codemod/testing` callback cases turn the TypeScript 7 checker on when the callback imports `types`, as a `forEachFile` step does.
- *(registry)* Package info and downloads allow 10 seconds to connect and 30 seconds without receiving data. They retry connection errors, timeouts, 429 and 5xx three times (about 0.5, 1, 2 s, or longer for `Retry-After` up to 30 s); other 4xx responses aren't retried. The final error names the URL, status or cause, and attempts. Download progress uses the `HEAD` size if the download itself has no `Content-Length`.
- *(cli)* A run that finishes with failed files (exit code 2) is recorded as such: its record keeps exit code 2, and `workflow status` and `workflow list` show it as `partial` with `exitCode: 2` (text and JSON), where they said `succeeded` and `null`; `runWorkflow` and `codemod/testing` report `exitCode: 2`. Runs recorded earlier show the same way. The stored status stays `succeeded`, which 2.2 reads, and the `run_finished` event is unchanged. `workflow resume` refuses a partial run: it is finished.
- *(workflow)* **Stricter:** Every callback in a `commitChanges()` clash fails, naming the file, range and other callbacks involved. A whole-file write clashes with another callback's insertion at the start or end of the file. A standalone delete clashes with another callback that deletes and recreates the file (or deletes it and moves another onto it) in one `commitChanges()` call. A standalone delete and another callback's `file.rename()` onto the vacated path still land together, as in 2.2.1. Identical edits land only once, even alongside a different insertion at the same place, and large groups of identical edits no longer need pairwise comparisons. With `forEachFile({ concurrency })`, a callback's commits before its first `await` are its own, and commits made after an `await` are normally kept or dropped with its batch. The `commitChanges()` merge rules don't change in 2.1 compatibility mode.
- *(workflow)* `commitChanges()` with `concurrency` applies edits in file order, not the order callbacks finished in.
- *(publish)* `registry.scope` publishes `@scope/name` (it sent `scope/name`); a scoped name next to `registry.scope` is refused before uploading.
- *(cli)* A legacy package that can't be resolved or downloaded fails `codemod run` with a non-zero exit before codemod 1.x starts, naming the URL, status and attempts; it used to look like a successful run.
- *(cli)* No config folder: the CLI falls back to `%APPDATA%`, `%LOCALAPPDATA%`, `%USERPROFILE%\AppData\Roaming`, then `~/.config`; `workflow run` and `jssg run` work without anywhere to keep settings.
- *(ai)* `codemod ai` adds Codemod's hosted MCP server (`https://app.codemod.com/api/v1/mcp`) instead of a version-pinned local launcher. It keeps non-hosted `codemod` entries, including earlier local launchers, unless you pass `--force`, also in OpenCode V2's `mcp.servers`. Setup merges MCP and hook changes without removing other settings, keeps comments where possible, and writes a `.codemod-backup` copy before changing an existing config.
- *(init)* `codemod init <path> --no-interactive` scaffolds a TypeScript JSSG project by default. Add `--skip-install` to scaffold without running the package manager.
- *(ai)* The update check runs `npx -y codemod@latest`. It refreshes unchanged files `codemod ai` wrote, including the Goose `/codemod` recipe, without `--force`. Hand-edited files stay user-managed after `codemod ai update`: it skips a skill or command whose files were edited, and says which file. `--update-policy manual` adds no update check.
- *(ai)* Setup for an agent other than Codex removes the `sdk-migration/agents/openai.yaml` earlier versions copied there only when it is unchanged; an edited one stays and setup says so.
- *(ai)* `sdk-migration` is opt-in (`--sdk-migration`), and `codemod ai` asks before adding `AGENTS.md`/`CLAUDE.md` sections (`--agents-md`). A missing end marker in `AGENTS.md` no longer causes the following text to be overwritten. Cursor's project hook uses a project-relative path, user-level Claude Code and Cursor hooks quote paths with spaces, and a skill `codemod ai` didn't install warns instead of failing with `E_SKILL_INVALID`.
- *(ai)* A `codemod` MCP entry you deleted stays deleted (the update check no longer adds it back); `--update-policy manual` removes the update check an earlier install added; `codemod ai --remove sdk-migration` removes the skill (files you changed are kept); `.goosehints` is only written with your yes.
- *(semantic)* TypeScript resolves package imports through tsconfig project references, even without package-manager workspaces or build output.
- *(semantic)* TypeScript `entryPoints` follows re-exports from package entries declared with `main` or `types` instead of `exports`.
- *(semantic)* Python method definitions can use a unique call target when direct symbol lookup has no answer.
- *(semantic)* Rust's offline fallback follows explicit path dependencies from a nested Cargo workspace to sibling packages within the analysis target.
- *(semantic)* Rust keeps the local default feature graph active when Cargo cannot resolve dependencies offline.
- *(semantic)* JavaScript and TypeScript package self-imports resolve to source when the export points at an unbuilt file.
- *(semantic)* TypeScript `callGraph` resolves methods on contextually typed callback parameters, preserves the instance type of constructor values that share a name with a type alias, and follows longer fluent method chains.
- *(semantic)* Python `callGraph` resolves a generic factory's return from the class passed at the call site and finds calls inside annotations such as `Annotated`.
- *(semantic)* Rust manifest fallback resolves local dev-dependencies from examples, benchmarks, and integration tests.
- *(semantic)* Rust dynamic dispatch includes trait implementations declared inside a function.
- *(semantic)* Rust workspace analysis resolves definitions and callers in nested Cargo workspaces under the target. Each step loads them again rather than keeping them between steps, so a repository with nested workspaces can take longer per step: on str4d/rage, with two (`fuzz/`, `fuzz-afl/`), the first `callers` step takes 13.5 s instead of 8.3 s in 2.2.1 (6.7 s without those folders).
- *(semantic)* Python `references` includes ordinary `from` imports that point at a re-export, not only the uses of the imported name.
- *(semantic)* Python definitions and references find qualified uses of submodules loaded by a preceding `from` import.
- *(semantic)* Python `references` finds explicit same-name re-exports such as `from .mod import f as f`.
- *(semantic)* TypeScript `entryPoints` follows matching package-name `paths` aliases for root wildcard exports.
- *(semantic)* TypeScript `entryPoints` finds exported functions assigned through parentheses or a type assertion.
- *(semantic)* TypeScript `entryPoints` labels the implementation body of an exported overload set.
- *(semantic)* Rust `references` includes the written name of a function or method in an expanded declarative macro template, once per source location.
- *(semantic)* TypeScript `callGraph` excludes impossible branches of a conditional function return when the argument's truthiness is known.
- *(semantic)* TypeScript symbol definitions resolve members of namespace imports (`ns.fn`) through their module's exports.
- *(semantic)* TypeScript `entryPoints` expands wildcard package subpaths that point at build outputs and honors more specific export entries.
- *(semantic)* TypeScript maps package build outputs to sources using `rootDir` and `outDir` in `tsconfig.json` or `tsconfig.dist.json`.
- *(semantic)* TypeScript `entryPoints` follows `export * from` through package barrels, skipping ambiguous names and default exports that aren't explicitly forwarded.
- *(semantic)* Python `entryPoints` recognizes Flask routes when the framework is defined in the workspace, as well as when it's installed.
- *(semantic)* Python `callGraph` can resolve a method on a later base of an annotated proxy type, even with a mixin listed first.
- *(semantic)* Python `dataflow().sources` includes possible local reassignments inside `if` branches, alongside a parameter or earlier binding.
- *(semantic)* Python workspace definitions and references resolve absolute imports of packages under `src/` under the same name as relative imports.
- *(semantic)* Rust `callGraph` includes function and method calls from declarative macro expansions, with the macro invocation as the call site.
- *(semantic)* Rust `join` no longer matches unresolved names by text (for example, functions in inactive or orphaned modules); literal keys still match by text. Use `by: "text"` for name-only matching.
- *(semantic)* Rust `join` with `anchor: "function"` starts (or ends) at the `fn` or closure around the match; it used to return no edges.
- *(semantic)* Python `definition` and `references` resolve instance methods on same-file class factory results (`s = Svc.make(1); s.run()`) when the class method directly returns `cls(...)` or `Self(...)`.
- *(semantic)* Python `entryPoints` finds FastAPI routes on a router made from a workspace subclass of `APIRouter` (`class UserRouter(APIRouter)`, then `@router.get(...)`), through any depth of subclasses.
- *(semantic)* Rust `callGraph` sees calls written inside macro arguments (`println!("{}", foo())`, `vec![bar()]`, `assert_eq!(baz(), 3)`, `x.method()` in a macro); the edge's site is the callee's name. Calls inside standard-library macros (`println!`, `vec!`, `format!`, `assert_eq!`) are found only when a Rust toolchain with the standard-library source is installed; without one, only calls inside the arguments of the project's own `macro_rules!` macros are.
- *(semantic)* Rust `references` follow `use a::b as c` and `pub use a::b as c`: the alias and every use of it count, across files and through aliases of aliases.
- *(semantic)* Rust `entryPoints` counts a `pub fn` (or a `pub` type's methods, or a `pub` trait's) in a private module as an export when `pub use` re-exports it, labelled with the shortest public path (`mod tax; pub use tax::vat as value_added;` → `export shop::value_added`).
- *(semantic)* Python `definition` and `references` asked on an attribute (`s.run`) or a method call (`s.run()`, `Service.make()`) answer for the attribute, as TypeScript does; they used to answer for the object (`s`, `Service`, or the whole module for `pkg.compute`). 2.1 compatibility mode's `node.definition()` is unchanged.
- *(cli)* `codemod search legacy logger` searches for "legacy logger": every word is part of the query (it failed with "unexpected argument"); one quoted argument is sent as given. Search retries connection errors, timeouts and 5xx like package downloads, with a 10 s connect and 30 s request timeout per attempt (it waited for the OS, about 75 s, with no retry). A registry URL's credentials (`https://user:token@host`) are never printed: progress lines, `--verbose` logs, retry messages, error reports and their causes, JSON output and `Debug` output of the registry config show the URL without user info (and without query where it is one URL). An error body is shown as plain text, at most 300 characters.
- *(ai)* The `codemod` skill (1.3.0) says when a codemod beats editing by hand and when it doesn't, what to do when the registry has nothing (framework models, then `codemod init` with the flags it requires → JSSG → `npm test`), and points to `codemod/semantic`. Its commands run an installed `codemod` and name `npx codemod` only as the networked fallback. It starts with one short route: what the project already has, then the registry, then a local workflow with no package (an `engine: "2.2"` marker so lookups see the whole target, one edit/skip/unresolved classifier for inventory, apply and verify, and `fail()` while sites are left). Its description, the `CLAUDE.md`/`AGENTS.md` section and the MCP server's instructions describe the kind of change (one change across many files) instead of the CLI.
- *(jssg)* In 2.1 compatibility mode, `root.write()` on a file `definition()`/`references()` found updates the semantic index so later lookups see it. Modules resolve as in 2.1 (`./a.js` doesn't name `a.ts`) unless the code uses `codemod/semantic` or `codemod:semantic`, itself or through a helper (a local file, a package, or a namespace import, in `workflow run`, `jssg run` and `jssg test` alike), which keeps 2.2 resolution and lets `@codemod/pqc-audit@2.0.1` find callers even without an engine marker.
- *(semantic)* Rust `callGraph().callers` on a required trait method includes calls through any implementation, marked `via: "type"`.
- *(semantic)* Python `callGraph` marks built-in `@classmethod`, `@staticmethod`, and `@property` applications as `via: "decorator"`, not runtime callbacks. Crawls still see the decorator sites.
- *(semantic)* Python `callGraph` connects a resolved instance property read (`s.size`) to its getter with `via: "getter"`, in both directions.
- *(semantic)* Python `references` includes calls to a static method through `self` (`self.helper()`).
- *(semantic)* Rust lookups in later workflow steps reuse the rust-analyzer workspace the previous step loaded, re-reading the files of every local crate (path dependencies and workspace members outside the target too), instead of loading the Cargo project and the standard library again for every step; it loads again when a `.rs` file of a local crate is added or removed, or a `Cargo.toml`, `Cargo.lock`, `.cargo/config.toml` or toolchain file in or above one changes. A workspace loaded without its dependencies (offline) loads again once the Cargo registry or rustup toolchains change (`cargo fetch`, a toolchain install). In the Node.js host the kept workspace is released when a run finishes.
- *(report)* Sharing a report can include code changes again: the Share dialog's **Include code changes** (on by default) uploads each file's diff, shown on app.codemod.com/reports like the local report. `--share` on `codemod run`, `workflow run` and `jssg run` shares without opening the browser and prints the link; `--no-share-code` shares paths and line counts only, as before. Shared diffs withhold `.env`, key, credential and Terraform state files, replace `@secret` param values, credential-like environment variables and well-known key formats (AWS, Stripe, GitHub, GitLab, Slack, JWTs, private key blocks) with `[redacted:…]` markers, name files relative to the target, and are capped at 256 KiB per file and 4 MiB of uploaded diff text in all (notes and step-group copies included), with a note where cut or redacted. `@secret` param values are also redacted in the local report's diffs. `jssg run --report`/`--share` now report a real run's changes (they had none outside `--dry-run`).
- *(semantic)* JavaScript `definition`, `references` and `dataflow` parse JSX in `.js`, `.mjs` and `.cjs` files, as ast-grep does; they failed with "Unexpected JSX expression" (e.g. `@codemod/pqc-audit` on React pages kept in `.js`). TypeScript is unchanged: `<T>(x) => x` in `.ts` stays a generic arrow.
- *(jssg)* An import that fails because a `package.json` on the way isn't valid JSON (or holds NUL bytes) says `invalid JSON at <path>: <error>` instead of only failing to resolve a file that exists.
- *(workflow)* A dry-run commit that conflicts with another step's edit says so: it names the file and both steps (or "another callback" of the same step) and that the files on disk were not touched; it used to say the file "changed on disk".
- *(ai)* The session hook no longer rewrites its files on every session: the managed install state records project paths relative to the project and fingerprints only files Codemod owns, so editing `CLAUDE.md`, `.mcp.json` or `settings.json` doesn't rewrite it, and the update check's `last-check-epoch-secs` is added to the `.gitignore` next to it (existing rules are kept). A stamp git already tracks still shows changes; setup says so and how to untrack it.
- *(jssg)* 2.1 compatibility mode restores `codemod/metrics` (also `codemod:metrics`) with a deprecation notice. Counts accumulate across files: `jssg test` reports each case's `metrics.json` comparison as a test, and `jssg run` prints a `Metrics:` table or shows the results in the browser report. Engine 2.2 still rejects this import; return `{ edit, data }` instead.
- *(report)* A shared diff is withheld when the file's text before or after the change holds a private key (a hunk can show key lines without its BEGIN or END line), or when the file was renamed from or to an `.env`, key or credentials file. Metric names and labels from 1.x `codemod:metrics` get the diffs' redaction at every share level, and a registry URL's user info, query and fragment never reach a report's Registry link, local or shared. A failed share prints its error without registry credentials.
- *(registry)* The check for an unscoped package a bare name's `@codemod` package shadows is one try of at most 3 seconds: a throttled or slow registry no longer holds the run for up to 90 seconds of `Retry-After`.
- *(ai)* `codemod ai --remove sdk-migration` only deletes the skill files of this checkout (or your user folder), never through a symlinked file or folder in either scope, folder cleanup included; a state file from 2.2.1 that lists another checkout's absolute paths no longer removes that checkout's files. A state-only refresh of such a state keeps the recorded fingerprints, so a file you edited stays yours.
- *(jssg)* `jssg run --report`/`--share` count a file only renamed, or created empty, as changed.
- *(jssg)* 2.1 compatibility mode: a directory test case's output tree has the folder's `codemod:metrics` counts as `metrics.json` next to the files that counted, as 1.x wrote it, so an `expected/` tree that lists it passes again.
- *(cli)* Ctrl-C in the workflow launcher (`CODEMOD_LAUNCHER=1`) works as in a text run: once confirmed, the run stops, exits `130` and can be resumed; Ctrl-C again at least 750 ms later, while it is still stopping, closes the screen and quits at once (the run then shows as `interrupted` and can be resumed). A stop asked for with `q` exits `130` too.
- *(report)* A file moved from an `.env`, key or credentials file stays withheld in a shared report in later steps, even when the move itself changed nothing. A failed share names the registry without user info, query or fragment.
- *(semantic)* Rust lookups load the project again when its `rust-project.json` (or `.rust-project.json`, in the target or above it) changes, as for a Cargo manifest; a cfg or dependency edit there no longer keeps the earlier crate graph.
- *(semantic)* In the Node.js host, a Rust workspace a provider puts back while a run's end clears the cache is no longer kept.
- *(workflow)* `files.list` lists a file a step created (not written yet) only where it will be listed once written: ignore rules, and with `includeIgnored` the skipped folders, apply to it too. A tracked file under a folder replaced by a symlink is no longer listed.
- *(jssg)* 2.1 compatibility mode: `root.write()` in `jssg run` is in the report and `--share` like the run's other changes, and a dry run shows its diff. A file its own transform and a `root.write()` both change is one change in a dry run too, showing both edits. A shared report names a file outside `--target` relative to it (`../lib/a.ts`), or by its file name alone, never by its local path.
- *(registry)* A `Retry-After` given as an HTTP date is honored (up to 30 seconds), as the seconds form is.

## [2.2.1] - 2026-12-11

- *(workflow)* `engine: "2.1"` pins 2.1 compatibility mode; the notice says that from 2.3 packages without an engine marker run on the latest engine.
- *(publish)* `codemod publish --dry-run` validates and bundles the package and lists the files it would upload, without uploading or logging in.
- *(cli)* Text output puts the codemod's `console.log`/`info`/`debug` lines and a dry run's diff on stdout; `step_log` and `run_log` events mark them `stdout: true`.
- *(jssg)* `codemod/semantic` works on the Node.js host, with the same analysis as the CLI.
- *(semantic)* References follow object-literal shorthand and destructured dynamic imports; `entryPoints` finds exports of an unbuilt `dist/` and re-exported entries; `typeOf` names what to install when no TypeScript 7 checker is found.
- *(workflow)* 2.1 compatibility mode: `semanticAnalysis.root` narrows lookups again; `workflow upgrade` rewrites more `definition()`/`references()` uses and prints a summary; `workflow validate` accepts `http`, `dependencyGraph` and git steps.
- *(jssg)* `jssg test` infers the language and finds `codemod init`'s fixtures; `findAll()` with a refused rule says why.

## [2.2.0] - 2026-12-10

- *(workflow)* Packages written before 2.2 run in 2.1 compatibility mode: a package without `engine: "2.2"` in codemod.yaml (or without a codemod.yaml), every workflow.yaml, and a transform `jssg run`/`jssg test` finds no 2.2 package for keep 2.1's overlapping edits (first wins), unchecked writes, `node.definition()`/`references()` and file-scoped lookups, with one notice per run (`compat` event in JSONL). `--compat 2.1|off` overrides it. `codemod workflow upgrade` moves a package to the 2.2 API and writes the marker; `codemod init` writes it for new packages. The breaking changes below apply in 2.2 mode only.
- *(jssg)* New experimental `codemod/semantic` module (CLI only): `symbols`, `dataflow`, `callGraph`, `types`, `entryPoints`, `lookup`, `join` and `crawl` for JavaScript, TypeScript, Python and Rust, plus `mutations`, `resolveExport`, `publicSpecifiers` and `hasTopLevelEffects`.
- *(jssg)* **Breaking:** `generate` moves to `codemod/ai` and the `codemod/llm` export is removed (importing it in a workflow is a build error naming `codemod/ai`). `createFile` / `moveFile` / `deleteFile` in `codemod/files` return changes for `commitChanges` (experimental; `files.create` is deprecated). `codemod/main` and `codemod/langs/*` are deprecated aliases with a one-time notice. `codemod workflow upgrade` moves the imports.
- *(ast-grep)* **Breaking:** `commitEdits` throws when two edits overlap (the first no longer wins silently; an insert made after a replace at the same place overlaps it, as in 2.1), and `file.write()`, `root.write()` and a transform's returned text fail that file when they add a syntax error. Skip matches inside another match (`.inside()`), use a `codemod/ast-edit` template hole, or pass `{ overlaps: "first-wins" }` / `{ check: false }` for the old behavior.
- *(workflow)* `commitChanges(changes)` (experimental): edits in any file plus `createFile` / `moveFile` / `deleteFile` from `codemod/files`, all or nothing; every callback's commits merge at the end of the step, and a real clash fails both callbacks.
- *(workflow)* **Breaking:** `forEachFile`'s `semanticAnalysis` (and YAML `semantic_analysis`) is ignored, with a warning: lookups always see the whole target, lazily. `root` is now `symbols(lang, { root })`, `entryPoints` rules are `entryPoints(lang, { rules })`, and importing `types` turns the TypeScript 7 checker on.
- *(testing)* **Breaking:** `runCallback` no longer takes `semanticAnalysis`, which lookups ignored as they do `forEachFile`'s.
- *(jssg)* `crawl()` throws past 10,000 steps, naming the limit and the start node; `maxSteps` raises the limit and `maxDepth` stops early. `typeOf` answers no type when part of the type is unknown (`Unknown`, `Any`); `typeOf.get(node, { partial: true })` returns it as is.
- *(jssg)* Typed `crawl(callees)` and `callers` run about 2.5x faster: files a semantic answer points into are parsed once per run instead of once per call, and each crawl level's files open in the TypeScript checker together. Answers are unchanged.
- *(jssg)* Rust semantic analysis (experimental) is open source: `callGraph`, `dataflow`, `symbols`, `types` and `entryPoints` answer `"rust"` through rust-analyzer in every CLI build, as JavaScript, TypeScript and Python do.
- *(ast-edit)* New experimental `codemod/ast-edit`: templates for every engine language, taking nodes built with `root.builder` (2.1.0) wherever they take text, nested edits that compose, list- and comment-aware `replace`/`remove`/`insertBefore`/`insertAfter`, and `ensureImport` for JavaScript, TypeScript, Python and Rust. `root.edited(edits)` reparses without touching `root`.

## [codemod-cli@2.1.2] - 2026-12-08

### 🚀 Features

- *(proxy)* Stream search output page by page (#2548)

### ⚙️ Miscellaneous Tasks

- *(bump)* Bump codemod crates version to v2.1.2 (#2549)

<!-- generated by git-cliff -->
# Changelog

All notable changes to this project will be documented in this file.

## [codemod-cli@2.1.1] - 2026-12-08

### 🚀 Features

- *(cli)* Codemod proxy and agent hooks, to search and read Grep-indexed repositories without cloning (#2543)
- *(cli)* Install script and self-update (#2544)

### ⚙️ Miscellaneous Tasks

- *(bump)* Bump codemod crates version to v2.1.1 (#2546)

<!-- generated by git-cliff -->
# Changelog

All notable changes to this project will be documented in this file.

## [codemod-cli@2.1.0] - 2026-12-06

### 🚀 Features

- *(jssg)* Add root.builder, node builders that print in the file's style (#2536)

### 🐛 Bug Fixes

- *(cli)* Treat declining the skill overwrite prompt as a choice, not an error (#2534)
- *(release)* Let changesets validate with codemod ignored (#2539)

### ⚙️ Miscellaneous Tasks

- Run on GitHub-hosted runners (#2535)
- *(bump)* Bump codemod crates version to v2.1.0 (#2538)
## [codemod-cli@2.0.0] - 2026-12-01

### 🚀 Features

- *(skills)* Add public sdk-migration skill (#2482)
- *(workflow)* [**breaking**] Code-first workflow engine with workflow.yaml compatibility (#2485)

### 🐛 Bug Fixes

- *(skills)* Sdk-migration changelog coverage + deferred fixtures (#2483)

### 📚 Documentation

- *(agent)* Note wrap-up when long tool turns stop (#2484)
- *(enterprise)* Document Insights MCP widget capabilities and previews (#2487)
- Fix outdated platform and community docs, add orb setup (#2529)

### ⚙️ Miscellaneous Tasks

- *(bump)* Bump codemod crates version to v2.0.0 (#2531)

<!-- generated by git-cliff -->
# Changelog

All notable changes to this project will be documented in this file.

The 2.0 alphas are tagged `cli-2.0.0-alpha.N` and published to npm under the `alpha` tag. Each entry below is a summary; the full notes, with before/after code for every breaking change, are in the [workflow v2 changelog](https://docs.codemod.com/community/workflows/changelog). Upgrading from 1.x: see [Upgrade from 1.x](https://docs.codemod.com/community/workflows/upgrade-from-1x).

## [Unreleased]

- *(workflow)* On Windows, a tagged `shell\`…\`` template with substitutions is refused before it runs: its quoting is POSIX-only in 2.0. A plain-string `shell(command)` still runs.
- *(workflow)* Node.js built-in modules workflow code can't use (`node:http`, `node:net`, `node:worker_threads`, ...) are a build error, and fail the same way under `codemod/testing` on Node.js.
- *(workflow)* `DECISION_*` settings without `DECISION_PROVIDER` apply only to the provider you chose, never to one a package or `ask()` call picks. `DECISION_MAX_CALLS` caps decision-model requests; nested codemods can call `ask()`.
- *(workflow)* A step awaiting a promise that never settles stops at its timeout, cancel, Ctrl-C or SIGTERM. A non-UTF-8 environment variable no longer crashes runs.
- *(security)* Multi-line secrets stay out of step logs and the journal; resume reads recorded environment values from any variable; `@secret` is found on inline and imported parameter types, and an unrecognised tag stops the run.
- *(ast-grep)* `astGrep` counts per rule by default (`matchesByRule`); per-file counts need `byFile: true`. Duplicate rule ids are refused, and `severity: off` rules don't run.
- *(deps)* `dependencies()` edits keep one declaration on rename, follow catalog anchors, skip non-registry ranges, update overrides, and `needsInstall()` sees catalog bumps. Lockfile parsing handles pnpm 5.x keys, marker-split Python requirements and Poetry ranges.
- *(cli)* `workflow upgrade` handles paths with glob characters and changes nothing when a plan can't be applied; 1.x `fs` overwrites and deletes as 1.x did; `--v1` checks the cached binary and needs `--approve` for unattended registry packages. Terminal approvals offer Approve / Reject / Decide later.
- *(cli)* The run summary counts unmodified files for `forEachFile` and YAML `js-ast-grep` steps again; files that aren't UTF-8 are named in the step log; `run --format jsonl` keeps stdout to events.
- *(cli)* Every registry and auth request sends the CLI User-Agent; telemetry sends no error text or local paths, and no notice when opted out.

## [cli-2.0.0-alpha.11] - 2026-11-26

- *(workflow)* Replace `fs` in 2.0 workflows with `codemod/files` for target-only reads and recorded file creation, with a compatibility adapter for 1.x packages.
- *(workflow)* Ask before repeating interrupted side effects on resume and harden run-store writes. Use `--rerun-step` or `--skip-step` to continue a non-interactive run.
- *(api)* Mark experimental APIs in types, docs, and CLI help, and notify users on first use.
- *(jssg)* Report transform parse and module-load errors as failures. Recover from target-file syntax errors and log a count without failing the step.
- *(cli)* A one-time interactive telemetry notice explains what is collected and how to opt out; `codemod telemetry on|off|status` manages the saved setting.
- *(cli)* `login`, `whoami`, and `publish` support `--format json`. In CI, browser login is disabled; use `login --api-key`. All stable commands are checked with stdin closed.
- *(security)* Unattended registry packages require `--approve` (or specific approval kinds) for shell, agent, HTTP, and pull request steps. Local workflows remain trusted, but interrupted side effects still need a rerun or skip decision.
- *(security)* Workflow callbacks no longer see the host environment. Registry downloads are checked (checksum mismatches are logged), login credentials are bound to their registry, and new run-store files are private.

## [cli-2.0.0-alpha.10] - 2026-11-26

### 💥 Breaking Changes

- *(cli)* A run waiting at an approval exits `3` (was `0`)
- *(workflow)* Callbacks get read-only target `fs`, no network, subprocesses, environment writes, or timers. Use declared `shell()`, `agent()`, or `http()` steps. Workflow runs warn and ignore `--allow-*`; Node.js tests enforce the same callback rules as the CLI
- *(jssg)* Standalone `jssg run` and `jssg test` require `--allow-fs` for explicit `fs` writes
- *(cli)* Declared `string` params arrive as strings
- *(workflow)* YAML with `runtime: docker` or `runtime: podman` is refused before execution
- *(cli)* The launcher is experimental and opt-in with `CODEMOD_LAUNCHER=1`; `CI=1` never prompts

### 🚀 Features

- *(workflow)* `http()` sends a request as a recorded step, without sending it again on resume
- *(workflow)* 1.x YAML packages run without conversion, including legacy transform metrics, workflow state, and read-only target `fs`
- *(cli)* `codemod run --v1 <package>` explicitly delegates to codemod 1.18.7; it is a deprecated fallback, not the default
- *(workflow)* `workflow upgrade` converts legacy metrics, warns about `fs` and subprocess imports without granting capabilities, and refuses transforms that use legacy workflow state
- *(cli)* Runs lock their repository while executing and record the CLI version; resume detects finished steps that no longer match across versions
- *(cli)* `DO_NOT_TRACK=1` turns off telemetry; `unpublish --yes` supports unattended use

### 🐛 Fixes

- *(cli)* Pausing at an approval preserves the question; local runs identify their package, dry runs omit unsaved run IDs, and standalone `jssg run` shows each file's error
- *(cli)* Non-interactive `init` uses defaults; errors written to non-terminal stderr omit color

### 📚 Docs

- Added the 1.x upgrade guide, CI and exit-code references, and five workflow tutorials

## [cli-2.0.0-alpha.9] - 2026-11-25

### 💥 Breaking Changes

- *(cli)* Rejecting an approval ends the run as `rejected` (exit `1`); resuming takes `--force` (#2525)
- *(cli)* Ctrl-C pauses a run; `workflow cancel` ends it (#2525)
- *(cli)* A dry run that reaches an approval exits `1` (#2525)

### 🚀 Features

- *(cli)* `--control stdio`: drive a run from another program over JSON lines (experimental) (#2525)
- *(cli)* `workflow attach` and `workflow inspect`; `workflow resume --approve <QUESTION_ID>` (#2525)
- *(cli)* `codemod/protocol`: types for the JSONL events and control commands (#2525)

## [cli-2.0.0-alpha.8] - 2026-11-25

### 🚀 Features

- *(workflow)* `fail()` ends a run as failed and keeps its report as the output (exit `2`)
- *(cli)* `run_finished` carries the workflow's return value and each step's result
- *(cli)* `workflow status` and `workflow list` print JSON with `--format json`
- *(cli)* A run that only reads is no longer stopped by uncommitted changes

## [cli-2.0.0-alpha.7] - 2026-11-25

### 🚀 Features

- *(cli)* An interactive launcher for runs in a terminal
- *(workflow)* `codemod/assess`: ask an AI decision model typed questions about a file
- *(cli)* A run where some files failed exits `2`
- *(cli)* `workflow upgrade` writes plain, typed `forEachFile` callbacks

## [cli-2.0.0-alpha.6] - 2026-11-24

### 🚀 Features

- *(workflow)* Dry runs keep each step's changes in memory and end with the diff of the whole run
- *(workflow)* `forEachFile` takes a reducer
- *(workflow)* Simpler `codemod/deps` graph API; git steps moved to `codemod/git`

## [cli-2.0.0-alpha.5] - 2026-11-22

### 💥 Breaking Changes

- *(workflow)* Per-file logic is a `forEachFile` callback; `jssg(...)` and file paths were removed from the workflow API

### 🚀 Features

- *(workflow)* `codemod/deps` reads Python lockfiles

### 🐛 Bug Fixes

- *(cli)* `--version` prints the real version (earlier alphas print `1.18.7`)
- *(workflow)* Safer file writes, agent cancel on Windows, and other fixes from the engine review

## [cli-2.0.0-alpha.4] - 2026-11-19

### 💥 Breaking Changes

- *(workflow)* Workflow state was removed: steps take values and return results
- *(workflow)* Shell steps return `{ stdout, stderr, exitCode }`
- *(jssg)* Transforms return data; `codemod/metrics` was removed (#2489, #2491)

### 🚀 Features

- *(workflow)* Dependency graph step over the target's lockfiles and the npm and crates.io registries

## [cli-2.0.0-alpha.3] - 2026-11-16

### 🚀 Features

- *(workflow)* Step retries, timeouts, `sleep` and `waitForEvent`
- *(workflow)* A step where some files fail is `partial`, and the run goes on
- *(cli)* `codemod init` scaffolds `src/workflow.ts` and `tests/workflow.test.ts`

## [cli-2.0.0-alpha.2] - 2026-11-13

### 🚀 Features

- *(workflow)* The v2 engine: workflows are TypeScript (`workflow.ts`), with recorded, resumable steps (#2485)
- *(workflow)* `forEachFile(selector, callback)` runs per-file callbacks in parallel
- *(cli)* `workflow.yaml` is translated to TypeScript at run time; `codemod workflow upgrade` writes the translation
- *(testing)* `codemod/testing` runs whole workflows from a test file; `codemod/host` runs them in Node.js

### 💥 Breaking Changes

- *(cli)* `codemod workflow tui` was removed; `workflow resume` takes `--id` only (`-w`, `-t`, `--tasks_ids` and `--dry-run` were removed)

## [cli-2.0.0-alpha.1] - 2026-11-13

### ⚙️ Miscellaneous Tasks

- Built from `main`, not the v2 branch: the 1.18.7 CLI plus the `sdk-migration` agent skill under a 2.0 version number. Use alpha.2 or later

## [codemod-cli@1.18.7] - 2026-11-09

### 🚀 Features

- *(cli)* Slim the codemod skill to CLI commands, send platform work to the hosted MCP (#2470)
- *(cli)* Send PostHog person traits for logged-in users (#2466)

### 🐛 Bug Fixes

- *(cli)* Make project MCP launchers and Claude update hooks portable, and fix `npx codemod ai` first run (#2456)
- *(jssg)* Preserve leading bytes in root commitEdits so no-op codemods don't modify files (#2453)
- *(jssg-utils)* Correct import lookup, insert, and rename gaps (#2464)
- *(jssg-utils)* getAllImports typescript edge case (#2444)

### ⚙️ Miscellaneous Tasks

- *(deps)* Upgrade ast-grep to 0.45.1 and tree-sitter to 0.26 (#2474)
- *(bump)* Bump codemod crates version to v1.18.7 (#2478)

## [codemod-cli@1.18.6] - 2026-10-19

### 🐛 Bug Fixes

- *(cli)* Codemod ai install fixes (OpenCode detection, Codex notify, duplicate list, skill/init docs) (#2440)
- *(core)* Resolve local nested codemod sources from the declaring package (#2447)

### ⚙️ Miscellaneous Tasks

- *(bump)* Bump codemod crates version to v1.18.6 (#2451)

## [codemod-cli@1.18.5] - 2026-10-14

### 🐛 Bug Fixes

- *(runners)* Run Windows run steps as a batch file (#2438)

### ⚙️ Miscellaneous Tasks

- *(bump)* Bump codemod crates version to v1.18.5 (#2446)

## [codemod-cli@1.18.3] - 2026-09-11

### ⚙️ Miscellaneous Tasks

- *(bump)* Bump codemod crates version to v1.18.3 (#2417)

## [codemod-cli@1.17.3] - 2026-09-02

### 🐛 Bug Fixes

- *(jssg)* Align selector extraction with runtime (#2407)

### ⚙️ Miscellaneous Tasks

- *(bump)* Bump codemod crates version to v1.17.3 (#2408)

## [codemod-cli@1.16.3] - 2026-08-31

### 🐛 Bug Fixes

- Make nested JSSG execution cancellable (#2402)

### ⚙️ Miscellaneous Tasks

- *(bump)* Bump codemod crates version to v1.16.3 (#2405)

## [codemod-cli@1.15.3] - 2026-08-25

### 🐛 Bug Fixes

- *(cli)* Fall back to builder tag (CDMD-4903) (#2396)
- *(sandbox)* Expose runtime module in memory (#2400)

### 📚 Documentation

- Document package dashboard templates for JSSG publishes (#2398)

### ⚙️ Miscellaneous Tasks

- Run TUI perf workflow only on relevant path changes (#2399)
- *(bump)* Bump codemod crates version to v1.15.3 (#2397)

## [codemod-cli@1.15.2] - 2026-08-19

### 🐛 Bug Fixes

- *(cli)* Publish musl native packages (#2393)

### ⚙️ Miscellaneous Tasks

- *(bump)* Bump codemod crates version to v1.15.2 (#2394)
## [codemod-cli@1.15.1] - 2026-08-18

### ⚙️ Miscellaneous Tasks

- *(bump)* Bump codemod crates version to v1.15.1 (#2391)

### CDMD-4897

- Add repository manifest command (#2385)

### CDMD-4899

- Add Builder stable publish workflow (#2386)

<!-- generated by git-cliff -->
# Changelog

All notable changes to this project will be documented in this file.

## [codemod-cli@1.14.1] - 2026-08-13

### ⚙️ Miscellaneous Tasks

- *(bump)* Bump codemod crates version to v1.14.1 (#2388)

<!-- generated by git-cliff -->
# Changelog

All notable changes to this project will be documented in this file.

## [codemod-cli@1.13.19] - 2026-08-08

### 🚀 Features

- *(telemetry)* Implement composite telemetry sender and integrate Scarf gateway (#2376)

### 📚 Documentation

- Document repository scope verification (#2373)

### ⚙️ Miscellaneous Tasks

- Update port login screen (#2280)
- *(bump)* Bump codemod crates version to v1.13.19 (#2378)

<!-- generated by git-cliff -->
# Changelog

All notable changes to this project will be documented in this file.

## [codemod-cli@1.13.18] - 2026-08-03

### 🐛 Bug Fixes

- *(cli)* Secure auth token file permissions (#2237)

### ⚙️ Miscellaneous Tasks

- *(bump)* Bump codemod crates version to v1.13.18 (#2370)

<!-- generated by git-cliff -->
# Changelog

All notable changes to this project will be documented in this file.

## [codemod-cli@1.13.17] - 2026-07-31

### 🐛 Bug Fixes

- *(cli)* Count nested codemod runs (#2364)

### ⚙️ Miscellaneous Tasks

- *(bump)* Bump codemod crates version to v1.13.17 (#2366)

<!-- generated by git-cliff -->
# Changelog

All notable changes to this project will be documented in this file.

## [codemod-cli@1.13.15] - 2026-07-30

### 🚀 Features

- *(cli)* Meter nested codemod LLM usage (#2351)

### ⚙️ Miscellaneous Tasks

- *(bump)* Bump codemod crates version to v1.13.15 (#2355)

<!-- generated by git-cliff -->
# Changelog

All notable changes to this project will be documented in this file.

## [codemod-cli@1.12.14] - 2026-07-17

<!-- generated by git-cliff -->
# Changelog

All notable changes to this project will be documented in this file.

## [codemod-cli@1.12.10] - 2026-07-09

### 🐛 Bug Fixes

- Resolve target directory expr in sharding workflow steps (#2311)

### ⚙️ Miscellaneous Tasks

- *(bump)* Bump codemod crates version to v1.12.10 (#2312)

<!-- generated by git-cliff -->
# Changelog

All notable changes to this project will be documented in this file.

## [codemod-cli@1.12.9] - 2026-07-09

### ⚙️ Miscellaneous Tasks

- *(bump)* Bump codemod crates version to v1.12.9 (#2307)

<!-- generated by git-cliff -->
# Changelog

All notable changes to this project will be documented in this file.

## [codemod-cli@1.12.8] - 2026-07-09

### 🚀 Features

- Add agent icons and enhance feedback button UI (#2294)

### 📚 Documentation

- May 2026 updates (#2243)
- June 2026 updates (#2296)

### ⚙️ Miscellaneous Tasks

- *(bump)* Bump codemod crates version to v1.12.8 (#2300)

### Fix

- *(cli)* Dry run sandbox fs writes (#2278)
## [codemod-cli@1.12.7] - 2026-06-27

### 🐛 Bug Fixes

- *(CDMD-4835, CDMD-4836)* Harden workflow shell execution (#2287)

### ⚙️ Miscellaneous Tasks

- *(bump)* Bump codemod crates version to v1.12.7 (#2291)

<!-- generated by git-cliff -->
# Changelog

All notable changes to this project will be documented in this file.

## [codemod-cli@1.12.6] - 2026-06-26

### 🚀 Features

- *(jssg-utils)* Add support to dynamic imports with cb (#2162)
- Support feedback in report UI (#2281)

### ⚙️ Miscellaneous Tasks

- *(bump)* Bump codemod crates version to v1.12.6 (#2283)

<!-- generated by git-cliff -->
# Changelog

All notable changes to this project will be documented in this file.

## [codemod-cli@1.12.5] - 2026-06-19

### 🚀 Features

- *(cli)* Enforce pro/dry-run semantics for bundled child codemods (#2266)

### ⚙️ Miscellaneous Tasks

- *(bump)* Bump codemod crates version to v1.12.5 (#2269)

<!-- generated by git-cliff -->
# Changelog

All notable changes to this project will be documented in this file.

## [codemod-cli@1.12.3] - 2026-06-04

### 🚀 Features

- *(jssg)* Python enhancements (#2253)

### ⚙️ Miscellaneous Tasks

- *(bump)* Bump codemod crates version to v1.12.3 (#2256)

<!-- generated by git-cliff -->
# Changelog

All notable changes to this project will be documented in this file.

## [codemod-cli@1.11.3] - 2026-06-03

### 🐛 Bug Fixes

- *(cli)* Reject unresolved publish dependencies (#2246)

### 📚 Documentation

- Update enterprise features (#2244)

### ⚙️ Miscellaneous Tasks

- *(bump)* Bump codemod crates version to v1.11.3 (#2249)

<!-- generated by git-cliff -->
# Changelog

All notable changes to this project will be documented in this file.

## [codemod-cli@1.11.2] - 2026-05-26

### 🐛 Bug Fixes

- *(cli)* Windows rolldown verbatim path (#2238)

### ⚙️ Miscellaneous Tasks

- *(bump)* Bump codemod crates version to v1.11.2 (#2240)
## [codemod-cli@1.11.1] - 2026-05-20

### 🚀 Features

- Add Codemod skill documentation and command structure (#2226)
- *(report)* Data consolidation (#2227)
- *(jssg)* Implement runtime event buffering and logging in handler functions (#2214)

### ⚙️ Miscellaneous Tasks

- *(bump)* Bump codemod crates version to v1.11.1 (#2225)

<!-- generated by git-cliff -->
# Changelog

All notable changes to this project will be documented in this file.

## [codemod-cli@1.11.0] - 2026-05-19

### 🚀 Features

- Enhance ShareButton component with authentication and dialog support (#2177)

### ⚙️ Miscellaneous Tasks

- Add agent and skill documentation for Codemod components (#2213)
- *(bump)* Bump codemod crates version to v1.11.0 (#2216)

<!-- generated by git-cliff -->
# Changelog

All notable changes to this project will be documented in this file.

## [codemod-cli@1.10.5] - 2026-05-13

### 🚀 Features

- *(jssg)* Add xml support (#2198)

### ⚙️ Miscellaneous Tasks

- *(bump)* Bump codemod crates version to v1.10.5 (#2209)

<!-- generated by git-cliff -->
# Changelog

All notable changes to this project will be documented in this file.

## [codemod-cli@1.9.5] - 2026-05-13

### 🐛 Bug Fixes

- Fix the scoped package resolution issue

## [codemod-cli@1.9.4] - 2026-05-13

### 🐛 Bug Fixes

- Resolve package spec before downloading in RegistryClient (#2191)
- *(jssg-utils)* Fix addImport output format (#2190)

### ⚙️ Miscellaneous Tasks

- Refactor CLI (#2189)
- *(bump)* Bump codemod crates version to v1.9.4 (#2200)

<!-- generated by git-cliff -->
# Changelog

All notable changes to this project will be documented in this file.

## [codemod-cli@1.9.3] - 2026-05-07

### 🐛 Bug Fixes

- *(logging)* Enhance structured logging with parsed log line support (#2178)

### ⚙️ Miscellaneous Tasks

- *(bump)* Bump codemod crates version to v1.9.3 (#2182)

<!-- generated by git-cliff -->
# Changelog

All notable changes to this project will be documented in this file.

## [codemod-cli@1.9.2] - 2026-05-06

### 📚 Documentation

- Add support for multiple workflows in packages and update sharding documentation (#2163)
- April 2026 product updates (#2169)

### ⚙️ Miscellaneous Tasks

- *(logs)* Remove unnecessary logging noise from workflow resume and structured log (#2174)
- *(bump)* Bump codemod crates version to v1.9.2 (#2175)

<!-- generated by git-cliff -->
# Changelog

All notable changes to this project will be documented in this file.

## [codemod-cli@1.9.0] - 2026-04-28

### 🚀 Features

- Multi workflow and fix opencode agent handoff (#2158)

### 🐛 Bug Fixes

- *(tui)* Multiple fixes (#2157)

### ⚙️ Miscellaneous Tasks

- *(bump)* Bump codemod crates version to v1.9.0 (#2159)

<!-- generated by git-cliff -->
# Changelog

All notable changes to this project will be documented in this file.

## [codemod-cli@1.8.4] - 2026-04-27

### 🐛 Bug Fixes

- *(cli)* Route sandbox failures to task logs (#2138)
- *(docs)* Saml info (#2094)

### ⚙️ Miscellaneous Tasks

- *(bump)* Bump codemod crates version to v1.8.4 (#2153)

<!-- generated by git-cliff -->
# Changelog

All notable changes to this project will be documented in this file.

## [codemod-cli@1.8.3] - 2026-04-24

### 🚀 Features

- Implement FetchingMemoryFs for lazy loading in-memory file system (#2118)
- RelativeFilename and fix handling metrics in jssg tests (#2133)

### 🐛 Bug Fixes

- Optimize file processing by early-out for cached content (#2129)

### ⚙️ Miscellaneous Tasks

- *(bump)* Bump codemod crates version to v1.8.3 (#2136)

<!-- generated by git-cliff -->
# Changelog

All notable changes to this project will be documented in this file.

## [codemod-cli@1.8.2] - 2026-04-22

### 🐛 Bug Fixes

- Remove task read/right from step exec

### ⚙️ Miscellaneous Tasks

- *(bump)* Bump codemod crates version to v1.8.2 (#2116)

<!-- generated by git-cliff -->
# Changelog

All notable changes to this project will be documented in this file.

## [codemod-cli@1.8.1] - 2026-04-22

### 🐛 Bug Fixes

- Fix perfromance issue on cloud (#2113)

### ⚙️ Miscellaneous Tasks

- *(bump)* Bump codemod crates version to v1.8.1 (#2114)

<!-- generated by git-cliff -->
# Changelog

All notable changes to this project will be documented in this file.

## [codemod-cli@1.7.16] - 2026-04-21

### 🚀 Features

- Ensure new imports are added on separate lines and respect source position (#2097)

### 🐛 Bug Fixes

- *(tui)* Shards scanning and local git (#2081)
- Preserve default imports when removing named imports (#2102)
- *(engine)* Fix jssg codemod runs performance issue removing polling (#2106)

### ⚙️ Miscellaneous Tasks

- Bump butterflow-scheduler version
- *(bump)* Bump codemod crates version to v1.7.16 (#2108)

<!-- generated by git-cliff -->
# Changelog

All notable changes to this project will be documented in this file.

## [codemod-cli@1.7.15] - 2026-04-17

### 🚀 Features

- Add customizable shard size support with expression resolution (#2096)

### 🚜 Refactor

- Rename Transform type to Codemod across all codemod scripts and documentation (#2089)

### ⚙️ Miscellaneous Tasks

- *(docs)* Selectively remove @latest specifier (#2095)
- *(bump)* Bump codemod crates version to v1.7.15 (#2098)

<!-- generated by git-cliff -->
# Changelog

All notable changes to this project will be documented in this file.

## [codemod-cli@1.7.14] - 2026-04-16

### 🚀 Features

- *(jssg-utils)* Extend removeImport for var require and side-effect forms (#2084)
- *(engine)* Automatically pick up sharding files for js-ast-grep runs (#2090)

### 🐛 Bug Fixes

- Fix release workflow (#2091)

### 📚 Documentation

- *(jssg)* Add entry for @jssg/utils's new getAllImports (#2082)

### ⚙️ Miscellaneous Tasks

- *(bump)* Bump codemod crates version to v1.7.14 (#2092)

<!-- generated by git-cliff -->
# Changelog

All notable changes to this project will be documented in this file.

## [codemod-cli@1.7.11] - 2026-03-27

### 🐛 Bug Fixes

- *(ai)* Remove auto harness detection (#2059)
- Fix semantic oxc issue when node_modules not installed + upgrade rquickjs (#2060)

### 📚 Documentation

- Revamp insights docs (#1978)

### ⚙️ Miscellaneous Tasks

- *(bump)* Bump codemod crates version to v1.7.11 (#2061)
## [codemod-cli@1.7.10] - 2026-03-25

### 🚀 Features

- Implement deferred file deletion for renamed files in engine and test runner (#2055)

### ⚙️ Miscellaneous Tasks

- *(bump)* Bump codemod crates version to v1.7.10 (#2056)

<!-- generated by git-cliff -->
# Changelog

All notable changes to this project will be documented in this file.

## [codemod-cli@1.7.9] - 2026-03-25

### 🚀 Features

- Semantic analysis with workspace support and language handling (#2052)

### ⚙️ Miscellaneous Tasks

- *(bump)* Bump codemod crates version to v1.7.9 (#2053)

<!-- generated by git-cliff -->
# Changelog

All notable changes to this project will be documented in this file.

## [codemod-cli@1.7.8] - 2026-03-24

### 🚀 Features

- *(cli)* Ai native cli enhancements (#2020)
- Add dry run support for pro codemods (#2044)

### ⚙️ Miscellaneous Tasks

- *(bump)* Bump codemod crates version to v1.7.8 (#2046)

<!-- generated by git-cliff -->
# Changelog

All notable changes to this project will be documented in this file.

## [codemod-cli@1.7.7] - 2026-03-19

### 📚 Documentation

- *(feedback)* Update oss quickstart & add analytics (#2040)

### ⚙️ Miscellaneous Tasks

- Bump version to 0.1.13 in package.json
- *(bump)* Bump codemod crates version to v1.7.7 (#2042)

### Feat

- *(cli)* Remove @latest from npx codemod (#2041)

<!-- generated by git-cliff -->
# Changelog

All notable changes to this project will be documented in this file.

## [codemod-cli@1.7.6] - 2026-03-18

### 🚀 Features

- *(cli)* Bash command prompt (#2037)
- Add shard step action for file migration and grouping (#2036)

### 📚 Documentation

- Ai-native cli updates (#2033)

### ⚙️ Miscellaneous Tasks

- *(bump)* Bump codemod crates version to v1.7.6 (#2038)

<!-- generated by git-cliff -->
# Changelog

All notable changes to this project will be documented in this file.

## [codemod-cli@1.7.5] - 2026-03-13

### 🚀 Features

- *(cli)* Add support for directory snapshot testing (#2029)

### 🐛 Bug Fixes

- Update agentic steps to enhance sandbox handling for codex

### ⚙️ Miscellaneous Tasks

- *(bump)* Bump codemod crates version to v1.7.5 (#2034)

<!-- generated by git-cliff -->
# Changelog

All notable changes to this project will be documented in this file.

## [codemod-cli@1.7.4] - 2026-03-13

### 🚀 Features

- Update resolve_expressions to support matrix context in expressions

### ⚙️ Miscellaneous Tasks

- *(bump)* Bump codemod crates version to v1.7.4 (#2031)

<!-- generated by git-cliff -->
# Changelog

All notable changes to this project will be documented in this file.

## [codemod-cli@1.7.2] - 2026-03-12

### 🚀 Features

- Set RUST_LOG environment variable to error in build_agent_command
- Implement retry logic for HTTP requests in CloudStateAdapter

### ⚙️ Miscellaneous Tasks

- *(bump)* Bump codemod crates version to v1.7.2 (#2024)

<!-- generated by git-cliff -->
# Changelog

All notable changes to this project will be documented in this file.

## [codemod-cli@1.7.1] - 2026-03-11

### 🚀 Features

- Enhance TUI event handling and logging (#2021)

### ⚙️ Miscellaneous Tasks

- *(bump)* Bump codemod crates version to v1.7.1 (#2022)

<!-- generated by git-cliff -->
# Changelog

All notable changes to this project will be documented in this file.

## [codemod-cli@1.7.0] - 2026-03-10

### 🚀 Features

- Add TUI for managing workflow runs (#2003)

### 📚 Documentation

- Move Community section above Enterprise in navigation (#2013)

### ⚙️ Miscellaneous Tasks

- *(cli)* Replace coro-code with rig (#2007)
- *(bump)* Bump codemod crates version to v1.7.0 (#2018)

<!-- generated by git-cliff -->
# Changelog

All notable changes to this project will be documented in this file.

## [codemod-cli@1.5.6] - 2026-03-06

### 🐛 Bug Fixes

- General fixes and improvements (#2010)

### ⚙️ Miscellaneous Tasks

- *(bump)* Bump codemod crates version to v1.5.6 (#2011)

<!-- generated by git-cliff -->
# Changelog

All notable changes to this project will be documented in this file.

## [codemod-cli@1.5.4] - 2026-02-26

### 🚀 Features

- *(cli)* Add output format option for structured logging support

### ⚙️ Miscellaneous Tasks

- *(bump)* Bump codemod crates version to v1.5.4 (#2000)
- 
## [codemod-cli@1.5.3] - 2026-02-26

### 🚀 Features

- *(logging)* Implement structured logging with JSONL support (#1997)

### 🐛 Bug Fixes

- *(cli)* Line ending normalization (#1996)

### ⚙️ Miscellaneous Tasks

- *(bump)* Bump codemod crates version to v1.5.3 (#1998)

<!-- generated by git-cliff -->
# Changelog

All notable changes to this project will be documented in this file.

## [codemod-cli@1.5.2] - 2026-02-25

### 🐛 Bug Fixes

- *(execution)* Handle module evaluation promise and surface errors

### ⚙️ Miscellaneous Tasks

- *(bump)* Bump codemod crates version to v1.5.2 (#1992)

<!-- generated by git-cliff -->
# Changelog

All notable changes to this project will be documented in this file.

## [codemod-cli@1.5.1] - 2026-02-25

### 🚀 Features

- *(docs)* Add codeblock themes for light and dark modes in styling (#1987)
- Support LESS in wasm builds
- *(jssg)* Cross-thread state management in jssg apis (#1988)

### ⚙️ Miscellaneous Tasks

- *(bump)* Bump codemod crates version to v1.5.1 (#1990)

<!-- generated by git-cliff -->
# Changelog

All notable changes to this project will be documented in this file.

## [codemod-cli@1.5.0] - 2026-02-19

### 🚀 Features

- Add web based report UI (#1980)

### 🐛 Bug Fixes

- Normalize entry path slashes on Windows (#1981)
- Improve JS code extraction from rolldown bundler output (#1983)

### 🚜 Refactor

- *(cli)* Replace if/else Option creation with then_some (#1982)

### ⚙️ Miscellaneous Tasks

- *(bump)* Bump codemod crates version to v1.5.0 (#1984)

## [codemod-cli@1.4.2] - 2026-02-13

### 🐛 Bug Fixes

- Support metrics in jssg test (#1975)

### ⚙️ Miscellaneous Tasks

- *(bump)* Bump codemod crates version to v1.4.2 (#1976)

All notable changes to this project will be documented in this file.

## [codemod-cli@1.4.1] - 2026-02-12

### 🚀 Features

- Add php, c#, c++, c, angular, ruby, elixir, css, html, and kotlin templates (#1859)

### 📚 Documentation

- Document jssg utils, jssgTransform, and rename (#1972)

### ⚙️ Miscellaneous Tasks

- *(bump)* Bump codemod crates version to v1.4.1 (#1973)

<!-- generated by git-cliff -->
# Changelog

All notable changes to this project will be documented in this file.

## [codemod-cli@1.4.0] - 2026-02-11

### 🚀 Features

- Add SHA256 hashing support for content modification detection in in-memory execution (#1960)
- *(mcp)* Add jssg metrics instructions (#1965)
- Dynamic linking and jssgTransform (#1966)

### 📚 Documentation

- Update campaigns doc (#1956)

### ⚙️ Miscellaneous Tasks

- *(bump)* Bump codemod crates version to v1.4.0 (#1968)

<!-- generated by git-cliff -->
# Changelog

All notable changes to this project will be documented in this file.

## [codemod-cli@1.3.13] - 2026-01-26

### 🚀 Features

- *(engine)* Add MetricsModule for metrics tracking

### ⚙️ Miscellaneous Tasks

- Bump jssg-types (#1943)
- Bump jssg-types
- *(bump)* Bump codemod crates version to v1.3.13 (#1946)

<!-- generated by git-cliff -->
# Changelog

All notable changes to this project will be documented in this file.

## [codemod-cli@1.3.12] - 2026-01-23

### 🚀 Features

- *(metrics)* Introduce metrics tracking for codemod executions (#1936)
- *(cli)* Semantic testing (#1937)
- Add cardinality to jssg codemods + jssg execution timeout (#1938)
- *(cli)* Agent-friendly-cli-enhacments (#1939)

### 📚 Documentation

- Update OSS maintainer (#1934)

### ⚙️ Miscellaneous Tasks

- Fix format errors
- *(bump)* Bump codemod crates version to v1.3.12 (#1940)

<!-- generated by git-cliff -->
# Changelog

All notable changes to this project will be documented in this file.

## [codemod-cli@1.3.10] - 2025-12-22

### 🚀 Features

- Add options for GitHub Actions workflow and monorepo workspace structure in codemod init

### 🚜 Refactor

- Simplify publish command by removing unused options and enhancing output formatting

### 📚 Documentation

- Add docs for publishing codemods
- Remove the Publishing page's icon and reorder in sidebar
- Fix publishing doc removing the wrong notice about using "first publish"

### ⚙️ Miscellaneous Tasks

- *(bump)* Bump codemod crates version to v1.3.10

<!-- generated by git-cliff -->
# Changelog

All notable changes to this project will be documented in this file.

## [codemod-cli@1.3.7] - 2025-12-21

### 🚀 Features

- Add optional semantic provider to InMemoryExecutionOptions
- Integrate virtual filesystem support across language providers
- Allow publishing packages using a custom bearer token

### 🐛 Bug Fixes

- Add the missing github token to npm-release
- *(npm-release)* Pull-request creation permission

### ⚙️ Miscellaneous Tasks

- Update license to Apache-2.0 and enhance npm release workflow
- *(bump)* Bump codemod crates version to v1.3.7

<!-- generated by git-cliff -->
# Changelog

All notable changes to this project will be documented in this file.

## [codemod-cli@1.3.6] - 2025-12-17

### 🚀 Features

- Add jssg-utils package with import manipulation utilities

### 🐛 Bug Fixes

- *(changeset)* Add package names to ignore list

### 🚜 Refactor

- Remove legacy code

### 📚 Documentation

- Add november 2025 updates (#1886)

### ⚙️ Miscellaneous Tasks

- Fix github link in website footer
- Setup oxlint and oxfmt
- Add changeset
- *(changeset)* Ignore crates/cli
- *(bump)* Bump codemod crates version to v1.3.6

<!-- generated by git-cliff -->
# Changelog

All notable changes to this project will be documented in this file.

## [codemod-cli@1.3.4] - 2025-12-11

### 🐛 Bug Fixes

- Fix workflow global package bug for insert or update (#1889)

### ⚙️ Miscellaneous Tasks

- *(bump)* Bump codemod crates version to v1.3.4

<!-- generated by git-cliff -->
# Changelog

All notable changes to this project will be documented in this file.

## [codemod-cli@1.3.2] - 2025-12-02

### 🐛 Bug Fixes

- *(scheduler)* Update task status check to exclude 'Failed' from terminal states

### ⚙️ Miscellaneous Tasks

- *(bump)* Bump codemod crates version to v1.3.2

<!-- generated by git-cliff -->
# Changelog

All notable changes to this project will be documented in this file.

## [codemod-cli@1.3.0] - 2025-11-28

### 🚀 Features

- Replace swc with oxc
- Semantic analysis for js
- Add semantic factory for configurable semantic analysis providers
- Support python semantics
- Allow optionally getting import statement as definition instead of resolving external
- Invalidate semantic cache after file modification

### 🐛 Bug Fixes

- Update button glow and intent logic in DesktopNavigation component (#1869)
- Revert to swc for transpilation

### 🚜 Refactor

- Update navigation labels from "Localization" to "Internationalization" and clean up unused imports in Desktop and Mobile navigation components (#1868)
- Rename definition and references methods

### 📚 Documentation

- Add docs for semantic analysis

### ⚙️ Miscellaneous Tasks

- Update pnpm lockfile and workspace configuration to include '@sanity/visual-editing' and bump 'next-sanity' version to 11.6.6 (#1866)
- Remove '@sanity/visual-editing' from pnpm lockfile and workspace, downgrade 'next-sanity' version to 8.5.0, and update middleware CSP to include Sanity origins (#1867)
- Fix lint errors
- *(bump)* Bump codemod crates version to v1.3.0

<!-- generated by git-cliff -->
# Changelog

All notable changes to this project will be documented in this file.

## [codemod-cli@1.0.18] - 2025-10-10

### 🚀 Features

- *(i18n)* Add new sections for BentoGrid, CaseStudy, Features, and Separators (#1808)
- Add repository choice into init (#1780)

### 🐛 Bug Fixes

- Fix jsonpath parsing and manipulation function

### 🚜 Refactor

- *(JobListingPage)* Remove ApplyToJobForm component and related markup (#1809)
- *(JobListingPage)* Remove CtaCard component and related markup for cleaner layout (#1811)
- Add implicit run params parser (#1783)

### 📚 Documentation

- Remove deprecated docs (#1802)
- Fix mcp path (#1804)
- New guides, nav improvements, and polishes (#1806)
- Improve tagging best practices guide (#1801)
- Add github button (#1812)

### ⚙️ Miscellaneous Tasks

- *(workflows)* Update yaml templates to include schema references and remove deprecated fields
- *(templates)* Use the latest version of jssg types in templates
- *(bump)* Bump codemod crates version to v1.0.18

<!-- generated by git-cliff -->
# Changelog

All notable changes to this project will be documented in this file.

## [codemod-cli@1.0.17] - 2025-09-25

### 🚀 Features

- *(runner)* Implement command execution with streaming output

### ⚙️ Miscellaneous Tasks

- *(bump)* Bump codemod crates version to v1.0.17

<!-- generated by git-cliff -->
# Changelog

All notable changes to this project will be documented in this file.

## [codemod-cli@1.0.15] - 2025-09-25

### 🚀 Features

- *(sanity)* Add linked image component (#1790)

### 🐛 Bug Fixes

- *(jssg)* Fix the issue with jssg tests finding expected files

### ⚙️ Miscellaneous Tasks

- *(bump)* Bump codemod crates version to v1.0.15

<!-- generated by git-cliff -->
# Changelog

All notable changes to this project will be documented in this file.

## [codemod-cli@1.0.14] - 2025-09-24

### 🐛 Bug Fixes

- *(engine)* Remove redundant task completion notification after task failure

### 📚 Documentation

- Update workflow docs (#1786)

### ⚙️ Miscellaneous Tasks

- *(bump)* Bump codemod crates version to v1.0.14

<!-- generated by git-cliff -->
# Changelog

All notable changes to this project will be documented in this file.

## [codemod-cli@1.0.13] - 2025-09-19

### 🚀 Features

- *(engine)* Powerful expression evaluation and conditional steps
- *(ai)* Introduce AI agent step capabilities with configurable prompts and environment settings
- *(ai)* Enhance AI execution with configurable LLM protocols and improved task management
- *(schema)* Add boolean params type support
- *(schema)* Add name and description to property types

### 🐛 Bug Fixes

- Fix hanging task execution notifications
- Fix disable analytic flag bug (#1781)
- Fix matrix_value omitting non-string values in scheduler)

### ⚙️ Miscellaneous Tasks

- Update workflow schema
- Add default feature to Cargo.toml
- *(bump)* Bump codemod crates version to v1.0.13

<!-- generated by git-cliff -->
# Changelog

All notable changes to this project will be documented in this file.

## [codemod-next@1.0.0-rc.10] - 2025-07-11

### ⚙️ Miscellaneous Tasks

- *(bump)* Bump codemod crates version to v1.0.0-rc.10 (#1599)

### Cli

- Fix onboarding steps (#1598)

<!-- generated by git-cliff -->
# Changelog

All notable changes to this project will be documented in this file.

## [codemod-next@1.0.0-rc.9] - 2025-07-09

### 🚀 Features

- *(engine)* Allow triggering tasks in terminal states (Completed, Failed) in addition to AwaitingTrigger

### 📚 Documentation

- Improve new CLI docs (#1594)

### ⚙️ Miscellaneous Tasks

- *(bump)* Bump codemod crates version to v1.0.0-rc.9 (#1595)

<!-- generated by git-cliff -->
# Changelog

All notable changes to this project will be documented in this file.


## [codemod-next@1.0.0-rc.8] - 2025-07-09

### 🚀 Features

- *(engine)* Initialize environment variables from parent process

### ⚙️ Miscellaneous Tasks

- *(bump)* Bump codemod crates version to v1.0.0-rc.8 (#1592)

## [codemod-next@1.0.0-rc.7] - 2025-07-09

### 🚀 Features

- *(docs)* Add new cli docs (#1549)
- Add Codemod name ASCII art to CLI commands (#1566)

### 🐛 Bug Fixes

- *(cli)* Improve language selection and clean up init templates (#1579)
- *(cli)* Hidden files can be relative too (#1583)
- Fix relative path detection for codemod (#1584) (#1584)
- Refactor code generation and improve TypeScript types (#1587)

### 📚 Documentation

- Add AugustinMauroy as a contributor for code, bug, and ideas (#1586)
- Validate & fix cli docs (#1588)

### ⚙️ Miscellaneous Tasks

- Remove unused dependencies (#1578)
- *(test)* Remove useless test (#1582)
- *(node-v)* Use 22 (#1581)
- *(bump)* Bump codemod crates version to v1.0.0-rc.7 (#1589)

<!-- generated by git-cliff -->
# Changelog

All notable changes to this project will be documented in this file.

## [codemod-next@1.0.0-rc.6] - 2025-07-02

### 🚀 Features

- *(cli)* Add windows-x86 and linux-arm64 support; remove unused wasm dir (#1567)
- Handle legacy packages

### 🐛 Bug Fixes

- *(auth-service)* Remove unnecessary database migration command from Dockerfile CMD

### 🚜 Refactor

- Return 410 GONE for deprecated endpoints and restrict old CLI to only `codemod run` (#1565)

### 📚 Documentation

- Remove workflow engine api reference (#1568)

### ⚙️ Miscellaneous Tasks

- *(legacy)* Switch to legacy database schema
- *(release)* Downgradew @clerk/fastify to version 0.6.47
- *(lint)* Fix lint issues
- *(release)* Release codemod CLI to the legacy channel (#1570)
- *(release)* Update release script to publish to legacy tag and remove unused scripts (#1572)
- Fix a lint error
- Update rust and ast-grep version (#1575)
- *(bump)* Bump codemod crates version to v1.0.0-rc.6 (#1576)

<!-- generated by git-cliff -->
# Changelog

All notable changes to this project will be documented in this file.

## [codemod-next@1.0.0-rc.1] - 2025-06-14

### 🚀 Features

- *(docs)* Cs interactive demo (#1527)
- *(docs)* Add interactive guides for insights & migrations (#1528)
- Merge butterflow into codemod (#1535)¡
- Add testing framework to codmeod CLI (#1536)

### 🐛 Bug Fixes

- Move types export from ts file into cts file (#1506)
- Remove test scripts (#1510)
- Hide navigation link (#1513)
- Fixed ui issues on header dropdown (#1515)
- *(cli publish)* Fix namespace resolution and add Content-Type header (#1521)
- *(website)* Update navigation item (#1534)

### 🚜 Refactor

- Unify Platform and Solution dropdowns into HeaderDropdown (#1509)

### 📚 Documentation

- *(update)* Codemod insights announcement (#1517)
- *(package-requirements)* Correct typo & indentation (#1519)
- Add JakobJingleheimer as a contributor for doc (#1520)
- Add sid-maddy as a contributor for doc (#1526)

### 🎨 Styling

- *(docs)* Fix typo in title (#1518)

### ⚙️ Miscellaneous Tasks

- Update readme (#1529)
- *(release)* Update release pipeline to manually specify versions (#1537)
- *(release)* Create a PR for version bump instead of pushing to main
- *(bump)* Bump version to v0.0.1 (#1539)
- *(release)* Remove paths-filter job from cargo release (#1540)
- Remove the unused release workflow (#1541)
- *(release)* Update cargo release workflow to allow rc versions
- *(bump)* Bump codemod crates version to v1.0.0-rc.1 (#1542)
- *(release)* Update GitHub Actions workflow to reflect new versioning format (#1543)
- *(bump)* Bump codemod crates version to v1.0.0-rc.1 (#1544)
- *(release)* Update version extraction regex in GitHub Actions workflow to support new format (#1545)
- *(bump)* Bump codemod crates version to v1.0.0-rc.1 (#1546)
- Rename workflow from 'Release' to 'Cargo Release'
- *(release)* Update workflow to create pull requests for changelog updates
- *(release)* Set base branch for changelog update pull requests

### Update

- *(docs)* Add migration analyzer doc (#1511)
- *(docs)* Codemod learn & cli (#1525)
