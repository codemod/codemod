# marshmallow @567dfde (python, src layout, editable .venv) on 5023488 — 8/10, join ✓. WALL 1.4s, ENTRY 6 (5 flask routes in examples/flask_example.py without flask installed, benchmark main)
q1 callers ErrorStore.store_error ✓ 8 of 9 call sites. Miss schema.py:524 is in the @staticmethod _call_and_store, where `error_store` is an untyped parameter (gap, like pytest fixture params)
q2 callees Schema._deserialize ✓ is_sequence_but_not_string, is_collection, set_value, store_error ×3, self._deserialize, _call_and_store, plus the nested `getter` passed as getter_func. Rest are builtins/dict methods
q3 def load (package_json_example.py:54 `PackageSchema().load(pkg)`) ✓ schema.py:707 (first spec had line 53, fixed)
q4 callers _call_and_store ✓ 3 = rg (+ the @staticmethod decorator edge, same noise as click/jinja)
q5 refs is_sequence_but_not_string ✓ 6 = rg
q6 uses validated_value@1150 ✗ P12: 1157 right, also lists 1171, which belongs to the assignment at 1165 in the sibling `else:` branch
q7 callers Field.serialize ✗ 0. ~170 calls in tests are `field = fields.Function(...)` / `fields.Str()` then `field.serialize(...)`: the instance is built with a module attribute (`from marshmallow import fields`), P11. schema.py:541 `for attr_name, field_obj in self.dump_fields.items(): field_obj.serialize(...)` with `dump_fields: dict[str, Field]` is also missed: loop variables over an annotated container get no type (P9 variant; fixture py-dict-items-loop: `for f in fs` with `fs: list[Field]`, and `fs.items()`, both missed; `f: Field` param found). `definition` of those same `.serialize` calls does resolve to fields.py:2, so callers and definition disagree)
q8 def dump (flask_example.py:99 `authors_schema.dump`, module-level `AuthorSchema(many=True)`) ✓ schema.py:548
q9 sources validated_value@1165 ✓ the `self._call_and_store(...)` call
q10 callers Schema.from_dict ✓ 7 = rg minus a docstring (+ @classmethod decorator edge)
join `Nested($C)` (identifier directly in the argument list) -> `class $C` ✓ 76 edges, every edge names its class, 0 wrong cross-file although test files each define their own `Child`/`ChildSchema`/`NestedSchema`; the 3 cross-file ones are tests/base.py UserSchema imported by tests and `Nested(Schema)` -> schema.py:225. Misses are `Nested(X())` (identifier not directly in the argument list), by the rule
