# werkzeug @0f43c6e (python, src layout, editable .venv) on 5023488 — 7/10. WALL 0.7s, ENTRY 30 (click commands and `__main__` blocks in examples/manage-*.py)
q1 callers parse_options_header ✓ 16 = rg (minus 2 docstring examples)
q2 callers MapAdapter.match ✗ P11: 12 found (3 examples, 3 self.match in map.py, test_proxy_fix, 4 in test_routing). Misses ~130 `adapter.match(...)` in tests/test_routing.py, where `map = r.Map([...])` with `from werkzeug import routing as r`. The other 4 example calls go through `local.url_adapter` / `request.url_adapter` (dynamic attributes), fine to miss. Same overload decorator edge as before
q3 callees run_simple ✓ 11: is_running_from_reloader ×2, make_server, log_startup, _ansi_style, _log, run_with_reloader, serve_forever (call and callback), SharedDataMiddleware and DebuggedApplication ctors. server_close/fileno are stdlib socketserver methods
q4 def redirect (shorty/views.py:31) ✓ utils.py:211
q5 refs secure_filename ✓ 5 test calls + def; the rest are docstrings and the test's own name
q6 def adapter.match (shortly/shortly.py:110) ✗ P15 new: empty, although q2 lists this very call as a caller of MapAdapter.match. `adapter = self.url_map.bind_to_environ(...)` with `self.url_map = Map(...)` in `__init__`; def of `bind_to_environ` on line 108 is empty too. Fixture py-self-attr-def: def through `self.url_map.bind()` and the `adapter` it returns is empty, callers of both find the call; the same code with a local `url_map = Map()` resolves
q7 uses fd@1090 ✓ 1103 (`fd=fd`)
q8 callers Response.get_data ✗ P11: 4 internal `self.get_data()` found; misses tests/test_wrappers.py:787 `resp.get_data()` with `resp = wrappers.Response()` (`from werkzeug import wrappers`). The other test calls are Request.get_data
q9 sources application@1097 ✓ the parameter (962), and the SharedDataMiddleware (1077) and DebuggedApplication (1082) reassignments
q10 callers check_password_hash ✓ 4 = rg
