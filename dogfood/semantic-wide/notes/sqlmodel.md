# sqlmodel @57cbdff (python, editable .venv) on fixes-3 — 9/10, join ✓. WALL 1.6s, ENTRY 162 (main 78, http 57, dependency 30, hook 13, cli 10)
q1 callers Session.exec (orm/session.py:29, first @overload) ✓ 117: all `with Session(engine) as session: session.exec(...)` in docs_src/tests, plus greenlet_spawn(self.sync_session.exec, ...) callback. rg misses are docstrings/comments and AsyncSession.exec calls (a different method, correctly excluded). One `callback @overload` decorator edge (same noise as click/jinja).
q2 refs get_column_from_field ✓ 643 + def
q3 callees get_sqlalchemy_type ✓ _get_sqlmodel_field_value, get_sa_type_from_field, get_field_metadata, UTCDateTime() ctor. Gap: `AutoString(length=...)` (workspace class with no own __init__, base is sqlalchemy TypeDecorator) has no edge; fixture py-ctor-no-init: `Plain()` and `FromExternal("1")` give no callee, `Child(2)` -> inherited Base.__init__ works.
q4 def select (tutorial004.py:36) ✓ sql/_expression_select_gen.py:106 (first overload)
q5 entry main (tutorial004.py:40) ✓ main `python -m docs_src.tutorial.select.tutorial004`
q6 uses metadata@732 ✓ 749, 775, 776
q7 callers Field (main.py:243) ✗ 441 of 446 call sites; misses Field(...) inside `Annotated[...]` annotations: tests/test_future_annotations.py:11,39,43,45, tests/test_datetime.py:77 (P14 new; refs do list them). Fixture py-call-in-annotation.
q8 def Session (tutorial004.py:26) ✓ orm/session.py:27
q9 refs Hero (tutorial004.py:4) ✓ 4, 22, 23, 24, 36
q10 callers _get_sqlmodel_field_value ✓ 10 = rg
join `select($C)` -> `class $C` ✓ 109 edges, 0 cross-file although ~100 docs_src files each define their own `Hero`
