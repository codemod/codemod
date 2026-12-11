# httpx @e347fb5 (python, flat layout, venv) WALL 0.38s queries 143 entry 73
q1 callers Client._send_single_request ✓ only _client.py:979 (async twin not mixed in)
q2 callees _send_handling_auth ✓ sync_auth_flow, _send_handling_redirects, read, close
q3 refs get_environment_proxies ✓ 5 incl tests/test_utils.py:9,112 (flat layout: absolute imports from tests DO resolve here, unlike requests/flask src layout)
q4 def from _client.py:246 ✓ _utils.py:30
q5 entry _api.get → null (library API gap)
q6 entry get_environment_proxies (private) → null ✓
q7 sources transport@1014 ✓ 1005 assignment
q8 uses start@1006 ✓ 1020 BoundSyncStream(start=start)
q9 reach proxy_info ✓ 88 edges (is_ipv4_hostname, return to _client.py:246 and tests)
q10 callers _api.request ✓ 7 (get..delete)
entry: script httpx + click main ✓
join fixtures ✓ 72/73; the one miss (tests/test_exceptions.py:39 `server: TestServer`) is my rule (inside defaults to direct parent), not codemod
