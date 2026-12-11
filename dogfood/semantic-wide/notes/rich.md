# rich @3a109cc (python, flat, venv) WALL 0.80s queries 347 entry 177
q1 callers _render_buffer ✓ 6 (392, 870, 2065, 2088, 2116, jupyter.py:50)
q2 callees rich.print ✓ get_console, Console ctor (function-local import), Console.print
q3 refs cell_len ✓ 58; rg extras are Text.cell_len property / docstring, correctly excluded
q4 def Segment ✓ segment.py:48
q5 entry rich.print → 8 x main ("python -m rich._windows", ...). By design (functions called from `if __name__ == "__main__"`), but noisy: 63 functions in a library flagged main because ~30 modules have demo main blocks. DX note, not wrong.
q6 entry cell_len → null ✓ (not called from a main block)
q7 reach _environ.get("COLUMNS") in size ✓ 19 edges (int(columns) -> ConsoleDimensions -> size return)
q8 sources width@688 (`self._width = width`): WRONG only parameter@627; misses `width = int(columns) - self.legacy_windows` at 681 inside `if width is None:` (same as requests q8)
q9 uses write_console@73 ✓ 74
q10 callers get_console ✓ 13 src + 7 tests (rich.get_console attribute calls resolved here)
join fixtures ✓ 64/64
