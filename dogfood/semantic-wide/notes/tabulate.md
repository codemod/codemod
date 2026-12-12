# tabulate (Python, one 2.9k-line module) 268615a — 9/10 on 24b7326 (171cd09 same except q7 empty, the P16 fix)
- q1 callers _isnumber: 1001, 1026, 1635, 1654 ✓ (rg extra: docstring doctests)
- q2 callers _padleft: 1377 plus the four `padfn(...)` calls where `padfn` is chosen by `_align_column_choose_padfn` ✓
- q3 callers tabulate(): 304 = every code call (rg extra: doctests, README, a call inside a `setup_code` string);
  `tabulate.tabulate(...)` through `import tabulate` in benchmark.py found ✓
- q4 callers _CustomTextWrap._handle_long_word: 2854 ✓
- q5 callees _format_table: `pad_row` fans out to both `_pad_row` and the lambda; `partial(_append_multiline_row)` as a
  callback edge ✓ (namedtuple `Line(...)` and a str subclass are classes without `__init__`)
- q6 sources indent@2832 ✗ P32: 2827, 2829 (the if/else in the loop, right) plus 2809, 2811 (before the loop,
  overwritten on every path by that if/else)
- q7 def `self._len` → the `@staticmethod _len` :2704 ✓
- q8 refs DataRow: 63 = rg minus a comment and a docstring ✓
- q9 uses width@2832: 2843, 2853, 2854, 2872, 2879 ✓
- q10 callers _type: 1298, 1655 ✓
