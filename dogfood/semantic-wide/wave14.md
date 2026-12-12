# Fourteenth wave: 6 more repos on the fixes-4 tip (24b7326)

Logs in `logs-w14/` (Rust with an empty CARGO_HOME in `logs-w14/offline/`, every repo on 171cd09 in
`logs-w14/r171cd09/`), fixture logs in `logs-w14/fx/`. Per-repo notes in `notes/`.

**Result: 49 right of 60.** Three new Python findings (P31, P32, P33), one low TS parser warning (T26). R8 is wider
again: Rust `uses` lists `x = ...` writes as reads. P6 and P26 seen again. Both Rust repos give the same answers
offline. On 171cd09 every answer is identical except tabulate q7 (empty there, right here).

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| pathspec | Python | 74b1b13 | 4 | q1, q2 P6; q3 **P31**; q5 **P33**; q6 **P32**; q7 P26 | 0.4s |
| tabulate (one 2.9k-line module) | Python | 268615a | 9 | q6 **P32** | 0.4s |
| ufo | TS | f06c800 | 10 | | 0.1s |
| fp-ts (123 files, 58k lines) | TS | c0a6472 | 10 | (T26 warning only) | 0.7s |
| either | Rust | 1e4326d | 9 | q7 R8 | 14s |
| heck | Rust | 1facf09 | 7 | q5, q6, q7 R8 (wider) | 11s |

## New findings in wave 14

- **P33 high. A Python class whose base is subscripted (`Base[int]`) inherits nothing for resolution.**
  pathspec `callees` of `GitIgnoreSpec.from_lines` misses `super().from_lines(...)` (:147) because the class is
  `GitIgnoreSpec(PathSpec[GitIgnoreSpecPattern])`. Generic bases are common in typed code. Fixture `py-generic-base`
  (spec `fx-py-generic-base`):

  ```python
  class Base(Generic[T]):
      def run(self): return 1
      @classmethod
      def make(cls): return cls()
      def only(self): return 2

  class Sub(Base[int]):
      def run(self): return super().run()        # callees: []  (expected Base.run)
      @classmethod
      def make(cls): return super().make()       # callees: []  (expected Base.make)

  class Plain(Base):
      def run(self): return super().run()        # callees: Base.run (right)

  s = Sub(); s.only(); Plain().only()
  # callers of Base.only: only Plain().only(); s.only() is missing
  # callers of Base.run: only Plain's super().run()
  ```

  `super()` in a classmethod with a plain base works (control fixture `py-super-classmethod`). Same on 171cd09.

- **P31 medium. `callers` of an overriding method leaves out the base class's `self.`/`this.` calls.**
  pathspec `callers` of `GitIgnoreSpec._make_backend` is empty, though `PathSpec.__init__` (:95) and `__iadd__`
  (:148) call `self._make_backend(...)`, which runs the override for every GitIgnoreSpec. Same in TypeScript.
  Fixtures `py-override-self` and `ts-override-self`:

  ```python
  class Base:
      def run(self): return self.hook(1)
      def hook(self, x): return x

  class Sub(Base):
      def hook(self, x): return x + 1     # callers: []   (expected Base.run via self.hook)

  Sub().run()
  ```

  ```ts
  class Base { run() { return this.hook(1); } hook(x: number) { return x; } }
  class Sub extends Base { override hook(x: number) { return x + 1; } }   // callers: []
  ```

  The base method's callers do list `self.hook(1)`. This may be a deliberate "static dispatch only" choice; if so it
  should be documented, because a rename codemod on the override would miss the call that actually runs it.

- **P32 medium. Python `sources` lists definitions that an `if/else` overwrites on every path, and bare annotations.**
  tabulate `sources` of `indent` at :2832 gives the if/else in the loop (2827, 2829, right) and also 2809 and 2811,
  which that if/else always overwrites. pathspec `sources` of `use_factory` lists the bare annotation
  `use_factory: Callable[...]` (:126), which binds nothing. Fixture `py-sources-bare-annot`:

  ```python
  def f(flag):
      x: int            # line 2
      if flag: x = 1
      else:    x = 2
      return x          # sources: 2, 4, 6; expected 4 and 6

  def h(flag):
      z = 0             # line 17
      if flag: z = 1
      else:    z = 2
      return z          # sources: 17, 19, 21; expected 19 and 21
  ```

  Straight-line `y: int; y = 3; return y` is right (only `y = 3`). Same on 171cd09.

- **T26 low. Valid TypeScript gets a "syntax errors" warning.** fp-ts warns for Option.ts, OptionT.ts, These.ts and
  internal.ts, which compile with tsc. The parser reads a generic call signature on a new line inside an object type
  as type arguments for the line above:

  ```ts
  export const pick: {
    <A>(a: A): (b: A) => A
    <A>(a: A, b: A): A        // ERROR node here; with `;` after each member, no error
  } = (a: any, b?: any) => a
  ```

  All answers on fp-ts and the fixture `ts-call-sig-newline` were still right, so only the warning (and any pattern
  that matches inside such a type) is affected. This style is used across fp-ts and Effect.

## Known findings, wider than written

- **R8: Rust `uses` lists the target of `x = ...` as a read.** heck `uses` of `first_word` lists the three
  `first_word = false` writes (128, 138, 153) as reads; `sources` of `mode` and `init` inside the loop give only the
  `let` and miss every reassignment. Fixture `rs-uses-assign`:

  ```rust
  let mut seen = false;          // 2
  for n in v {
      if !seen { seen = true; }  // 4, 5
      if *n > 3 { return seen; } // 8
  }
  seen                           // 11
  // uses(seen@2)    -> 4, 5, 8, 11   (5 is the write)
  // sources(seen@11) -> 2 only        (misses 5)
  ```

## Known findings seen again

- **P6** (`@overload` stubs: callers of the implementation are empty). pathspec q1, q2: `PathSpec.from_lines` after
  4 stubs gives only the decorator edge; from the first stub it lists 160 calls.
- **P26** (package `def __getattr__` hides `from pkg import sub`). pathspec `def` of `util.lookup_pattern` is empty,
  while `callers` of `lookup_pattern` lists the call.

## Passing, worth noting

- fp-ts: `Option.isNone` (29 callers) and `internal.isNone` (21) stay apart, though both are called as `_.isNone`
  and `_` names a different module in each file. `sources` of an inner `const o` in a loop picks the shadowing
  declaration, not the outer one.
- either: callers of `Read::read for Either` type `reader` through `if c { Left(..) } else { Right(..) }`; calls inside
  `map_both!` / `for_both!` arguments are found.
- ufo: `hasProtocol` the function and `$URL.hasProtocol` the getter stay apart.
- tabulate: `self._len` resolves to the `@staticmethod`.
