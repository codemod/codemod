# Sixteenth wave: 6 more repos on the fixes-4 tip (24b7326)

Logs in `logs-w16/` (Rust with an empty CARGO_HOME in `logs-w16/offline/`, every repo on 171cd09 in
`logs-w16/r171cd09/`), fixture logs in `logs-w16/fx/`. Per-repo notes in `notes/`.

**Result: 46 right of 60.** Four new findings (P36, T27, T28, R22) and one slow repo (PF5). The other misses are
known: P11, P23, P30, P33 and T7. Both Rust repos give the same answers offline. On 171cd09 every answer is the same
except camino q1, where 171cd09 misses one caller that 24b7326 finds.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| schedule | Python | 82a43db | 7 | q4 P11, q6 **P36**, q7 P30 | 0.4s |
| bidict | Python | 6e4b00f | 6 | q1, q2, q3 P33; q10 P33 + P23 | 0.2s |
| purify-ts | TS | d440252 | 6 | q3 T7; q5, q7, q10 **T27** | 0.2s |
| typebox | TS | 2446448 | 9 | q4 **T28** | 141s (**PF5**) |
| camino | Rust | 86ed283 | 10 | | 38s |
| tinyvec | Rust | 02b0c97 | 8 | q5, q9 **R22** | 25s |

The `# WALL` line at the end of `logs-w16/typebox.log` (0.01s, exit 1) is a second run that the lock refused; the
answers above it come from the first run, which took about 141s.

## New findings in wave 16

- **P36 medium. Python `sources` keeps an assignment that a later one in the same `if` body always overwrites.**
  schedule `sources` of `next_run` at __init__.py:748 gives 736, 744 and 746, but 744 is always replaced by 746.
  Fixture `py-sources-if-straight` (same on both binaries):

  ```python
  def f(a):
      x = 0          # line 2
      if a:
          x = 1      # line 4  (dead: always overwritten by line 5)
          x = 2      # line 5
      return x       # sources: 2, 4, 5   expected 2, 5
  ```

  Straight-line code without the `if` is right.

- **T27 high for this style of code. A `const` that shares its name with an `interface` resolves to the interface.**
  purify declares `export interface Either<L, R>` and `export const Either: EitherTypeRef = { encase, ... }`.
  `callers` of `Either.encase` is 0, `callees` of `oneOf` is 0, and `def` of `Either` gives the interface at line 7
  instead of the const at 100. Fixture `ts-const-interface-same-name`:

  ```ts
  export interface Box { v: number }
  export const Box: BoxRef = { twice }
  Box.twice(1)       // callers of twice: 0     def of Box: the interface
  export const Plain = { twice }
  Plain.twice(1)     // found (control)
  ```

- **T28 medium. `def` through an `export * as X` re-export is empty, while `callers` finds the same call.**
  typebox `def` of `G.IsMultipleOf` (with `import { Guard as G }` and `export * as Guard from './guard.ts'`) is
  empty. Fixture `ts-export-star-as-def`: `def` through `G` or `G as H` is empty; `import * as N` works.

- **R22 high for crates with features. `def` and `sources` are empty in a module behind a non-default cargo
  feature, while `callers` and `callees` cover it.** tinyvec loads `TinyVec` with
  `#[cfg(feature = "alloc")] mod tinyvec;` and `alloc` is not a default feature. Fixture `rs-cfg-feature-mod`:

  ```rust
  #[cfg(feature = "alloc")] mod gated;   // gated.rs and open.rs are identical:
  mod open;                              // pub fn run(b: &mut Bag) -> u32 { let x = b; x.add(1) }
  ```

  | query | gated.rs | open.rs |
  |---|---|---|
  | def of `add` | empty | `Bag::add` |
  | sources of `x` | empty | `let x = b` |

  `callers` of `Bag::add` finds both sites and `callees` of `gated::run` finds `add`. Deleting the `#[cfg]` line in
  a copy of tinyvec makes both tinyvec misses right. Fixture `rs-match-ref-binding` is a control: `let arr = match
  self { A(v) => return ..., B(a) => a }`, a nested `fn` item and `assert!` before the `let` all answer right.

- **PF5. typebox `callers` takes about 140s per query** (same on 171cd09). Other APIs answer in under 10ms on the
  same repo. typebox has 1375 .ts files and about 100k lines; TanStack query (2.1k files) answers `callers` in under
  2s.

## Known findings seen again

- **P33 dominates bidict.** Every class there has a subscripted generic base, so subclass links are cut: `_dedup`,
  `_write` and `_init_from` miss their calls from subclasses, and `_update` also misses `self.__class__(other)`
  (P23).
- **P11.** schedule `callers` of `Scheduler.every` misses the test's `scheduler = schedule.Scheduler()` instance.
- **P30.** schedule `sources` of `next_run` misses `next_run += period` at 731 and 734.
- **T7.** purify `sources` of `receivedString` gives only the declaration and drops the `switch`-case assignments.

## What worked well

- camino `callers` of `Utf8Path::as_str` follows `Deref` from `Utf8PathBuf` and `Cow<Utf8Path>` (8 callers,
  including an example binary that 171cd09 misses).
- tinyvec keeps `ArrayVec::try_push` apart from `Vec::push`, and finds the call to a nested `fn` item.
- schedule `callers` of the module-level `every` finds all 201 calls, matching an AST count.
- typebox answers 9 of 10 on a 100k-line repo, including calls through `export * as` namespaces.
