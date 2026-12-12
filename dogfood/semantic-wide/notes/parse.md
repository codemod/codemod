# parse 490e86c (Python, one 1.1k-line module + tests) — 8/10 on 24b7326; 171cd09 same

Two `evaluate_result` methods: `Parser.evaluate_result(self, m)` and `Match.evaluate_result(self)`, which forwards to
`self.parser.evaluate_result(...)`.

| q | api | query | answer | verdict |
|---|---|---|---|---|
| q1 | callers | `Parser.evaluate_result` (591) | 522, 545 | right (949 and 975 go through `self.parser`, set from an untyped constructor parameter: a gap, not counted) |
| q2 | callers | `Match.evaluate_result` (947) | tests test_parse 29, test_search 23 | right (kept apart from `Parser.evaluate_result`) |
| q3 | callers | `extract_format` (366) | 712, tests/test_pattern.py:49 `parse.extract_format(...)` | right |
| q4 | sources | `format` arg at 712 (nth 1) | 673 `format = ""`, 676 `name, format = field.split(...)` | right |
| q5 | sources | `name` at 684 | 676, 678 | right |
| q6 | sources | `group` at 698 | 692, 696 | **wrong (P37)**: 692 is followed by `return` at 694, so only 696 reaches 698 |
| q7 | callers | `_handle_field` (667) | 638 | right |
| q8 | callees | module `parse()` (983) | `Parser(...)`, `Parser.parse` | right |
| q9 | def | `get_regex_for_datetime_format` at 777 | 337 | right |
| q10 | callers | `Parser.parse` (512) | 1010, check_typing 60, 63, 66, test_parse 239, 550, 867 | **wrong (P11)**: misses test_parsetype 138, 174, 215, 216 on `parser = parse.Parser(...)` |

## P37: an assignment in a branch that ends in `return` or `raise` still reaches code after the `if`

Fixture `py-sources-return-branch` (same on both binaries):

```python
def f(a):
    if a:
        g = 1          # line 7
        return g
    else:
        g = 2          # line 10
    return use(g)      # sources: 7, 10   expected 10
```

The same happens with an earlier `g = 0` (`h`: gives 15 and 17, expected 15), with nested `if`s (`k`), and with
`raise` in place of `return` (`r`).
