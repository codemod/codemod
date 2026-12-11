# httpie @5b604c3 (python, editable .venv) on fixes-3 — 10/10. WALL 0.35s, ENTRY 10 (main 11, script 3)
q1 entry __main__.main ✓ main `python -m httpie`, script `http` + `https` (setup.cfg console_scripts), main via extras/packaging http_cli.py
q2 callers make_request_kwargs ✓ client.py:60 (only call)
q3 callees make_request_kwargs ✓ json_dict_to_request_body, make_default_headers, finalize_headers, get_multipart_data_and_content_type, prepare_request_body, and the default-arg lambda passed on as body_read_callback
q4 sources data@366 ✓ 337 (args.data), 340 (in if), 354 (tuple target in if)
q5 uses headers@351 ✓ 354, 363, 370
q6 def `main` imported inside a function (`from httpie.core import main` at __main__.py:8) ✓ core.py:146
q7 refs collect_messages ✓ core.py:15, 207 + def
q8 callers program ✓ callback main_program=program at core.py:162
q9 callers get_httpie_session ✓ client.py:51, manager/tasks/sessions.py:31
q10 def env.config ✓ context.py:140 (property)
