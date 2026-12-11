# click 656c391 (python, src layout, editable venv) WALL 4.0s
q2 callers _posixify ✓ 475,482 | q3 callees echo ✓ (cached-stream factory funcs, _find_binary_writer, should_strip_ansi, resolve_color_default, strip_ansi) | q5 entry repo cli ✓ script "repo" | q7 callers find_root ✓ decorators.py:504 | q9 uses out ✓
q1 refs echo (utils.py:235) = 32, src relative imports only. WRONG: misses src/click/__init__.py:71 `from .utils import echo as echo` and every `click.echo(` user (tests/test_utils/test_echo.py 19, examples). P1 + new P5.
q4 sources file@329 WRONG: param@237 only, misses `file = _default_text_stderr()`@284 / `_default_text_stdout()`@286 inside `if file is None:` (P2).
q6 def `click.echo` (examples/repo/repo.py:81) -> [] WRONG, expected utils.py:235 (P1, module attribute through package re-export).
q8 refs get_app_dir (utils.py:437) = only the def. WRONG: misses __init__.py:73 `from .utils import get_app_dir as get_app_dir` (P5: redundant-alias re-export not a reference, though plain `from .utils import echo` in termui.py:25 is).
q10 callers Context.invoke (core.py:872, impl after two @t.overload stubs at 865/870) = 0. WRONG: expected core.py:941, 1852, 2432, decorators.py:63 + tests. P6: @overload hides callers.
entry: 10 script (example pyproject scripts) ✓
join `@$G.command(...)` -> `def $G` ✓ 95 same-file edges (467 decorators; 367 are `@click.command` with no def click, right to skip)
