# Twentieth wave: 6 more repos on 666ca9d44 and 06c07e503

Binaries: **666ca9d44** and **06c07e503** (`dev/2.2.2-integration` after the "faster dataflow on recursive code"
merge). Every answer is the same on both builds. Logs in `logs-w20/r666/` (666ca9d44), `logs-r06c07e5/` (06c07e503) and `logs-w20/` (fixtures), per-repo
notes in `notes/`. Rust deps fetched before the runs.

**Result: 50 right of 60.** New findings: P42, P43, T30. The other misses are P11, T7 and R2.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| jmespath | py | 2812594 | 6/10 | P11, P42 x2, P43 | 0.3s |
| inflect | py | 2084a52 | 9/10 | P42 | 0.4s |
| dayjs | js | 86949ca | 9/10 | T7 | 0.7s |
| commander.js | js (checkJs) | 1000d99 | 8/10 | T30, T7 | 0.5s |
| fastrand | rust | 3ec0158 | 8/10 | R2 x2 | 36s |
| byteorder | rust | 26fab70 | 10/10 | | 28s |

New findings:

- **P42 high. Python `def` of `self.<member>` is empty unless the member is called.** P16 fixed `self.method()`;
  a property, a class attribute, a bound method that is passed rather than called, and an instance attribute all
  still give `[]` through `self`, while the same names on a local `e = Engine()` resolve. `refs` of a property
  also skips its `self.args` reads. jmespath `def` of `self._CACHE` (class attribute) and of `self.default_visit`
  (passed to `getattr` as a default); inflect `def` of `self._number_args` (a `@property` with a setter).
  Fixture `py-self-member-def`:
  ```python
  class Engine:
      CACHE = {}
      def __init__(self, fast=False):
          if fast:
              self.impl = "fast"
          else:
              self.impl = "slow"
      @property
      def args(self): ...
      def fallback(self): ...
      def use(self):
          a = self.args          # def: []   expected the property (q1)
          c = self.CACHE         # def: []   expected CACHE = {} (q2)
          f = getattr(self, "x", self.fallback)   # def: []  (q3)
          i = self.impl          # def: []   (q4)
  def outside():
      e = Engine()
      return e.args, e.CACHE, e.fallback, e.impl   # all four resolve (q5-q8)
  ```
  Two smaller misses on the same fixture: `def` of `e.impl` answers only the first of the two branch writes
  (like P39), and `refs` of the `args` property (q10) lists the getter, the setter and `e.args` but not `self.args`.
- **P43 medium. Python `sources` of `self.<attr>` stops at `self`.** jmespath `self._functions` is set in
  `__init__` by `if/else` (121, 123); `sources` at the read (171) answers `this/property/boundary self`. Same
  fixture q9 (`sources` of `self.impl`: expected lines 6 and 8).
- **T30 medium. JavaScript ignores JSDoc types.** `@param`, `@returns` and `@type` give no type, even with
  `checkJs` in tsconfig; only types inferred from code work. commander `callees` of `_dispatchSubcommand` misses
  `subCommand._prepareForParse()`, where `subCommand = this._findCommand(...)` and `_findCommand` is documented
  `@return {Command | undefined}`. Fixture `js-jsdoc-return` (ESM, `checkJs`):
  ```js
  /** @return {Command} */
  first() { return this.commands[0]; }
  dispatch() { const one = this.first(); one.prepare(); }   // callers of prepare: none
  /** @param {Command} c */
  function viaParam(c) { c.prepare(); }                     // not a caller either
  /** @type {Command} */
  const top = makeIt();                                      // makeIt returns JSON.parse(...)
  top.prepare();                                             // not a caller either
  ```
  commander's own help.js gets `cmd._getHelpCommand()` right only because `cmd` is `this` at the one call site.

Known findings seen again: P11 (jmespath `lexer.Lexer().tokenize(...)`, a class reached as a module attribute), T7
(dayjs `l` and commander `parsedValue`, both reassigned inside `if`), R2 (fastrand `gen_mod_u64` is only called
as `self.$mod(...)` inside `macro_rules! rng_integer`, and one `with_rng` call sits in `macro_rules! integer`).

Worth noting as right: dayjs `callers` of `wrapper` and `parseLocale` follow the aliases `Utils.w = wrapper` and
`dayjs.locale = parseLocale`, which adds 70 test calls; fastrand `def` of `random_seed` picks the one of three
`#[cfg]` versions that is active; byteorder `callees` of the trait default `read_int` lists both `read_uint` impls.
