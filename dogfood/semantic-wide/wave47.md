# Forty-seventh wave: 6 more repos on 06c07e503

Binary: **06c07e503** (`dev/2.2.2-integration`, still the tip). Logs in `logs-w47/` (perfect-debounce q2 asked
again at the right line in `logs-w47b/`, fixtures in `logs-w47fx/`). Specs in
`specs/{listhen,content-disposition,perfect-debounce,itemadapter,typeguard,fst}.json`.

**Result: 54 right of 60**, with one new Python finding (P55): `isinstance(x, C)` does not give `x` the type `C`
inside the branch. The other misses are known (T7 twice, T38 twice, R8).

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| listhen | ts | 2466b69 | 9/10 | T7 | 0.1s |
| content-disposition | ts | 01734c2 | 9/10 | T7 | 0.1s |
| perfect-debounce | ts | 430686f | 8/10 | T38 x2 | 0.1s |
| itemadapter | py | bab5cc7 | 9/10 | P55 | 0.1s |
| typeguard | py | 0322f44 | 10/10 | | 0.3s |
| fst | rust | 5907b47 | 9/10 | R8 | 17s |

## New findings

| ID | Repro |
|---|---|
| P55 | `fixtures/py-dc-ctor/u.py`: `def f(obj: object):` then `if isinstance(obj, Plain): obj.bump()`: `callers` of `Plain.bump` is empty and `callees` of `f` leaves out `obj.bump()`. The same with `isinstance(obj, cls)` in a classmethod: `callers` of `Holder.h` is empty. |

- **P55** is medium. `isinstance` checks are the usual way to branch on a type in Python, and every method call
  inside such a branch on a value typed `object`, `Any` or a union loses its edge. In itemadapter it hides
  `obj.asdict()` in `ItemAdapter._asdict` (q6).

## Known findings seen again

- **T7 (listhen q6).** `sources` of `https` at listen.ts:125 answers `let https = false` (:120) and misses
  `https = await resolveCertificate(httpsOptions)` (:124), the line just above the read.
- **T7 (content-disposition q8).** `sources` of `result` at index.ts:509 answers `let result = type` (:475) and
  misses the three `result += ...` lines (:486, :492, :505).
- **T38 (perfect-debounce q7, q10).** `def` of `debounced.cancel()` and `debounced.isPending()` in the tests is
  empty. `debounce()` returns `DebouncedReturn`, a type alias that intersects a function type with
  `{ cancel: () => void; ... }`. `fixtures/ts-intersect-prop` shows that the interface, plain object type and
  intersection forms all give an empty `def`, though `callees` of the caller does list the arrow functions
  assigned to `cancel`.
- **R8 (fst q8).** `sources` of `addr` at raw/build.rs:269 answers `let mut addr = NONE_ADDRESS` (:261) and
  misses `addr = self.compile(&node)?` (:268).

## Notes on judging

- itemadapter q8 (`callees` of `ItemAdapter.get_json_schema`) lists `cls._get_adapter_class(...)` and resolves
  `adapter_class.get_json_schema(...)` to `AdapterInterface.get_json_schema` through the return annotation
  `type[AdapterInterface]`. It leaves out `_JsonSchemaState(...)`, a dataclass with no written `__init__`.
  `fixtures/py-dc-ctor` shows that `callees` never lists a call to a dataclass, local or imported, while `def` of
  the class name works. Since there is no `__init__` in the source to point at, this is not counted as wrong.
- itemadapter q3 (`callees` of `ItemAdapter.__init__`) lists only `_find_adapter_class`; the other calls go
  through loop variables or a variable holding a class.
- typeguard q2 and q6: `def` of `evaluate_forwardref` (three definitions under `sys.version_info` branches) and
  of the overloaded `check_type` answer the first definition, which is fine.
- fst q7 (`callers` of `Builder::memory`) leaves out two calls inside `macro_rules!` bodies in raw/tests.rs.

## Cases that worked (no fixture)

- listhen q2: `callers` of `generateCACert` finds all 12 test calls through `_private.generateCACert(...)`, where
  `_private` is an exported object literal holding the function.
- listhen q9: `def` of `createDevServer` in cli.ts follows `export { createDevServer } from "./dev"` in
  server/index.ts to dev.ts:49.
- typeguard q8: `callees` of `check_return_type_internal` resolves `exc.append_path_element(...)`, where `exc`
  comes from `except TypeCheckError as exc`.
- typeguard q9: `sources` of `annotation` answers both the parameter and the reassignment inside `try`.
- fst q3: `callees` of `compile` resolves `cell.insert(...)`, where `cell` is bound by
  `if let RegistryEntry::NotFound(cell) = entry`, to registry.rs:124.
- perfect-debounce q1: `callers` of the closure `applyFn` lists all four calls, each under the inner callback it
  sits in.
