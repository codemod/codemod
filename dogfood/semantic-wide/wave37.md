# Thirty-seventh wave: 6 more repos on 06c07e503

Binary: **06c07e503** (`dev/2.2.2-integration`, still the tip). Logs in `logs-w37/`. Specs in
`specs/{pino,piscina,yarl,isort,multer,rust-csv}.json`. No fixtures this wave.

**Result: 53 right of 60**, with no new finding. Six of the seven misses are in multer, which is written in
the older prototype style that T32 covers (`Counter.prototype.isZero = function ...`, called on
`new Counter()` instances and through `this.`). The seventh is T31 in pino.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| pino | js (CommonJS) | 8faeddc | 9/10 | T31 | 0.2s |
| piscina | ts | 8d961ea | 10/10 | | 0.1s |
| yarl | py | ec7381c | 10/10 | | 0.5s |
| isort | py | 09dcdcb | 10/10 | | 0.3s |
| multer | js (CommonJS) | 2c380d0 | 4/10 | T32 x5, T31 | 0.1s |
| rust-csv | rust | 05612e8 | 10/10 | | 13s |

## New findings

None.

## Known findings seen again

- **T32 (x5, multer).** `lib/counter.js` and `lib/file-appender.js` define methods as
  `X.prototype.m = function ...`; `lib/make-middleware.js` calls them on `var pendingWrites = new Counter()`
  and `appender = new FileAppender(...)`.
  - q2, q3: `callers` of `FileAppender.prototype.insertPlaceholder` / `removePlaceholder` are 0 (expected
    make-middleware.js:356 and eight `appender.removePlaceholder(...)` sites).
  - q4: `callers` of `Counter.prototype.increment` is 0 (expected make-middleware.js:382).
  - q5: `callers` of `Counter.prototype.isZero` is 0 (expected counter.js:23 `this.isZero()` and
    make-middleware.js:186).
  - q10: `callers` of `Multer.prototype._makeMiddleware` is 0 (expected index.js:168, 180, 191, 200, all
    `this._makeMiddleware(...)`).
- **T31 (pino q9, multer q9).** `def` stops at the destructured or plain `require` binding:
  pino `assertLevelComparison` answers pino.js:11; multer `removeUploadedFiles` answers
  test/error-handling.js:8.

Spec note: multer q8 (`index.js:236 multer`) and q10 (`index.js:108 function`) named a token the runner could
not pick on its first two tries; its third try resolved to the enclosing function (`multer` at 236:1 and the
function expression at 108:36), and those answers are judged.

## Cases that worked (no fixture)

- rust-csv q2: `callers` of `ByteRecord::clone_truncated` finds reader.rs:2121 and :2158 (the byte-record
  iterators) and string_record.rs:618, and correctly leaves out reader.rs:2045 and :2082, where `self.rec` is a
  `StringRecord` and the call goes to `StringRecord::clone_truncated`.
- multer q8: `callees` of `multer` finds both `new Multer(...)` constructor calls.
- piscina: tests import `../dist/...`, which isn't built, so test call sites were not required.
- yarl and isort: Python callers across modules, including `self.` and module-qualified calls, all right.
