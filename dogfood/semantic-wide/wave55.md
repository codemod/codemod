# Fifty-fifth wave: 6 more repos on 06c07e503

Binary: **06c07e503** (`dev/2.2.2-integration`, still the tip). Logs in `logs-w55/`. Specs in
`specs/{proxy-addr,ultrahtml,fontaine,webargs,path,pkg-config-rs}.json`.

**Result: 46 right of 60.** No new finding. All 14 misses are `sources` answers that leave out a reassignment:
T7 eight times (JS and TS), R8 three times (Rust), and P59, P30 and the P2 loop case once each (Python). Only 2 of
the 16 `sources` questions are right. The 44 `callers`, `callees` and `def` answers are all right.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| proxy-addr (jshttp) | js (CJS) | a11ad82 | 7/10 | q5-q7 T7 | 0.1s |
| ultrahtml | ts | 815c67c | 8/10 | q6, q7 T7 | 0.1s |
| fontaine | ts | 6e55b24 | 7/10 | q6-q8 T7 | 0.2s |
| webargs | py | 0ed0843 | 9/10 | q5 P59 | 0.2s |
| path (jaraco) | py | 828c691 | 8/10 | q7 P30, q8 P2 loop | 0.2s |
| pkg-config-rs | rust | 259e020 | 7/10 | q6-q8 R8 | 10s |

## New findings

None.

## Known findings seen again

- **T7** (JS/TS `sources` drops a reassignment), 8 times:
  - proxy-addr `parseipNotation` (index.js): `sources` of `range` at :195 gives `var range = ...` (:177) and misses
    :182, :184, :186 and :188. The `if`/`else if`/`else` chain overwrites :177 on every path, so the answer is a
    value that never reaches :195. `sources` of `ip` at :195 gives :166 and misses `ip = ip.toIPv4Address()` (:170).
  - proxy-addr `alladdrs`: `sources` of `trust` at :69 gives the parameter (:55) and misses `trust = compile(trust)`
    (:65).
  - ultrahtml `splitAttrs` (src/index.ts): `sources` of `currentKey` at :193 gives `let currentKey: string |
    undefined` (:134), a declaration with no value, and misses :145, :156 and :191. `sources` of `closeIndex` at
    :177 gives :169 and misses `closeIndex = str.indexOf(...)` (:175) in the `while`.
  - fontaine `parseCssValue` (css.ts): `sources` of `raw` at :152 gives `let raw: string` (:140), again a
    declaration with no value, and misses `raw = value` (:143) and `raw = value.value` (:148).
  - fontaine transform.ts: `sources` of `prelude` at :195 gives :179 and misses `prelude = parsed` (:188, in a
    `try` inside an `if`).
  - fontaine `readVariationWidths` (metrics.ts): `sources` of `widths` at :298 gives :286 and misses
    `widths = buffer.then(...)` (:292).
- **R8** (Rust `sources` drops every reassignment), 3 times, all in pkg-config-rs src/lib.rs: `sources` of `word` at
  :1119 gives `let mut word = Vec::new()` (:1098) and misses `word = Vec::new()` (:1112); `escaped` at :1104 gives
  :1100 and misses :1105 and :1108; `pop` at :1039 gives :1036 and misses :1040 and :1045.
- **P59** (Python: assignment in a top-level `try` dropped when the variable had an earlier value): webargs
  `Parser.parse` (core.py): `sources` of `data` at :452 gives :430 (the tuple unpack from `_prepare_for_parse`) and
  misses `data = self._process_location_data(...)` (:437) in the `try`. The `except` branch always raises, so only
  :437 reaches :452. This is the case wave 53 predicted for webargs.
- **P30** (Python `+=`-style augmented assignment ignored): path masks.py `simple`: `sources` of `mask` at :141 gives
  :123 and misses `mask ^= 0o777` (:129, inside an `if`).
- **P2 loop case** (Python: assignment inside a top-level loop dropped): path `_parts_iter` (__init__.py):
  `sources` of `loc` at :477 gives `loc = self` (:470) and misses `loc, child = prev.splitpath()` (:473) in the
  `while`.

## Notes on judging

- When T7 drops every assignment and only a bare declaration is left (`let raw: string`, `let currentKey: string |
  undefined`), the answer is a line that gives the variable no value at all. Same cause as T7, so no new ID; worth
  knowing because the wrong answer looks plausible.
- webargs `sources` of `schema` at core.py:338 finds all four branch assignments (:327, :329, :332, :335), and
  `location_data` at :389 finds the parameter and :375. Both reassignments sit inside an `if`, so P59 does not apply.
- proxy-addr: the log has an extra "no node" row for every question. The probe matches files by suffix, so
  `benchmark/index.js` also matched `index.js`. The second row for each question is the real answer for the root
  `index.js`.
- pkg-config-rs q2 (`callers` of `is_static_available`) gives 948 and the two calls in the Linux test, not the four
  in `system_library_mac_test`, which is `#[cfg(target_os = "macos")]`. cfg variant; tolerated.
- pkg-config-rs q9 (`callees` of `Config::run`) finds `targeted_env_var`, `command` and `cmd.output()` as the local
  `WrappedCommand::output` (:223); the second `self.command(...)` call sits in the `or_else` closure and belongs to
  it.
- webargs q4 (`callers` of `parse_json`) gives all 5 parser calls through `core.parse_json` and 5 test calls.

## Cases that worked (no fixture)

- webargs q3: all 7 `core.is_json(...)` calls across 7 parser modules, through `from webargs import core`, plus 4
  test calls.
- fontaine q3: all 7 calls of `parseCssValue` across css.ts, postcss.ts and transform.ts, including the ones inside
  callbacks passed to `walk`.
- ultrahtml q5: `callers` of `renderSync` includes the two `(child) => renderSync(child)` arrows as their own
  callers, `transformSync` and the one test call.
- pkg-config-rs q4: all 7 `self.targeted_env_var(...)` calls across three methods.
