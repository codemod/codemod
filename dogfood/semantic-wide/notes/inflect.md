# inflect (Python) @ 2084a52: 9/10 on 666ca9d44

| q | api | target | answer | verdict |
|---|---|---|---|---|
| q1 | callers | _group_thousands 2054 (wrapped by `@_passthrough_sign`) | 3973 (+ decorator edge) | right |
| q2 | callers | checkpat 2207 | 7 = rg | right |
| q3 | callers | partition_word 2446 | 5 = rg | right |
| q4 | def | `self._number_args` at 3873 (a `@property` with a setter) | empty | WRONG, **P42** (new): expected the getter 2119 |
| q5 | callers | _find_pivot 3107 (`@staticmethod`, called as `cls._find_pivot`) | 3062 (+ decorator edge) | right |
| q6 | callers | _handle_prepositional_phrase 3044 (`@classmethod`) | 2826, 3321, 3328 (+ decorator edge) | right |
| q7 | callers | _plequal 2656 | 2563, 2580, 2596, 2612 | right |
| q8 | sources | one_digit at 3898 | 3896 | right |
| q9 | callers | _sub_ord 3905 (`@staticmethod`) | 3771, 4032 (+ decorator edge) | right |
| q10 | callers | plural_noun 2478 (`@typechecked`) | 3248, the `_plequal(..., self.plural_noun)` callback at 2580, a test's `get_type_hints(inflect.engine.plural_noun)` (+ decorator edge) | right (callback convention) |

Entry points: none (library). Right.
