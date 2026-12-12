# Fortieth wave: 6 more repos on 06c07e503

Binary: **06c07e503** (`dev/2.2.2-integration`, still the tip). Logs in `logs-w40/`. Specs in
`specs/{node-server,marked,pyflakes,anyio,similar,nanoid}.json`.

**Result: 60 right of 60**, the first clean wave. No new finding, and no known finding showed up either:
none of the six repos uses CJS `require`, prototype methods, star imports or `type(self)`.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| node-server (Hono) | ts | 3c19634 | 10/10 | | 0.2s |
| marked | ts | 3917476 | 10/10 | | 1.6s |
| pyflakes | py | 5324946 | 10/10 | | 0.2s |
| anyio | py | ab0a88f | 10/10 | | 0.8s |
| similar | rust | bf4c758 | 10/10 | | 27s |
| nanoid | js (ESM) | ca08cb0 | 10/10 | | 0.1s |

## New findings

None.

## Known findings seen again

None.

## Notes on judging

- **node-server q3** (`callees listener.ts:225 responseViaCache`): besides the 7 local helpers, it lists
  `outgoing.writeHead()` and `outgoing.end()` resolved to `MockServerResponse` in test/listener.test.ts:994
  and :999. That is a real runtime target: the test passes `new MockServerResponse() as unknown as
  ServerResponse` into the listener. A throwaway fixture confirmed the edge appears only when such a cast
  object is passed in, not by name alone (deleting the caller made it disappear), so it is not a bug. Node's
  own `ServerResponse.writeHead` is external and not required.
- **similar q6** (`callers common.rs:130 diff_ratio`) also lists text/inline.rs:863, which sits behind the
  non-default `inline` feature. It is a real caller; earlier waves saw feature-gated code left out, so the
  analyzer's feature set is not the same in every repo. Counted right.
- **nanoid q9** (`sources non-secure/index.js:26 urlAlphabet`) stops at the import on line 3, which is how
  `sources` treats module imports everywhere. Counted right.
- **marked q4** (`callees helpers.ts:349 expandBlockquoteTabs`) gives only `lines.map(...)`; the
  `splitBlockquoteLine` call is inside the map callback, which by convention belongs to the callback.
- **anyio q4** (`callers _eventloop.py:122 current_time`) finds all 7 source callers, including
  to_interpreter.py through the `from . import current_time` re-export, plus 6 test callers, and rightly
  leaves out _core/_tasks.py, where `current_time` is a local bound to `get_async_backend().current_time`.
- The "no node ... on line N (0 candidates)" lines in nanoid's log are the runner's later tries after the
  first answer succeeded; the first answer is the one judged.

## Cases that worked (no fixture)

- node-server: `callers` across arrow callbacks (`.catch((e) => handleResponseError(e, outgoing))`) and
  47 callers of `createAdaptorServer`, most in tests.
- marked: free functions in helpers.ts called from class methods in Tokenizer.ts, Lexer.ts and Renderer.ts;
  `this.blockTokens()` / `this.inlineTokens()` from `lex`.
- pyflakes: `modReporter._makeDefaultReporter()` through a module alias; recursive `self.getCommonAncestor`.
- anyio: `context.run(set_current_async_library, ...)` and `_runner_stack.callback(reset_current_async_library, ...)`
  as argument edges; `def` through the package's `__init__` re-export.
- similar: `state.sip_round()` on `let mut state = *self`; `crate::algorithms::utils::folded_multiply(...)`
  by full path; `ContentHasher::new` inside `Default::default`.
- nanoid: a function passed as a value (`customRandom(alphabet, defaultSize, random)`) shows as a callback edge
  and as `refs`.
