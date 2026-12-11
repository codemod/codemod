# flask @49943b5 (python, uv sync) WALL 0.45s queries 184 entry 62
q1 callees full_dispatch_request ✓ (ensure_sync callback, preprocess_request, dispatch_request, handle_user_exception, finalize_request)
q2 callers Flask.url_for: WRONG only jinja callback app.py:493; misses helpers.py:244 `current_app.url_for(` (current_app: FlaskProxy(ProxyMixin[Flask], Flask))
q3 refs current_app (globals.py:44): WRONG 45 refs, all relative-import users in src; misses src/flask/__init__.py:9 `from .globals import current_app as current_app`, every `from flask import current_app` user (tests/test_cli.py:17.., examples/tutorial/flaskr/db.py:5,16,37) and `flask.current_app` attribute uses in tests
q4 def get_db (auth.py:56) ✓ db.py:9
q5 entry helpers.url_for → null (library API gap, as requests)
q6 entry tutorial auth.register (`@bp.route("/register")`) → null. WRONG? ENTRY has 18 (task 3, cli 14, main 2, script 1) and zero http: no @app.route/@bp.route found anywhere in repo (examples/tutorial/flaskr/blog.py:16 `@bp.route("/")`, __init__.py:26 `@app.route("/hello")`). FLASK framework exists in frameworks.rs; suspect first-party flask (repo is flask itself) breaks qualified-name match -> fixture
q7 reach request.form["username"] ✓ 20 edges (db.execute insert, flash(error) via f-string, into helpers.flash)
q8 sources password@68 ✓ auth.py:55
q9 callers Flask.make_response: WRONG only app.py:1078; misses helpers.py:197 `current_app.make_response(args)` (same proxy cause as q2)
q10 def request (auth.py:53) ✓ globals.py:57 through flask/__init__ re-export
join register_blueprint($B) -> `$B = Blueprint(...)` ✓ 9 edges incl. expected __init__.py:39->auth.py:16, :40->blog.py:13
