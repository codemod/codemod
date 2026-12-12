# pathspec (Python, tabs) 74b1b13 — 4/10 on 24b7326 (same on 171cd09)
- q1 callers PathSpec.from_lines (impl, after 4 `@overload` stubs) ✗ P6: only the `@classmethod` decorator edge.
  From the first stub (:245) it lists 160 calls.
- q2 callers GitIgnoreSpec.from_lines (impl after 2 stubs) ✗ P6: only decorator edges.
- q3 callers GitIgnoreSpec._make_backend (override of a staticmethod) ✗ P31: empty. `self._make_backend(...)` in
  PathSpec.__init__ (:95) and __iadd__ (:148) run it for every GitIgnoreSpec. Fixture py-override-self (and ts-override-self).
- q4 callers normalize_file: 14 = rg ✓
- q5 callees GitIgnoreSpec.from_lines ✗ P33: _is_iterable, lookup_pattern; misses `super().from_lines(...)` (:147)
  because the class is `GitIgnoreSpec(PathSpec[GitIgnoreSpecPattern])`. Fixture py-generic-base.
- q6 sources use_factory@139 ✗ P32: the 4 assignments in the if/elif/else (128, 132, 134, 136) plus the bare
  annotation `use_factory: Callable[...]` (:126), which binds nothing. Fixture py-sources-bare-annot.
- q7 def `util.lookup_pattern` (`from pathspec import util`) ✗ P26: empty; pathspec/__init__.py has `def __getattr__`.
  `callers` of lookup_pattern does list this call.
- q8 refs TreeEntry: 12, every code ref ✓
- q9 uses patterns@331 → 332 ✓
- q10 callers iter_tree_entries: 17 (all code calls, incl. `util.iter_tree_entries` at pathspec.py:490) ✓
ENTRY 3 mains ✓
