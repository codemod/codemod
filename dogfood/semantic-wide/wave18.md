# Eighteenth wave: 6 more repos on the fixes-4 tip (24b7326)

Logs in `logs-w18/` (Rust after `cargo fetch`; before the fetch in `logs-w18/prefetch/`, with an empty CARGO_HOME
in `logs-w18/offline/`), every repo on 171cd09 in `logs-w18/r171cd09/`, fixture logs in `logs-w18/fx/`. Per-repo
notes in `notes/`. fixes-4 is still at 24b732697.

**Result: 51 right of 60.** One new Python finding (P37). The other misses are known: P11, T7, T20, R8, and R14
before `cargo fetch`. 171cd09 gives the same answers as 24b7326 on all 6 repos.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| python-dotenv | Python | 4fbc6ff | 10 | | 0.2s |
| parse | Python | 490e86c | 8 | q6 **P37**, q10 P11 | 0.2s |
| consola | TS | c47faac | 9 | q7 T7 | 0.1s |
| unstorage | TS | 5781aae | 7 | q5, q7 T7; q8 T20 | 0.1s |
| httparse | Rust | 226f30c | 8 | q5, q6 R8 | 30s |
| event-listener | Rust | 77004ac | 9 | q1 R8 (q3 R14 before `cargo fetch` and offline) | 46s |

## New finding in wave 18

- **P37 medium. Python `sources` ignores `return` and `raise` inside a branch.** parse `sources` of `group` at
  parse.py:698 lists 692 and 696, but 692 is followed by `return` at 694, so only 696 can reach 698.
  Fixture `py-sources-return-branch` (same on both binaries):

  ```python
  def f(a):
      if a:
          g = 1          # line 7
          return g
      else:
          g = 2          # line 10
      return use(g)      # sources: 7, 10   expected 10
  ```

  `g = 0` before the `if` (gives 15, 17, expected 15), a nested `if`, and `raise` in place of `return` all fail the
  same way.

## Known findings seen again

- **T7.** consola `sources` of `line` at reporters/fancy.ts:133 gives only `let line;` (113) and misses 119, 124
  and 130. unstorage `sources` of `value` at storage.ts:85 misses `value = new TextDecoder()...` at 81, and of
  `batch` at 240 misses `batch = {...}` at 233.
- **T20 (typed object literal).** unstorage builds its API as `const storage: Storage = { async removeItem() {...} }`.
  `def` of `storage.removeItem(key)` at storage.ts:357 is empty, while `callers` of the method finds 357, 399, 593,
  594 and the tests. This is the `Typed.create(1)` case of fixture `ts-object-factory`.
- **P11.** parse `callers` of `Parser.parse` misses 4 test calls on `parser = parse.Parser(...)`.
- **R8.** Rust `sources` drops every reassignment, compound ones too: httparse `size *= RADIX; size += ...`,
  `seen_obs_text = true` inside a loop, and event-listener `n -= self.notified` / `n -= 1`.
- **R14.** event-listener has no Cargo.lock. Before `cargo fetch` (and offline), `callers` of
  `InnerListener::wait_with_parker` is 0: the struct is declared inside `pin_project_lite::pin_project! {}`, and
  without the dependency's source every method of its impl loses callers and `def`, with no warning. Entry points go
  from 48 to 50 after the fetch. Controls that rule out other causes, all right on both binaries:
  `rs-pin-self` (Pin receivers), `rs-call-in-closure-arg` (calls in closures passed to `try_with`/`map`),
  `rs-struct-in-macro` (struct inside a local `macro_rules!`), `rs-pin-project-struct` (generic struct with a
  `PinnedDrop` impl inside `pin_project!`, deps fetched).

## Repros (one line each)

| Query | Repro |
|---|---|
| parse q6 | `./run.sh fx-py-sources-return-branch fx/py-sources-return-branch` (q1-q4) |
| parse q10 | fixture `py-module-attr-ctor` (P11) |
| consola q7, unstorage q5, q7 | `./run.sh fx-ts-sources-branch fx/ts-union-method-def` (T7) |
| unstorage q8 | fixture `ts-object-factory`, `Typed.create(1)` (T20) |
| httparse q5, q6; event-listener q1 | fixture `rs-sources-if-assign` (R8) |
| event-listener q3 before fetch | `CARGO_HOME=/tmp/emptycargo CARGO_NET_OFFLINE=true ./run.sh rust-event-listener event-listener` (R14) |
