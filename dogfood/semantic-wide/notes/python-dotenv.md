# python-dotenv 4fbc6ff (Python, 3.9k lines with tests) — 10/10 on 24b7326; 171cd09 same

| q | api | query | answer | verdict |
|---|---|---|---|---|
| q1 | callers | `Reader.read_regex` (parser 99) | all 12 | right (`reader: Reader` parameters) |
| q2 | callers | `Reader.peek` (89) | 115, 131, 158, 164 | right |
| q3 | callers | `Position.advance` (62) | 96, 103 (`self.position = Position.start()`, a classmethod returning `"Position"`) | right |
| q4 | sources | `value` in `value=value` at 174 (nth 1) | 165 `value: Optional[str] = ""`, 167, 169 | right |
| q5 | callers | `rewrite` (main 162) | 267, 314 (`with rewrite(...) as`), plus the `@contextmanager` decorator edge | right (decorator edge by convention) |
| q6 | def | `start` in `Position.start()` at 74 | 55 | right |
| q7 | callees | `parse_binding` | all 16 calls on `reader` plus `parse_key`, `parse_value` | right |
| q8 | callers | `DotEnv.dict` (79) | cli 203, main 105, 108, 118, 510 (`DotEnv(...).dict()` over 8 lines), tests 445, 446 | right |
| q9 | sources | `path` at 420 | 406 (`if`), 418 (`else`) | right |
| q10 | sources | `frame` at 417 | 409, 416 (`frame = frame.f_back` in the `while` body) | right |
