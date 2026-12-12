# Twenty-third wave: 6 more repos on 06c07e503

Binary: **06c07e503** (`dev/2.2.2-integration`, still the tip). Logs in `logs-w23/`, fixture runs in `logs-w22fx/`.
Specs in `specs/{invoke,schema,koa,axios,class-validator,lru-rs}.json`.

**Result: 51 right of 60**, with 1 new finding (P44). T32 turns out wider than wave 22 said: `this` has no type
in any object-literal method, in TypeScript too. The other misses are T31, T7, P2 and P19.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| invoke | py | 6a71e68 | 9/10 | P19 | 0.4s |
| schema | py | 310a123 | 8/10 | **P44**, P2 | 0.2s |
| koa | js (CommonJS) | cac592c | 4/10 | T32 x4, T31, T7 | 0.1s |
| axios | js (ESM) | 26fd9fd | 10/10 | | 0.5s |
| class-validator | ts | 2e1a5c2 | 10/10 | | 0.3s |
| lru-rs | rust | ada9aaf | 10/10 | | 20s |

## New finding

- **P44 medium. Python `callers` and `callees` ignore a receiver typed by a TypeVar bound, though `def` uses it.**
  schema `And.validate` iterates `for sub_schema in self._build_schemas()` (`-> List[TSchema]`,
  `TSchema = TypeVar("TSchema", bound="Schema")`), so `sub_schema.validate(...)` is `Schema.validate`; `callees` of
  `And.validate` lists only `_build_schemas`. Fixture `py-typevar-bound-plain`:

  ```python
  T = TypeVar("T", bound=Schema)
  def plain(x: T) -> None:
      x.validate(1)      # def -> Schema.validate, right; not in callers of Schema.validate, callees of plain is 0
  ```

  When the TypeVar comes back from a method of a `Generic[TSchema]` class (`self.one().validate()` or the loop
  above), even `def` is empty (fixture `py-typevar-bound-iter` q2, q3); that part is P13.

## Known findings, wider or seen again

- **T32 is wider: `this` has no type in any object-literal method, JavaScript or TypeScript.** koa's response.js and
  context.js are `module.exports = { remove(field) {...}, set(field) { this.remove(...) } }`: callers of `remove`,
  `redirect` and context `toJSON` are 0 (9 + 2 + 1 calls through `this`), and callees of `back` is 0. Fixture
  `js-object-literal-this`: callers of `remove` is 0 in response.js (CommonJS) and in esm.mjs; in lit.ts (the same
  code as TypeScript) callers finds only `proto.remove(field)` and `def` of `this.remove` is empty. TypeScript gives
  `this` the object literal's type here.
- **T31 again.** koa `def` of `isStream` at application.js:347 answers the local `require('./is-stream.js')` (:22).
- **T7 in JavaScript again.** koa `sources` of `stream` at application.js:349 gives only `let stream` (:343) and
  misses the three `else if` assignments (:345, :346, :347).
- **P2 (loop).** schema `sources` of `data` at :162 gives the parameter only, not `data = sub_schema.validate(...)` in
  the `for` body (:161). Repro: `fixtures/py-sources-loop-kill`.
- **P19.** invoke `callers` of `Loader.load` misses program.py:716 `loader.load(coll_name)`, where
  `loader = self.loader_class(...)` and `self.loader_class = loader_class or FilesystemLoader`.

## T33 narrowed

class-validator `def` of `this.validatorOptions` (a `private validatorOptions?` constructor parameter) lands on the
parameter, right. Rerunning `ts-param-property` with that query shows the same: `def` of `this.parent` is right, and
only calls through it (`this.parent.get()`) are lost. Wave 22's text is updated to say so.

## Cases that worked

- axios (ESM JavaScript): 104 callers of `mergeConfig` across lib and tests, callers through
  `const merge = mergeMap[prop] || mergeDeepProperties; merge(...)`, callees through an arrow passed as an argument.
- class-validator: TypeScript overloads (`validate`, `validateSync` both reach `coreValidate`), callers of
  `registerDecorator` from sample and test decorators, callees inside `Promise.all(...).then(() => ...)`.
- invoke: callers through `map(self.transform, ...)` and `map(coll.transform, ...)` (as `callback`), string
  annotations (`runner: "Runner"` gives `Runner.run`).
- lru-rs: `LruCache::construct` from 6 constructors, 16 callers of `KeyWrapper::from_ref` in `Borrow` impls and
  generic methods, a shadowed `let node_ref` in `sources`.

## Repros (one line each)

| Finding | Repro |
|---|---|
| P44 | `fixtures/py-typevar-bound-plain`: `callers m.py:5 validate` lists only m.py:17, expected m.py:13 too |
| T32 (object literal) | `fixtures/js-object-literal-this`: `callers response.js:3 remove` is 0, expected response.js:8 |
