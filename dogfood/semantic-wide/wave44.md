# Forty-fourth wave: 6 more repos on 06c07e503

Binary: **06c07e503** (`dev/2.2.2-integration`, still the tip). Logs in `logs-w44/`. Specs in
`specs/{magicast,serve-static,finalhandler,h11,tinycss2,http}.json`.

**Result: 59 right of 60**, with no new finding. The one miss is the known T7 in serve-static.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| magicast | ts | e388851 | 10/10 | | 0.4s |
| serve-static | js (CJS) | 6e3606f | 9/10 | T7 | 0.1s |
| finalhandler | js (CJS) | 17a4350 | 10/10 | | 0.1s |
| h11 | py | 62c5068 | 10/10 | | 0.2s |
| tinycss2 | py | 2cab270 | 10/10 | | 0.1s |
| http | rust | e8e7ef1 | 10/10 | | 42s |

## New findings

None.

## Known findings seen again

- **T7 (serve-static q7).** `sources` of `path` at index.js:95 (`send(req, path, opts)`) answers only
  `var path = parseUrl(req).pathname` (:87) and misses the reassignment `path = ''` (:91, inside an `if`).

## Notes on judging

- finalhandler: every helper is called from the anonymous `function (err)` that `finalhandler` returns
  (index.js:78), so that function is the expected caller, and `createHtmlDocument` is called from the nested
  `write` inside `send`.
- tinycss2 q8: `node._serialize_to(write)` (serializer.py:122) calls the node method, not the module
  function, so leaving it out is right.

## Cases that worked (no fixture)

- http q3 and q4: `callers` of `Authority::from_shared` and `PathAndQuery::from_shared`, two associated
  functions with the same name, keep their call sites apart across uri/mod.rs, authority.rs and path.rs.
- http q10: `callers` of `Authority::port` finds `a.port()` inside the closure `|a| a.port()` in
  `self.authority().and_then(...)` (uri/mod.rs:638).
- h11 q5: `self._cstate.process_error(role)` resolves through an attribute assigned `ConnectionState()` in
  `__init__`; q8 lists 9 callees of `_process_event`, including `self._cstate.*` methods in another file.
- finalhandler q8: `callers` of the nested `write` lists the direct call and `onFinished(req, write)` as a
  callback edge.
- magicast q6: `callers` of `detectCodeFormat` includes test call sites inside nested `it(...)` callbacks.
- serve-static q6: `callers` of `serveStatic` (`module.exports = serveStatic`) finds test.js through
  `require('..')`, including `serveStatic.bind(...)`.
