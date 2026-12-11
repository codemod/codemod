# jinja @5ef7011 (python, editable .venv) on fixes-3 (7460b88+patch) — 6/10 + 1 gap, join ✓. WALL 1.6s, ENTRY 1 (main)
q1 callers make_attrgetter (filters.py:58) ✓ 11 = all 11 rg call sites
q2 refs select_autoescape (utils.py:581) ✗ P5: tests/test_utils.py:15, 119 + def; misses src/jinja2/__init__.py:40 `from .utils import select_autoescape as select_autoescape` (docstring hits at 594/604 fine)
q3 callees _load_template (environment.py:956) ✓ make_globals, cache.get (LRUCache.get), loader.load; stdlib weakref.ref / dict.update not listed (external)
q4 sources rv@318 (filters.py, do_xmlattr) ✓ 310, 313 (in `if autospace`), 316 (in `if eval_ctx.autoescape`) — P2 fix holds
q5 uses template@974 ✓ 977, 978
q6 callers Environment.get_template GAP: 101; all 20 rg misses are calls on untyped pytest fixture params (`def test_x(self, env)`, conftest `def env(): return Environment()`) or the untyped helper `_test_common(env)`; 2 are string literals in compiler.py. Extras right: pytest.raises(..., env.get_template, ...) callbacks, multi-line chains. Also a `callback @internalcode` edge (the decorator on get_template), same as click's `@t.overload`.
q7 def Markup (filters.py:316) ✓ .venv markupsafe/__init__.py:84 external
q8 refs do_upper ✓ 214 + FILTERS 1860
q9 callers Environment.from_string ✗ 232 of 648 rg lines. Most misses are fixture params (gap above), but also: tests/test_api.py:32,34,36 `for env in Environment(), SandboxedEnvironment(): env.from_string(...)` (P9), and environment.py:1211 `env = get_spontaneous_environment(cls.environment_class, ...)` where `def get_spontaneous_environment(cls: type[_env_bound], *args) -> _env_bound` (P13 new). Fixture py-typevar-return.
q10 callers Template.render ✗ 330; misses test_api.py:33,35,37 (P9 loop); rest are fixture-derived templates (gap) and a docstring. +24 "extras" are multi-line call sites reported at their first line.
join FILTERS dict value -> def ✓ 48 edges = the 48 `do_*` entries (abs/len/escape/soft_str have no workspace def), 0 wrong; async do_first etc. map to the async def.
