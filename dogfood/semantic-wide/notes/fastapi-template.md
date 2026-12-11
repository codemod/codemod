# full-stack-fastapi-template @a79cf1c backend/ (python, uv workspace venv) WALL 0.29s queries 161 entry 27
all 10 ✓: q1 callers authenticate 4; q2 callees login_access_token (crud.authenticate, security.create_access_token); q3 refs get_user_by_email 14/14; q4 def settings config.py:91; q5 entry POST /api/v1/login/access-token; q6 entry dependency get_current_user; q7 reach form_data.password 51 edges (authenticate -> verify_password -> ...); q8 sources token param; q9 callers get_password_hash 5/5; q10 def `security` module -> security.py:1
entry: 23 http (= 23 @router routes, prefixes right) + 3 dependency functions + main ✓
join Depends($F) -> def $F ✓ 8/8 (Depends(reusable_oauth2) correctly no edge: object, not function)
