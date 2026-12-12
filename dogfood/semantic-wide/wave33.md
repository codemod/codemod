# Thirty-third wave: 6 more repos on 06c07e503

Binary: **06c07e503** (`dev/2.2.2-integration`, still the tip). Logs in `logs-w33/` and `logs-w33b/`
(magic-string); magic-string q9 rerun in `logs-w33c/` (spec `specs/magic-string-b.json`), because the first
probe was one line off; fixture runs in `logs-w33fx/`. Specs in
`specs/{tinyglobby,send,markdown-it-py,bleach,rust-hex,magic-string}.json`.

**Result: 56 right of 60**, with one new finding, **T39**: in TypeScript a value taken out of a standard
generic container (an index into `C[]`, `Map<K, C>.get()`, `Array.find()`) gets no type, so method calls on it
are lost to `def`, `callers` and `callees`. All three magic-string misses are T39. The fourth miss is T32.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| tinyglobby | ts | d9f76e1 | 10/10 | | 0.1s |
| send | js (CommonJS) | 4d246b3 | 9/10 | T32 | 0.1s |
| markdown-it-py | py | d504583 | 10/10 | | 0.2s |
| bleach | py | f0355a7 | 10/10 | | 0.3s |
| rust-hex | rust | e25a870 | 10/10 | | 9.7s |
| magic-string | ts | 5dcd2bc | 7/10 | **T39** x3 | 1.1s |

## New findings

| ID | Repro |
|---|---|
| T39 | `fixtures/ts-declare-field-elem`: `def c.ts:5 edit` (`arr[i].edit()` with `const arr: Chunk[]`) is empty, expected a.ts:2; `def b.ts:16 edit` (`this.m.get(i)!.edit()` with `m: Map<number, Chunk>`) is empty, expected a.ts:2. Controls `def b.ts:10 edit` (`new Chunk().edit()`) and `def b.ts:11 edit` (`this.one.edit()`, field `one: Chunk`) resolve |

- **T39 medium. Values from standard generic containers get no type.** magic-string keeps its chunks in
  `byStart: Map<number, Chunk>` and its bundle sources in `sources: BundleSource[]`. So `def` of `chunk.edit` at
  MagicString.ts:925 (`chunk` from `this.byStart.get(start)`) is empty, `callees` of `remove` misses that
  `chunk.edit` call, and `callers` of `trimEndAborted` misses Bundle.ts:517, `source.content.trimEndAborted()` with
  `const source = this.sources[i]`. In the fixture, `callers` of `Chunk.edit` (a.ts:2) finds only the two
  control calls out of 15: every call through an array index (local, plain field or `declare` field), `Map.get`
  (with or without `!` or a narrowing `if`) and `arr.find()` is missing. This is the small repro T17 lacked:
  T17 is the xstate case of the same gap. A `for…of` over the same array (c.ts:12) is still T14.

## Known findings seen again

- **T32.** send q6: `callers` of `SendStream.prototype.error` (index.js:165) is 0; all its calls are
  `this.error(...)` inside other `SendStream.prototype` methods.

## Cases that worked (no fixture)

- tinyglobby: `callers` of the overloaded `globSync` implementation finds all 10 calls, matching grep, across
  the overload signatures.
- send: `callers` of the exported `send` factory finds all 27 test calls; `def` of `SendStream` resolves to
  index.js:93 through the CommonJS export.
- markdown-it-py: `callers` of `Ruler.enable` finds all 17 calls; `validateLink` is found through `state.md`;
  `callees` of `MarkdownIt.parse` gives `StateCore` and `self.core.process`.
- bleach: calls through `from bleach import html5lib_shim` and `html5lib_shim.match_entity(...)` across three
  modules are complete, and `self.` method calls in the linkifier filter are complete.
- rust-hex: trait impls of `FromHex::from_hex` are found as callers through the generic `decode` and the serde
  visitors; closures in `benches/` (a target of the same package) are reported as callers of `encode`/`decode`.
- magic-string: `_split` has 13 callers and all 13 were found (the 14th grep hit is a comment).
