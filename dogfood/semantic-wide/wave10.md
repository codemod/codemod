## Wave 10 (6 more repos, on fixes-4 tip 24b7326)

**Result: 50 right of 60.** Rust scored after `cargo fetch` (toml is 5/10 as cloned, R14). 4 new findings
(P24, P25, P26, T23) and a wider R17. The 4 Python/TS repos were also run on 171cd09: same answers except tqdm q10
(P16, fixed in 24b7326), so 171cd09 would score 49.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| dateutil | Python | 261e291 | 7 | q6 **P24**, q9 **P25**, q10 **P26** | 0.5s |
| tqdm | Python | 9cf5a12 | 9 | q6 P25 | 0.3s |
| io-ts | TS | 864a3a2 | 8 | q7 T7, q10 **T23** | 0.4s |
| class-transformer | TS | a2734a5 | 9 | q7 T7 | 0.3s |
| parking_lot | Rust | 85827ff | 8 | q6 R17 (cfg type alias), q7 R8 | 28.7s |
| toml (crates/* workspace) | Rust | bb7cf00 | 9 (5 as cloned) | q7 R8 (as cloned also q1, q2, q3, q9: R14) | 77.9s |

### New findings

- **P24 medium. A class nested inside a class is invisible.** dateutil q6: `self._result()` inside `_timelex`'s
  parser. Fixture `py-nested-class-self`, app.py:

  ```python
  class P:
      class R(Base):
          def mark(self): return 1
      def run(self):
          r = self.R(); r.mark()     # callees of run = 0, def of mark empty
          s = P.R(); s.mark()        # same
  ```

  callers of `R.mark` = 0 (expected 2). Same on 5023488, 171cd09 and 24b7326.

- **P25 medium. Calls on a callable instance don't reach `__call__`.** dateutil q9 (`parser.parse` is a `_parser()`
  instance), tqdm q6 (`self._ema_dn(dn)` where `_ema_dn = EMA(...)`). Fixture `py-callable-instance`:

  ```python
  class _Parser:
      def __call__(self, s): return self._parse(s)
  parsestr = _Parser()
  # tests/test_a.py
  parsestr("x")       # def gives __call__ (right), but callers of __call__ = 0
  p = impl._Parser(); p("y")   # also not a caller
  ```

- **P26 medium. A package-level `def __getattr__` (lazy submodules) hides `from top import sub`.** dateutil q10.
  Fixture `py-subpkg-import`:

  ```python
  # src/top/__init__.py
  __all__ = ["sub"]
  def __getattr__(name): return importlib.import_module("." + name, __name__)
  # tests
  from top import sub; sub.helper()   # def empty
  import top.sub; top.sub.helper()    # def right
  ```

  Without the `__getattr__` (fixture `py-subpkg-import-plain`) all 4 defs are right on every build. `callers` of `helper` misses `sub.helper()` in both fixtures (P21).

- **T23 medium. `def` of a property is empty when the object is annotated with an interface.** io-ts q10
  (`PathReporter.report(...)`). Fixture `ts-object-prop-def`:

  ```ts
  export interface Reporter<A> { readonly report: (x: number) => A }
  export const Annotated: Reporter<string> = { report: fold(1) }
  export const Plain = { report: fold(2) }
  Annotated.report(1)   // def empty (expected the `report:` property on that line)
  Plain.report(2)       // right
  ```

  Same on all three builds.

- **R17 wider: a `#[cfg]` type alias fans out to every branch.** parking_lot q6: `GuardMarker::new()` lists both
  `GuardSend::new` and `GuardNoSend::new`. Fixture `rs-cfg-type-alias` (feature `send` off):

  ```rust
  #[cfg(feature = "send")]      type Marker = Send_;
  #[cfg(not(feature = "send"))] type Marker = NoSend;
  pub fn make() -> Marker { Marker::new() }   // callees: NoSend::new and Send_::new (expected only NoSend::new)
  ```

  `def` is right (NoSend::new); callers of `Send_::new` = 1 (expected 0). Same on all three builds.

### Wave 10 fixtures

| Fixture | Finding | 5023488 | 171cd09 | 24b7326 |
|---|---|---|---|---|
| py-nested-class-self | P24 | fails | fails | fails |
| py-callable-instance | P25 | fails | fails | fails |
| py-subpkg-import | P26 | fails | fails | fails |
| py-subpkg-import-plain | control | right | right | right |
| ts-object-prop-def | T23 | fails | fails | fails |
| rs-cfg-type-alias | R17 | fails | fails | fails |
