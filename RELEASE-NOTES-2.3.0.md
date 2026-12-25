# Codemod 2.3.0

Full list: the 2.3.0 entry in the [CLI 2.0 changelog](https://docs.codemod.com/community/workflows/changelog).

## Highlights

- **Run official packages by their short name.** `npx codemod pqc-audit` runs `@codemod/pqc-audit`. On the public registry, a bare name looks in `@codemod` first, so nobody else can take an official package's short name. A custom registry looks up bare names as written. Write `@/name` to run an unscoped package with the same name.
- **Share run reports with their diffs.** `--share` (or **Share** in the local report) publishes a link. Diffs are included by default, with secrets, keys, `.env` and credential files left out or redacted. `--no-share-code` shares without diffs.
- **Search the registry with several words.** `codemod search legacy logger` now works.
- **Less time and memory on most big repositories.** Across our pqc-audit test corpus, total time dropped to about three quarters of 2.2.1's and median peak memory to about 0.7 of it; a few repositories got slower (see "Changes that may affect you").
  - `forEachFile({ semanticScope: "selection" })` (experimental) keeps whole-workspace lookups (references of an export, callers, importers, entry points) to the step's selected files.
  - Multi-step Rust workflows reuse rust-analyzer's workspace between steps.
  - Rust workspaces with `cfg` variants use far less memory (pqc-audit on a 660-file Rust repo: 6.3 GB to 2.7 GB peak). `callers` analyzes each variant once, and neighboring variants share unchanged analysis. It is faster than 2.2.1 on most crates and always uses less memory (a 2-file crate: about 3.6 s and 0.95 GB, from 7.3 s and 1.45 GB); a repository with nested Cargo workspaces can take longer per step (see "Changes that may affect you"). On trait-heavy code it can be somewhat slower, because it now finds trait and macro callers 2.2.1 missed (callers inside standard-library macros such as `println!` or `vec!` need a Rust toolchain with the standard-library source; without one, only the project's own `macro_rules!` macros count): on rustls, the callers of `encrypt` take 27 s instead of 21.5 s (1.5 GB instead of 2.1 GB), and 2.3.0 finds 14 trait callers where 2.2.1 found none.
  - Data flow on recursive code is faster (pqc-audit on zod: 55.8 s to 18 s).
  - Python definition lookups and queries on large JavaScript bundles skip repeated work.
- **Ctrl-C pauses a run** and exits `130`. You can resume it. Press Ctrl-C again to quit at once.
- **Scaffold without prompts:** `codemod init <path> --no-interactive` (add `--skip-install` to skip the package manager).

## Fixes

- Python `references()` of a method includes its `self.m()`, `cls.m()` and `super().m()` uses (the ones `definition()` resolves to it), so a rename built on it no longer misses them. 2.1 compatibility mode is unchanged.
- Many semantic-analysis fixes for Rust, Python and TypeScript: aliases and re-exports, macros, trait implementations, Python `self.x`/`cls.x`, project references, JSX in `.js` files and more.
- 2.1 compatibility mode behaves more like 2.1: `root.write()` on a file `references()` or `definition()` found works in `jssg run` and in `workflow run` (registry packages such as `remove-statsig-feature-flag` failed there), later lookups see the write, `codemod:metrics` works again, and `references()` stays under `semanticAnalysis.root`.
- Registry requests time out and retry. A failed legacy package download now fails the run.
- Workflows can delete and move files that are not text (images, binary snapshots, Latin-1 files), and a dry run lists them as "Binary file added/deleted" instead of a garbled diff (#2579). A file a workflow changes but can't read now fails the step and names the file, instead of being skipped silently. Deleting a file and creating it again in one commit replaces it.
- `codemod ai` setup: adds the hosted MCP server, merges configs and backs up what it replaces, and stops rewriting its files every session. `sdk-migration` is now opt-in.
- The `codemod` skill and the MCP server's instructions tell agents when a codemod is the right tool, including for small changes.
- No more crash when a filename with multibyte characters is cut short in progress output.
- On Linux, closing the terminal at a prompt no longer leaves the CLI running at full CPU, and `SIGHUP`, `SIGTERM` and `SIGINT` end it there. A run stops with exit code `130`, approves nothing and records no answer, so `workflow resume` asks again. This is untested on macOS and Windows.
- A `choose()` prompt starts on the workflow's `default`, so Enter picks it. It started on the first option.
- Ctrl-C, Ctrl-D or Esc at a `choose()` prompt pauses the run with exit code `130`, and `workflow resume` asks again. It used to take the default and go on. In the launcher, Ctrl-C still asks you to confirm.
- As in 2.2.1, deleting a file in one `forEachFile` callback makes room for another callback to rename its file onto that path, at any `concurrency`. A rename cannot overwrite a file that stays.
- The Node.js host (`runWorkflow`, `codemod/testing`) commits a step's file changes through the same checks as the CLI, so clashes fail there too.
- A run that finishes with failed files is recorded as such: its record keeps exit code `2`, and `workflow status` and `workflow list` show it as `partial`. Before, the process exited `2` while the saved run said `succeeded`.
- After a file that is not text is moved, a dry run's later steps see it at its new path (`files.exists()`, `files.list()`), so a dry run takes the same branch as the real run.

## Changes that may affect you

- **Uncommitted changes stop a file step only for the files it would change.** 2.2.1 refused to write whenever the repository had any uncommitted change. Shell, agent, `install-skill` and managed Git steps can change any file, so they still check the whole checkout. Codemod notes which files are uncommitted once, before the run's first write, so edits you make to other files after that aren't detected.
- **File steps refuse files with several hard links** on Unix, even with `--allow-dirty`. 2.2.1 changed them, along with every other name for the same file.
- `commitChanges()` checks every pair of callbacks for overlapping edits, and for a standalone delete of a file that another callback explicitly replaces by deleting and recreating it (or moving onto it). Every callback in a clash fails and names the others, with `concurrency` too; other callbacks' changes are still written. With `concurrency`, commits a callback makes after an `await` are normally checked together with the rest of its batch.
- `files.list(glob)` skips ignored files. Pass `{ includeIgnored: true }` to list them.
- **`workflow status` and `workflow list` say `partial` for a run that finished with failed files**, with `exitCode: 2` in their JSON. They used to say `succeeded` with `exitCode: null`. A script that checks for `succeeded` after an exit `2` will see the new word. Runs saved by older versions show the same way. The stored status itself is unchanged, so 2.2 still reads these runs. `workflow resume` on such a run says it is already finished, as before.
- **Node.js host:** a callback whose file changes are refused no longer has its output in the step result, as in the CLI.
- **Rust: calls into a crate of the same workspace resolve to its source.** A call into another crate of the workspace (a path dependency) now resolves to that crate's code, not to an external crate of the same name. A codemod that matches calls by an external crate's name stops seeing them. `@codemod/pqc-audit` on a repository that contains the audited library reports fewer uses (rustls: 785 to 506).
- **Rust: nested Cargo workspaces are analyzed.** A Cargo workspace inside the target (an `examples/` workspace, say) now gets definitions and callers too, so codemods find more (pqc-audit on RuView, svix and mullvad: 196 more findings). Memory grows with the number of nested workspaces: sea-orm, with about 40 under `examples/`, went from 0.77 GB to 1.58 GB peak. Each step loads them again rather than keeping them between steps, so a repository with nested workspaces can take longer per step: on str4d/rage, with two (`fuzz/`, `fuzz-afl/`), the first `callers` step takes 13.5 s instead of 8.3 s in 2.2.1 (6.7 s without those folders).

## Known issues

- **A hard kill or a full disk while a step writes isn't safe to resume.** If the CLI is killed with SIGKILL, or the disk fills up, while a step is writing files, some files can be left half-written and `workflow resume` may apply that step's edits again. Ctrl-C and SIGTERM are safe. After a crash, check the target with `git diff` before resuming.
- **TypeScript generic tagged templates.** The TypeScript parser misreads valid code like ``tag<T>`...` ``. Lookups and edits around those lines may be wrong. The fix belongs in the upstream tree-sitter TypeScript grammar.
- **The `run_finished` event still says `succeeded`** (with `failed_files` above 0) for a run that `workflow status` shows as `partial`.
- **`workflow list` in text mode has no exit-code column.** A partial run shows as `partial` there; `workflow list --format json` and `workflow status` show the exit code.
- **A batch can run its callbacks twice.** With `concurrency`, when callbacks' shared commits edit one place in a file, or delete a file and put another at its path, the batch runs again one callback at a time. Those callbacks and their `ask()` calls run, and are billed, twice.
- **Stale text in a dry run after a non-text move.** In a dry run, a file that is not text moved over a source file leaves the old text in semantic lookups.
- **The local report server can outlive a stop signal.** With `--report` in a terminal, the open report server ignores `SIGTERM`, `SIGHUP` and a closed terminal; stop it with Ctrl-C. With `--no-interactive --report`, it still starts after `SIGTERM` stopped the run.
- **Exit code `101` after losing the terminal, in narrow cases.** If the terminal closes without a hangup signal during a step and the run then ends normally, the CLI can exit `101` with `--report` or `codemod <package>`. The run itself is saved correctly.
- **Filtering a `choose()` list loses the default.** If you type a filter and erase it, the highlight is on the first option, not on the `default`.
- **Step log write failures are not reported.** A workflow can exit successfully even when writing its step log failed. Check the log is there if you rely on it.
