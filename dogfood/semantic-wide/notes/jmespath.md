# jmespath (Python) @ 2812594: 6/10 on 666ca9d44

| q | api | target | answer | verdict |
|---|---|---|---|---|
| q1 | callers | _project_if_slice parser.py:357 | 201, 349 | right |
| q2 | callees | _parse 118 | _expression, _current_token, _lookahead_token, ParsedResult, ParseError | WRONG, P11 (known): misses `lexer.Lexer().tokenize(expression)` (121), a class reached as a module attribute (`from jmespath import lexer`) |
| q3 | sources | nud_function at 135 | 132 (`getattr(...)`) | right |
| q4 | def | `self._CACHE` at 84 | empty | WRONG, **P42** (new): class attribute read through `self`; expected 73 |
| q5 | callers | _do_parse 105 | 87 | right |
| q6 | callers | _equals visitor.py:8 | the lambda at 103 (102 is a reference in a dict, not a call) | right |
| q7 | callers | _is_actual_number 46 | 32, 34, 43, 260 | right |
| q8 | sources | `self._functions` at 171 | the `self` boundary only | WRONG, **P43** (new): expected the two `__init__` writes, 121 and 123 |
| q9 | def | `self.default_visit` at 92 (passed to getattr, not called) | empty | WRONG, **P42**: expected 96 (or the override 125) |
| q10 | sources | method at 94 | 89, 91 | right |

Entry points: bin/jp.py and perf/perftest.py `main`. Right.
