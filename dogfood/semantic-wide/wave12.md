# Twelfth wave: 6 more repos on the fixes-4 tip (24b7326)

Logs in `logs-w12/` (Rust with an empty CARGO_HOME in `logs-w12/offline/`, the Python and TS repos on 171cd09 in
`logs-w12/r171cd09/`), fixture logs in `logs-w12/fx/`. Per-repo notes in `notes/`.

**Result: 54 right of 60.** One new finding (P29). The other 5 wrong answers are known: T7 twice and R13 three
times. Both Rust repos give the same answers offline. On 171cd09 the Python and TS answers are identical.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| packaging | Python | 08c75d0 | 10 | | 0.3s |
| filelock | Python | a1408db | 9 | q10 **P29** | 1.6s |
| valtio (tsconfig `paths` to src) | TS | 26d8ca8 | 9 | q2 T7 | 0.2s |
| nanostores (JS with hand-written .d.ts) | TS/JS | 7b86b32 | 9 | q7 T7 | 0.1s |
| petgraph (core trait rewrite) | Rust | 926546c | 8 | q1, q9 R13 | 13s |
| glob | Rust | 057cef2 | 9 | q9 R13 | 23s |

## New finding in wave 12

- **P29 medium. With `if/else` imports of the same name, `callers` and `definition` pick different branches.**
  filelock `_native/_descriptor.py` does `if sys.platform == "win32": from ._windows import lock_fd_nonblocking`
  `else: from ._unix import lock_fd_nonblocking`. `callers` of the `_unix` function misses `_descriptor.py:52, 57`.
  Fixture `py-cond-import`:

  ```python
  # pkg/cond.py
  if sys.platform == "win32":
      from ._a import f
  else:
      from ._b import f

  def use_cond():
      return f(1)   # definition: pkg/_b.py (last branch)
                    # callers of _b.f: misses this line; callers of _a.f: lists it (first branch)
  ```

  Plain `from ._b import f` and `try: from ._b import f / except ImportError: f = None` are both right. Expected:
  the call counts for both branches, or at least for the same one that `definition` picks. Same on 171cd09.

## Known findings seen again

- **T7** (TS `sources` drops reassignments). valtio `sources` of `createSnapshot` at vanilla.ts:360 gives only
  `let createSnapshot = createSnapshotDefault` (:179) and misses `createSnapshot = fn(createSnapshot)` (:437, in
  another function). nanostores (plain JS) `sources` of `stores` at computed/index.js:14 gives the parameter and
  misses `if (!Array.isArray(stores)) stores = [stores]` (:7).
- **R13** (code behind an off feature or cfg: calls inside macro arguments are missed). petgraph-core's
  `utils/testing` sits behind the `test-utils` feature, which nothing enables: `let node = DirectedGraph::node(...)`
  (:568) is found, `assert!(DirectedGraph::node(&graph, last_node).is_none())` (:581) and
  `assert_eq!(DirectedGraph::in_degree(&graph, node), ...)` (:676) are not. glob misses
  `assert!(glob(...)...)` inside a `#[cfg(windows)] fn win()` test helper (lib.rs:1198). Same shape as fixture
  `rs-call-in-assert-feature`.

## Passing, worth noting

- valtio: every test imports `valtio` or `valtio/utils`, mapped by tsconfig `paths` to src and then through two
  `export *` barrels; all callers found (proxy 407, useSnapshot 194).
- nanostores: TS tests import `../index.js`, typed by a hand-written `index.d.ts`; `callers` and `definition` land
  on the JS implementation, not the .d.ts.
- petgraph: trait default methods called as `self.x()`, `G::x(self)` under a `G: DirectedGraph` bound, and
  `<G as DirectedGraph>::x(self)` are all callers; `DirectedGraph::node` and `UndirectedGraph::node` stay apart.
  The optional git dependency doesn't stop loading offline.
- filelock: `definition` through `lock: Final[BaseFileLock]` and through a `TYPE_CHECKING` import plus lazy
  `__getattr__` export.
- packaging: `callers` through `import parse_marker as _parse_marker` leaves the tests' own `_parse_marker` out.
- glob: the `#[cfg(not(windows))]` copy of a nested fn gets its caller.
