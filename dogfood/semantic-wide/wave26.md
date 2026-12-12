
# Twenty-sixth wave: 6 more repos on 06c07e503

Binary: **06c07e503** (`dev/2.2.2-integration`, still the tip). Logs in `logs-w26/`; fixture run in `logs-w26fx/`.
Specs in `specs/{node-semver,JSON-Patch,got,jsonschema,wtforms,async-channel}.json`.

**Result: 56 right of 60**, with 1 new finding (P46). The other misses are T31, P31 and R9.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| node-semver | js (CommonJS) | b37b033 | 9/10 | T31 | 0.2s |
| JSON-Patch | ts | 73fc967 | 10/10 | | 0.1s |
| got | ts | 25cb4bf | 10/10 | | 0.7s |
| jsonschema | py | c17aa66 | 10/10 | | 0.3s |
| wtforms | py | 0b12826 | 8/10 | **P46**, P31 | 0.2s |
| async-channel | rust | d9842d6 | 9/10 | R9 | 11s |

## New finding

- **P46 medium. Python `self()` inside a class is counted as a constructor call.** wtforms `Label.__str__` and
  `Label.__html__` both `return self()`, which runs `Label.__call__`. `callers` of `Label.__init__` (core.py:467)
  lists both as `constructor` calls, and `callers` of `__call__` stays empty. P25 already says calls on a callable
  instance don't reach `__call__`; this is the other half: `self(...)` is sent to `__init__` instead, so a rename
  of the constructor's parameters would touch two calls that never pass them. Repro: fixture
  `py-self-call-ctor`:

  ```python
  class Label:
      def __init__(self, text): self.text = text
      def __str__(self): return self()             # callers of __init__ list this; callees of __str__ = __init__
      def render(self): return self(prefix="> ")   # same
      def __call__(self, prefix=""): return prefix + self.text   # callers: [] (expected :6, :9, use.py:6)
  ```

## Known findings seen again

- **T31.** node-semver `def` of `compare` at functions/gt.js:4 answers the local `const compare = require('./compare')`
  (:3), not `const compare = (a, b, loose) => ...` in functions/compare.js:4. `callers` of the function follows the
  same `require` (12 calls in 10 files, plus the tests). Wave 24 saw `def` go through `require` for a member
  (`utils.combine`); a bare name bound to the whole export still stops at the binding.
- **P31.** wtforms `callers` of `SelectField.pre_validate` (choices.py:486) is empty; `Field.validate` calls
  `self.pre_validate(form)` (core.py:246), which runs the override for every SelectField.
- **R9.** async-channel `callers` of `Channel::close` (lib.rs:95) gives 3 of 4: it misses `this.channel.close()` at
  :610 in `impl PinnedDrop for Receiver<T>`, which sits inside the `pin_project_lite::pin_project!` macro call.

## Cases that worked (no fixture)

- TypeScript imports written with a `.js` extension (`from './helpers.js'`) resolve to the `.ts` file (JSON-Patch,
  got), including a renamed default import (`import timedOut from './timed-out.js'`).
- Functions written as object-literal properties of a dispatch table (`objOps = { add: function (...) {...} }`) are
  found as the enclosing functions of their calls (JSON-Patch q1, q8).
- A function passed through `externalValidator || validator` and called as `validateFunction(...)` is listed as a
  callee (JSON-Patch q4).
- Rust calls through `Arc<Channel<T>>` (`self.channel.close()`), through a `pin_project` projection
  (`this.sender.try_send(msg)`) and through `Pin<&mut Self>` (`self.try_recv()`) all resolve.
- Python module-attribute calls in tests (`validators.validator_for(...)`, `validators.create(...)`) and
  `from mod import (a, b)` lists resolve in full (jsonschema q1, q3, q10).
