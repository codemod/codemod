# Fifty-seventh wave: 6 more repos on 06c07e503

Binary: **06c07e503** (`dev/2.2.2-integration`, still the tip). Logs in `logs-w57/` (repos) and `logs-w57b/`
(one fixture). Specs in `specs/{mri,dequal,fast-equals,funcy,python-json-pointer,itoa}.json` and
`specs/fx-py-killed-defs.json`.

**Result: 37 right of 60**, with no new finding (first reported here as a new P36; it is P36 from wave 16, seen again and wider): inside an `if` or `else` branch, a reassignment
does not replace the value the variable had before, so `sources` lists both, even for a read right after the
reassignment in the same branch. All 23 misses are `sources` answers: T7 fourteen times, R8 three times, the P2
loop case four times and P36 twice. 6 of the 29 `sources` questions are right. The 31 `callers`, `callees` and
`def` answers are all right.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| mri (lukeed) | js | 62b9ce4 | 5/10 | q5-q9 T7 | 0.1s |
| dequal (lukeed) | js | 37c21f6 | 5/10 | q5-q8, q10 T7 | 0.1s |
| fast-equals | ts | 85e3598 | 6/10 | q5-q8 T7 | 0.1s |
| funcy | py | 5c7f525 | 7/10 | q5, q7 P2 loop; q8 **P36** | 0.2s |
| python-json-pointer | py | 72e81d8 | 7/10 | q6, q7 P2 loop; q9 **P36** | 0.1s |
| itoa (dtolnay) | rust | 9339ca9 | 7/10 | q5-q7 R8 | 29s |

## New findings

None. Corrected in wave 59: the case below was first reported as a new finding P36, but it is P36
(wave 16, already wider in wave 17).

- **P36 again, wider. Python `sources`: a reassignment inside an `if`/`else` branch does not replace the earlier value.**
  funcy seqs.py `distinct`: the `else:` branch runs `key = make_func(key)` (:250) and then, in a loop,
  `k = key(item)` (:252). `sources` of `key` at :252 gives :250 and also the parameter (:240), which :250 has
  already replaced. python-json-pointer jsonpointer.py `set`: `sources` of `part` at :240 gives :236 and :238
  (right) and also :224 and :225 (the loop target and the loop body), which :236 always replaces after the loop.
  Fixture `fixtures/py-killed-defs` (spec `fx-py-killed-defs`, 9 queries):

  ```python
  def g(key, flag):
      if flag:
          key = str(key)
          print(key)        # sources: param (48) and 50; expected 50

  def k(parts, create):
      part = None           # line 66
      if create:
          part = "w"        # 68
          part = "x"        # 69
      else:
          part = "y"        # 71
      print(part)           # sources: 66, 68, 69, 71; expected 69 and 71
  ```

  Repro: `./run.sh fx-py-killed-defs fx/py-killed-defs` (q7 and q9 are the two cases above).

  The same happens in `else:` (q1, q2, q6), with or without an early `return` in the other branch. Straight-line
  code is right: `key = str(key)` then a loop over `print(key)` gives only the assignment (q5), and `x = 0`, a
  loop that sets `x`, then `x = 2` gives only `x = 2` (q4). So only assignments inside a branch fail to replace
  earlier ones. P32 (an `if/else` that overwrites on every path still lets the older value through) is probably
  the same cause seen from after the branch; this case is worse because the wrong value shows up inside the branch too,
  right after the reassignment.

## Known findings seen again

- **T7** (JS/TS `sources` drops a reassignment), 14 times:
  - mri src/index.js: `sources` of `arr` at :93, `name` at :80 and `val` at :96 each give the bare `var`
    declaration (:19) and miss :91, :79 and :90. `args` at :65 and `opts` at :27 give the parameters and miss
    `args = args || []` (:16) and `opts = opts || {}` (:17).
  - dequal src/index.js: `tmp` at :34 and :49 give the `var` (:10) and miss :29/:31 and :44/:46; `len` at :21
    misses `(len=foo.length)` (:18) and `len--` (:19); `ctor` at :14 misses `(ctor=foo.constructor)` in the `if`
    condition (:13); `foo` at :66 gives the parameter and misses `foo = new Uint8Array(foo)` (:57).
  - fast-equals src/equals.ts: `end` at :690 misses `end = length` (:685); `hasMatch` at :303 misses :296;
    `aResult` at :289 gives the bare `let aResult` (:263) and misses the assignment in the `while` condition
    (:268); `index` at :293 misses `index++` (:307).
- **R8** (Rust `sources` drops reassignments), 3 times: itoa src/lib.rs `enc_16lsd`: `remain` at :421 and :437
  give `let mut remain = n` (:416) and miss `remain /= 1_00_00` (:422); `fmt`: `offset` at :408 gives :346 and
  misses `offset -= 4` (:366), `offset -= 2` (:386) and `offset -= 1` (:400).
- **P2 loop case** (Python: assignment inside a loop dropped when the variable had an earlier value), 4 times:
  funcy `_cut_iter`: `pool` at :370 gives :367 and misses `pool = pool[step:]` (:371); `_reductions`: `last` at
  :502 gives `last = acc` (:499), which :501 always replaces, and misses `last = f(last, x)` (:501).
  python-json-pointer `resolve`: `doc` at :204 gives only the parameter and misses `doc = self.walk(doc, part)`
  (:197, in a `try` in the loop); `to_last`: `doc` at :189 misses :187 the same way.

## Notes on judging

- fast-equals q4 (`callers` of `getStrictProperties`) also lists three calls of `getOwnKeys`, which is
  `Reflect.ownKeys || getStrictProperties` (utils.ts:186). Counted as alias calls; right.
- dequal q2 and q3 list `assert.type(dequal, 'function')` in the tests as a call site (an argument edge), and keep
  the two copies of `dequal` (index.js and lite.js) apart, each with its own test file.
- python-json-pointer q2 and q3 list the `@classmethod` / `@staticmethod` decorator line as an extra site;
  tolerated. q1 leaves out test calls on objects built in the tests; not required.
- funcy q10: the four `take` calls resolve to seqs.py:51 (not the .pyi), which is fine.
- itoa q1 lists the four direct `divmod100` calls; the macro bodies at :285 and :302 are not listed, which is fine.

## Cases that worked (no fixture)

- funcy q6: `sources` of `pool` at :384, after the loop, gives all four assignments (:367, :371, :376, :382).
- python-json-pointer q5: `set` callees are all seven method calls on `self`, including `to_last` in the `else:`.
- python-json-pointer q8: `parent` at :240 gives :223, :235 and :238, all three right.
- itoa q9: `fmt` callees are the two `div_rem_1e16`, the two turbofish `enc_16lsd::<{ ... }>` calls and the two
  `divmod100` calls.
