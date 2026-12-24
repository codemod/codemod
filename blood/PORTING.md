# Porting the CLI from Rust to Blood

Each crate in `crates/` gets a Blood package here with the same behaviour. A Rust crate stays, and
the CLI keeps using it, until its Blood package passes the same tests. `compare/` prints what the
port does with the same input as the Rust crate, to diff the two.

## Commands

Build the Rust engines first, and again when `crates/engines` changes: `engines/build.sh`, then
delete `.blood/`, which keeps a copy of the old library. A new dependency or member needs
`blood pkg lock`.

The program is `blood build codemod -o FILE`. A release needs the page of the report in it: run
`pnpm --filter codemod-report-ui build`, then `UPDATE_REPORT_PAGE=1 blood test report_server`,
which writes it into `report_server/page.blood`. Do not commit that.

```sh
export PATH="$HOME/.blood/bin:$PATH" DEVELOPER_DIR=/Library/Developer/CommandLineTools
blood check && blood test && blood lint
```

The tests of `e2e` run a built program and fail without one: name it in `CODEMOD_BIN`.

After a change in `docs/`, `UPDATE_AGENT_DOCS=1 blood test agent_docs` writes the pages again that the
program carries.

The add-on for Node.js is `sh node_addon/build.sh codemod.node`. The npm package's tests run on
Blood alone with
`CODEMOD_BINARY=$PWD/codemod_bin CODEMOD_NODE_ADDON=$PWD/codemod.node pnpm --filter codemod test`.

The playground, which runs JavaScript codemods in a browser, is `playground` compiled to WebAssembly
with `crates/engines/web` linked in, and `playground_npm` is the package around it:

```sh
sh playground/build.sh playground_npm/sandbox.wasm
sh playground/native.sh && blood test playground
```

`build.sh` takes the `wasm-ld` of a Rust toolchain; `LINKER_TOOLCHAIN` names another one.

`DEVELOPER_DIR` works around the linker of Xcode 16.2, which cannot link Blood's test binaries.

## Rules

- Keep behaviour, messages and file formats identical to the Rust crate. Port its tests with it,
  and add none that only restate the code.
- Reorganize and clean up along the way: the Rust crate's file layout and helpers are not a model,
  only its behaviour is.
- Third-party engines without a Blood version (tsrs, ty, rust-analyzer, oxc, ast-grep) stay in Rust
  behind one C library. Everything we wrote ourselves moves.
- Only the CLI writes to the terminal, as before.
- HTTP goes through `web.Web`, never Blood's `http` or `tls` packages: its TLS is unaudited and our
  requests carry tokens. The live layer calls the Rust C library; tests use `Web.Canned`.
- A package that is not finished stays out of this workspace, because one syntax error stops every
  other package from being checked. Work in a scratch workspace and copy it in once it passes.

## What Rust habits turn into

- `dyn Trait` and stored callbacks: an enum with a `match`, a `service` with layers, or a callback
  parameter. A closure cannot be stored.
- A `match` binding is a copy, never a way to change the enum: keep changing state in a struct
  beside a plain enum.
- `serde_json::Value`: `std.json.Value`. The CLI builds serde_json with `preserve_order`, and
  Blood keeps key order too.
- `serde` structs: `@derive(std.Json)`, or a hand-written `to_json` where fields are left out.
- `Path`: `str`. `Duration` and `Instant`: `u64` nanoseconds from `std.sys.Clock.now()`.
- Test files share their package's namespace, so a helper's name must be free in all of it.
- `IoChild.pid()` is 0 once the child is reaped, and `kill(0)` signals our own process group:
  keep the pid from the start (`agents.Group` does).
- A package that calls C, or `std.sys.ProcSys`, lists the symbols under `ffi` in its manifest, and
  the packages that depend on it say `allow_ffi: true`.

Also worth knowing:

- All files of a package share one namespace, tests included. A test named with one word clashes with a function of that name, and a local variable hides a function of its name.
- A closure parameter that can fail makes its function generic over the error: `read: Tree -> T fails E`, with `fails { Bad, E }` on the function. Closure literals have no parentheses: `{ line => .. }`, `{ _, _ => () }`.
- A `catch` arm names its error type: `catch { SendError.Scarf(_) => .. }`, not `.Scarf(_)`.
- A leading-dot `.Some(x)` needs an expected type: annotate the binding, or write `Option<T>.Some(x)`.
- A list for `std.json.Value.List` comes from a `Vec` by `let Vec { items } = values`.
- `std.url.push_query` adds no `&`: put it in between yourself.
- Tests use `?` without declaring `fails`. Temporary directories come from `std.r#test.with_temp_dir`.
- `Fs.stat` and `Fs.exists` are about a link itself, not its target: use `Fs.stat_follow_os(std.path.OsPath.from_str(path))` where Rust's `is_file()` or `metadata()` stood.
- `Fs.list` skips names that are not UTF-8: use `list_lossless` before deleting. `Fs.remove_all` and the like need the same care.
- `priv fn Type.method` is visible in its own file only, tests included; plain `priv fn` in the whole package.
- `IoKind.message()` has no ` (os error N)`, which Rust prints: see `grep_proxy.io_text`.
- `std.text.lines` drops a carriage return at the very end, and `trim` knows only ASCII white space, unlike Rust.
- `regex` accepts look-around and `\0`; Rust's refuses both.
- An add-on for Node.js is a `cdylib` whose `napi_*` are left undefined. Blood has no field for that
  linker flag and takes none from `BLOOD_CC`: with `BLOOD_DIRECT_LD=0` it links with the `clang` on
  the `PATH`, which `node_addon/linker/clang` stands in for. (`staticlib` refuses packages with
  linker flags, and `engines` has some.)
- Blood cannot name the address of a function. Where C wants a callback, a C source in the package
  hands it out (`node_addon/addresses.c`), for a function marked `@c_fn`.
- In an `extern service`, `[T]` is two arguments, pointer and then length. For the other order,
  write the length yourself and mark the pointer `@ptr`.
- `std.sys.Fs` calls that resolve a path are slow enough to show in a loop over every node: keep
  what they said.
- A linear field cannot be assigned over: use `std.mem.replace` and consume what was there.
- A closure inside a closure can be refused: use a loop.
- `assert` takes no message and there is no `panic`: a test fails with `fail`.
- Array literals in a `for` hold elements of one type and one length; what the loop keeps has to be cloned.
- A program's own arguments start at `Env.arg(0)`.
- Numbers print differently from Rust: `expr.short_float` and `expr.plain_float` print them as Rust does.

### The language

- `?` on an `Option` raises `std.NotFound`. `(try f()).ok()` makes an `Option` of a result.
- `try { a()?; b()? } catch { X { .. } => .., Y { .. } => .. }` handles several kinds of failure; a bare `try` wraps one.
- `match (try f()) {` needs the parentheses, and so does a trailing closure in a condition: `while f({ x => .. }) {`.
- `scope { .. }?` and `m.with_mutex({ .. f()? .. })?` are refused: bind the result first.
- `x.clone()` of a view can still be a borrow: `.to_owned()` is a copy.
- A map is iterated through `keys_view()`, `values_view()` or `entries()`; `[:]` is not an empty map.
- An index inside a character that is not ASCII traps: walk with `char_indices`.
- `"$x"` interpolates, so `$` before a letter is written `$$`. `r#"..."#` does not interpolate.
- There are no type aliases, byte literals or `\` line continuations. A `for` header takes no struct literal.
- Two closures of one call cannot both change the same variable; pattern bindings cannot be `mut`.
- In a `bundle` list, a line without a comma at its end ends the list.
- A package cannot be a symbolic link.
- A name that ends in `_spec.blood` is taken for a test file.
- Files named `workspace.blood` or `package.blood` are read as manifests, wherever they are.
- `match try f() {` does not parse; `match (try f()) {` does. `try` wraps one kind of failure: for more, annotate the binding `Option<T>`.
- The default of a field cannot be a tuple. A `Map` has `modify`, and no way to borrow a value mutably.

- `[x, y]` is an array: annotate the binding `Vec<T>` to push to it or pass it as one.
- `fail std.NotFound {}` needs the braces. `str.find` and `Vec.remove` fail with `NotFound`.
- `match f() ?? return .None {` does not parse: bind it first.
- There are no range patterns, no spread in lists and no bytes of a `str` (`std.bytes.of_str`); character literals are ASCII.

### Services and layers

- A layer cannot use the services of the `provide` it is in: nest another `provide`. Two layers of one service in a `provide` are ambiguous.
- An extern service in a `needs` row spreads to every caller. `engines` wraps the C library, and nothing outside of it names `C`.
- Workers cannot reach `std.sys.SystemEnv` or `std.sys.Host`. A shareable layer takes the environment as an argument and provides `std.sys.Env.Fixed`.
- `Tty`, `Signals` and `Env` belong to the main task. A run executes in a `fork`, and what it wants to ask is posted to `running.Desk`, which the main task attends.
- A run or a server cannot be started from inside a layer: hand the data back, and start it from a function.
- Test layers count with `Shared.new_atomic`, which `Shared.release_atomic` ends; a plain `Atomic` cannot be the parameter of a layer.

- A layer with parameters cannot be part of a `layer X = {..}`: provide it beside it.
- A `provide` with failures inside is caught from outside: `(provide {..} { f()? }) catch {..}`.
- "cannot provide layer X in a non-entry function without holding its service" means that something X needs is missing.
- A shareable service's layer cannot hold a `linear struct`. A plain struct with linear fields works,
  and one that is not released is still refused.
- "recursive queries did not converge" comes from functions that call each other with `mut`
  parameters and services: leave one recursive function, and let the others return what to do.
- "unsupported construct: layer_step" is about the state of a layer: make it in a function, and keep
  one struct instead of several states.
- A generic struct cannot be shared between tasks, even with `V: std.Shareable`: write it for one type.
- An enum prints with its type's name (`Kind.ExprName`), which matters when the text goes to C.
- A dependency with `caps` or `allow_ffi` has to be granted by every package on the way to it.

### Tasks

- There are as many workers as processors. Blood's own waits lend theirs; calls into C keep it. `par_map` is for work, `fork` for waiting.
- Cancellation is cooperative: `std.tasks.scope_cancelled()`. `std.tasks.sleep` fails when canceled; `Channel.recv` is woken by `close()` only.
- One `fork` per loop: two that share a local `Shared` pass `check` and are refused by `build`. Post an enum of the kinds of work instead.
- A local `Shared` is linear, so `?` after it is refused: keep it in a layer.
- `Task.cancel` does not wait for the task.
- `std.tasks.all_n` cancels the others at the first failure.
- Dropping a QuickJS runtime while its code still waits aborts the process: end the session first.
- Items of a `par_map` that wait for later ones hang, since the pool is fixed: use `scope { fork }`.
- There is no reader-writer lock. A cache that every task reads all the time belongs in several
  parts, each with its own lock (`semantic_js.Memo`), and a lock is never held while the disk is read.
- `return` in a `with_mutex` closure leaves only the closure.
- A service that is not shareable cannot be heard from a worker. Send what happens through a
  `Channel`, and let the caller's task tell it (`transforms.Transform.on_files` does).

### The system

- `std.sys.Fs.write` creates files as 0600 and replaces links: use `paths.write`. There is no chmod, so the mode is given when a file is created: `open_mode_os`.
- `std.path.resolve` accepts a last part that is not there, and keeps the case that was typed: use `layout.canonical`.
- `spawn_io` looks in the real PATH, not in the one of the environment it is given: resolve with `std.sys.which`.
- `Fs.read_text` fails for text that is not UTF-8.
- `Fs.remove` also deletes an empty directory.
- `std.text.str_width` counts control characters as nothing. `std.url` has no UTS 46.
- Rust sorts a `PathBuf` by its parts (`bindings/` before `bindings-safe`): use
  `selection.path_order`, never the order of `str`.
- "cannot create direct native scratch" means that the disk is full.
- `check` and `test` accept a few things that `build` refuses. Build a program that uses a package before calling it done.

### Tests

- A failed `assert` ends the process at once: no `defer` runs, and children and temporary folders stay.
- `fail SomeError { .. }` prints only a tag: use `std.r#test.assert_msg(ok, text)` for a reason that can be read.
- A test is stopped after 30 seconds.
- Provide `std.sys.Env.Fixed(std.sys.Env.snapshot())` around a `scope`, or it is refused with `worker_violation`.
- What a `*_tests.blood` file declares is not in the built program.
- Tests run unoptimised: measure speed on a built program.
- `Asserts` cannot go into a `fork`: return what was found and check it outside.
- When answers differ with many tasks but always by the same number, suspect the order of the
  questions before a race: ask Rust in the same order. Compare Rust with itself as well: some of its
  answers change from run to run.
- Recorded cases miss things. Write dense ones, and plant a bug to see that they find it.
- The tests of `semantic_rust` name a toolchain (`shop_tests.blood`), as rust-analyzer cannot expand
  macros with an older one. Raise it with the one of this repository.
- Real code is not enough either: 617 files did not show a bug that was planted in the tables. Plant
  one for each feature, and write a small generator where it goes unnoticed. Check first that the
  code can be reached at all.
- A library without a function that a workspace still declares fails at link time, which `blood test`
  reports as "refused".
- One `blood test` with all packages is faster than one for each, and `.blood` grows by gigabytes.
- ty now and then gives other answers, in the Rust program too: repeat a run before trusting a
  difference.
- `Tasks.Deterministic` works on the interpreter only, not with `--engine native`.

## Status

The CLI, the engine, the analysis of the three languages, the add-on for Node.js and the playground
are ported. What stays in Rust is `crates/engines`, one C library around other people's engines:
QuickJS, ast-grep and its grammars, oxc and its resolver, tsrs, ruff, ty, rust-analyzer, rolldown,
reqwest and ed25519-dalek. It uses none of the other crates here, and hands out syntax trees and
answers; what they mean is decided in Blood.

The other Rust crates are all still here, because they are what npm ships.

Everything runs on macOS; Linux and Windows have not been tried.

| Rust | Blood | Checked by, besides the crate's own tests |
|---|---|---|
| `agents` | `agents` | arguments, environment, stdin and events of all 18 agents. Not run: Windows, `tests/live.rs` |
| `models` | `expr`, `models`, `yaml_value` | 10,334 expressions, 30 templates, 3,257 workflow files. `schemas/workflow.json` still comes from `cargo xtask schema`; a test makes 1,229 workflows from it, which the parser has to take or refuse |
| `runners`, `llrt-capabilities`, `telemetry`, `state` | `runners`, `capabilities`, `telemetry`, `state`, `redact` | what telemetry really sends; run stores written by either program and read by the other. No event for a panic: Blood has no hook for it |
| `tree-sitter-loader` | `grammars`, `engines` (`parsers.blood`) | three parsers in a real cache |
| `grep-proxy` | `grep_proxy` | 18,966 inputs and 34 fill sequences |
| `core` | `core`, `target`, `selection`, `params`, `repository` | pull requests against local remotes, archives, manifests |
| `deps` | `deps` | 906 cases; differences are wording only |
| `testing-utils` | `testing_utils`, `line_diff`, `strictness` | 2,576 cases, 1 differs |
| `ai` | `ai` | canned responses only |
| `workflow` | `workflow`, `workflow_build`, `compat`, `assess`, `runs`, `run_events`, `run_control` | the 60 workflow and 22 control end-to-end tests, and 739,000 builds of workflows (`workflow_build`). `agent(...)` steps have not been compared with Rust |
| `node` | `node_addon`, `hosted` | the 116 npm tests with the Blood add-on and program; the tree API compared on 1,271 files (430,000 nodes) with no difference |
| `mcp` | `mcp`, `agent_docs`, `package_check`, `agent_commands` | the same requests to both servers. Not tried: feedback, telemetry through a proxy |
| `cli` | `codemod`, `command_line`, `args`, `console`, `diagnostics`, `running`, `run_commands`, `run_guards`, `run_telemetry`, `workflow_cases`, `jssg`, `upgrade`, `v1_cli`, `publishing`, `report_server`, `local_server`, `feedback`, `auth`, `commands`, `init`, `templates`, `skill_install`, `harness`, `self_update`, `settings`, `behavior`, `behavior_live`, `progress`, `agent_log`, `ai_commands`, `managed_updates`, `launcher_ui`, `screen`, `e2e` | the 137 Rust end-to-end tests, 30,000 command lines, and the output of 145 commands beside the Rust program |
| `engines` | `engines`, `syntax`, `js`, `web` | HTTP, JavaScript, bundling, syntax trees and module resolution through C |
| `codemod-sandbox` as WebAssembly | `playground`, `playground_npm` | 22,741 cases beside the published 0.1.9; every difference comes from ast-grep 0.45 or from a bug that was fixed here since. Tried in a browser's worker, not in the studio. The parsers of Bash, Haskell, Lua, Scala, Swift and XML were not tried |
| `codemod-sandbox` | `sandbox`, `transforms`, `step_code`, `each_file`, `rules`, `edits`, `staging`, `target_fs` | 58,740 cases of edits and files, and 20 scripts that fail |
| `language-core`, `language-flow` | `language_core`, `flow` | 429,439 recorded questions |
| `semantic-factory`, the limits on files in `core` | `semantics` | the crates' own tests |
| `language-javascript` | `javascript_facts`, `semantic_js` | the facts of 204,904 files; 55 cases with 223,550 questions, and 451,919 questions about one real project |
| `language-python` | `python_facts`, `semantic_python` | the facts of 149,000 files, where only files that make Rust panic differ; about 105,000 questions in nine modes, and `pip` and the standard library. Not covered: notebooks |
| `language-rust` | `rust_facts`, `semantic_rust` | the facts of about 67,000 files; 210,196 questions, and about 14 real crates |

Known differences:

- Odd wording (JSON and YAML errors), the last digit of three trigonometric results, and the order
  in which parallel work reports.
- A wrong argument is told as `int` or `float` from the number itself.
- A pattern whose hole is outside of the node is an error.
- An object that is no `Error`, thrown in a workflow's body, is told as `String(error)`.
- `jssg list-applicable` parses a file as the rule's language, and `jssg test` can be interrupted in
  a loop.
- Each file is resolved with the `tsconfig.json` nearest to it.
- Only the parser that is needed is downloaded, nothing is for an unknown name, and the reason of a
  failure is in the error, not in a warning on stderr.
- Selectors have no limit on memory.
- Python: a type question about a name outside of ASCII is answered, where Rust panics, and calls
  that need types go on without them when ty fails. Lists that Rust gives in random order are sorted.
- Rust: a project is loaded at the first question about it, a failed load writes no warning, and
  some wrong types in fields of a `Cargo.toml` that nothing reads are not reported.
- The real path of a file is looked up once in a run (Python, Rust).
- The add-on for Node.js words a few errors of misuse differently, and throws where the Rust one ends
  the process: a pattern of several nodes in `findAll`.
- The playground refuses a pattern that is only `$$$` or `$$$A`, as the CLI does, and very small runs
  take about 1 ms instead of 0.3.

## Suspected bugs in the Rust CLI

Found while comparing the two programs. The port behaves the same unless noted, so each needs a
decision and then a fix in both.

Security findings do not belong in this file: report them privately.

Wrong results:

- `workflow upgrade` on a folder above the package checks the wrong paths, so it can upgrade a
  package that then cannot run (`compat/load_check.rs` joins `converted.to` to the target).
- `codemod cache` looks in `~/Library/Application Support` on macOS; downloads are in
  `~/.local/share`.
- `ai update` installs the same version again each time, and refuses archives that are sent with
  `Content-Encoding: gzip`.
- The launcher shows the diffs of a nested codemod under the wrong step.
- `skill install` needs the registry for a local bundle.
- The Goose, Codex and OpenCode settings lose comments, or get wrong paths with `$CODEX_HOME` and
  backslashes.
- A changed file that a callback imports does not change the callback's id when its name has a dot
  in it (`./a.b`, `resolve_relative`), and a file with a syntax error is imported as far as it parses.
- An error while an implicit run is parsed again ends as "No command provided".
- `--control stdio` can cut its last line of JSON.
- In a dry run, `mkdirSync`, `statSync`, `unlinkSync` and writing
  over a folder differ from what the disk does.
- `readdirSync` with `withFileTypes` fails for a folder that has a link in it (`curated_fs.rs`).
- `jssg exec` drops what a script prints with `console.log`.
- `jssg list-applicable` parses each file by its extension, not as the rule's language. The port
  parses it as the rule's language, as `jssg run` does.
- Without a workspace, call graph questions build the table of callers again each time
  (`language-flow/src/query.rs`), and long chains of builder calls are slow.

- The analysis of JavaScript, in `language-javascript`: callers depend on which ignored files were
  asked about before; the walk skips `.mts` and `.cts`; without a workspace, definitions use the old
  symbols after a text changed; the exports of a package are kept when its files change; an
  unreadable file is an error only the first time.
- The analysis of Python, in `language-python`: with types on, a name outside of ASCII panics
  (`split_top`); `resolve_export(package, "models.Order")` gives the module `models`; types and
  importers stay as they were after a text changed; the list of entry points ignores the language.
  ty itself does not always give the same definitions with several threads.
- The analysis of Rust, in `language-rust`: without a workspace, callers are collected once, and
  entry points come only from files that were asked about; the order of trait implementations
  changes with several tasks; each file gets a database that is never dropped.

- The facts about JavaScript: an `enum` and an import of a type get the kind Unknown, a parameter
  with a type and a default has no declared type, and at the top of a file one write under an `if`
  makes every key of a table unknown (`registry_if_scope`).
- The facts about Python: a decorated function before a comment that ends in a lone carriage return
  panics (`flow.rs`; the port gives its facts); `elif` tests, and the targets of augmented and
  annotated assignments, are visited twice; expressions in the format of an f-string are not looked
  at; the headers of `with` and `for` are not searched for marked calls.
- The facts about Rust: a name after a dot in a macro's arguments is skipped (`0..n`), constants and
  statics are not limited to the workspace, and ranges can come from a macro's own file.

Crashes and hangs:

- `jssg test` and `jssg run` hang on an endless loop, abort when a waiting transform times out, and
  panic on an unknown language.
- The sandbox can abort the process while it waits for JavaScript: `AsyncRuntime::idle()` of
  rquickjs-core 0.11 drops what it still uses (`sandbox/engine/worker.rs`, two places). The port has
  a loop of its own.
- `ast_grep/splice.rs` can cut a slice outside of the text and panic.
- `jssg run --dry-run` hangs when a transform reads a named pipe, and reads whole files where it needs
  only their size (`curated_fs.rs`).
- The MCP server ends at an unknown method or a malformed line, and prints the test report into its
  own protocol. The port sends only JSON there.
- `dfs_cycle_detect`, and `compat::translate` with duplicate node ids, do not end.
- The test report cuts text inside a character and panics.
- The definition of a member never ends when a builder's variable is assigned many times
  (`q = q.where(1)`, 30 times), in the port as well.
- `publish` leaves its archive in the temporary folder after a failed upload.
