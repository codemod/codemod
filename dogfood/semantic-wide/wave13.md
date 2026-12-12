# Thirteenth wave: 6 more repos on the fixes-4 tip (24b7326)

Logs in `logs-w13/` (Rust with an empty CARGO_HOME in `logs-w13/offline/`, every repo on 171cd09 in
`logs-w13/r171cd09/`), fixture logs in `logs-w13/fx/`. Per-repo notes in `notes/`.

**Result: 54 right of 60.** Two new findings (P30, R21). Two known findings turned out wider: T7 also breaks `uses`,
and R8 drops every Rust reassignment, not just one inside `if`. Both Rust repos give the same answers offline. On
171cd09 every answer is identical except platformdirs q9 (empty there, right here).

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| platformdirs (`if/elif` import chain picks the class) | Python | 35dafa0 | 10 | | 0.3s |
| tomlkit | Python | cb9cb4c | 9 | q9 **P30** | 0.5s |
| defu | TS | 82632b6 | 10 | | 0.1s |
| hookable (two classes with the same method names) | TS | 6815e4f | 9 | q9 T7 (`uses`) | 0.1s |
| rust-url (6-crate workspace) | Rust | ca8e7ca | 8 | q6, q7 R8 (wider) | 29s |
| bitflags | Rust | 8384f6f | 8 | q4 **R21**, q6 R13 | 22s |

## New findings in wave 13

- **P30 high. Python `sources` ignores augmented assignment (`+=`).** tomlkit `sources` of `value` at
  parser.py:984 gives only `value = ""` (:901) and misses the four `value += ...` lines in the loop (948, 965, 988,
  1013). Fixture `py-sources-augassign` (spec `fx-py-sources-augassign`):

  ```python
  def straight(a):
      value = ""
      value += a
      return value    # sources: line 2; expected line 3 only

  def plain(a):
      value = ""
      value = value + a
      return value    # sources: line 9 (right)

  def in_loop(xs):
      value = ""
      for x in xs:
          value += x
      return value    # sources: line 14; expected 14 and 16
  ```

  Plain reassignment and reassignment inside `if` are right (P2 is fixed); only `+=` style is missed, so the answer
  even names an assignment that `+=` already replaced. Same on 171cd09.

- **R21 medium. Rust `callees` of a generic function drops a call to a trait method that has no visible impl.**
  bitflags `callees` of `parser::from_str` misses `<B::Bits>::parse_hex(flag)` (:122). `ParseHex` is implemented only
  inside a `macro_rules!` body, so no concrete impl is visible, and the call vanishes. `callers` of
  `ParseHex::parse_hex` does list that line, so the two answers disagree. Fixture `rs-assoc-type-call`
  (spec `fx-rs-assoc-type-call`):

  ```rust
  pub trait Hex: Sized { fn parse_hex(s: &str) -> Option<Self>; }
  pub trait Fl { type Bits; fn empty() -> Self; }

  pub fn angle<B: Fl>(s: &str) -> Option<B::Bits> where B::Bits: Hex {
      let _e = B::empty();
      <B::Bits>::parse_hex(s)
  }
  // callers of Hex::parse_hex: angle, plain, generic (right)
  // callees of angle: [] ; expected B::empty and parse_hex
  ```

  Adding `impl Fl for X` and `impl Hex for u8` makes `callees` list both (as edges to the impls). Expected: an edge
  to the trait method itself, as `callers` already does. Same on 171cd09.

## Known findings, wider than written

- **T7 also hits `uses`.** hookable `uses` of `_unreg` at hookable.ts:101 lists :111, which only the
  `_unreg = this.hook(...)` at :110 reaches. A reassignment is neither a new definition nor a kill. Fixture
  `ts-uses-kill` (spec `fx-ts-uses-kill`):

  ```ts
  export function straight() {
    let x = 1;
    f(x);
    x = 2;
    g(x);   // uses of `let x = 1` lists this line too; uses of the `x = 2` line is []
  }
  ```

- **R8 drops every Rust reassignment, not just one inside `if`.** rust-url `sources` of `r` at host.rs:333 gives
  `let mut r = 10` (:310) and misses `r = 16` (:313) and `r = 8` (:316); `sources` of `ipv4` at :368 misses
  `ipv4 += ...` in the loop (:366). Fixture `rs-sources-kinds` (spec `fx-rs-sources-kinds`):

  ```rust
  pub fn straight() -> u32 { let mut x = 1; x = 2; x }       // sources: line 2; expected line 3
  pub fn aug(a: u32) -> u32 { let mut y = 0; y += a; y }     // sources: line 7; expected line 8
  pub fn loop_aug(v: &[u32]) -> u32 {
      let mut z = 0;
      for n in v { z += n; }
      z                                                       // sources: line 12; expected 12 and 14
  }
  ```

  With T7 (TS) and P30 (Python `+=`), reassignment is the one dataflow gap left in all three languages.

## Known findings seen again

- **R13** (code behind an off feature: type references are missed). bitflags refs of trait `Flags` miss the 6 in
  `src/external/serde.rs` and `arbitrary.rs` (features `serde`, `arbitrary` off), although `callers` of
  `parser::from_str` does find the plain call at serde.rs:56.

## Passing, worth noting

- platformdirs: `PlatformDirs` comes from an `if/elif/else` import chain; `definition` lands on the shared
  `__init__`, and callers of a base method leave out the `self.` call that goes to a subclass override.
- tomlkit: `callers` of `item` (13 `@overload` stubs, then the implementation) is 121, including calls through
  `from tomlkit.items import item as _item`.
- hookable: `Hookable.removeHook` and `HookableCore.removeHook` stay apart (4 and 1 callers); tests import through an
  `index.ts` re-export barrel.
- defu: callers inside an `arguments_.reduce((p, c) => _defu(...))` arrow; `def` of an `import * as` namespace.
- rust-url: `percent_decode` callers across three workspace crates (11); `Url::set_host` and the free
  `quirks::set_host` stay apart.
- bitflags: 15 test calls of `from_str::<TestFlags>(...)` inside `assert!`/`assert_eq!` in `#[cfg(test)]` modules are
  all found.
