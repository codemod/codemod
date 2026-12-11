# requests @76dfda3 (python, editable venv) WALL 0.32s queries 194ms entry 45ms
q1 refs utils.py:231 get_netrc_auth: WRONG missing tests/test_utils.py:26,162,170,180 (absolute `from requests.utils import`) and test_requests.py:688,695,716. def from test_utils.py:162 DOES resolve to utils.py:231 (asymmetric). refs from tests/test_utils.py:162 gives only 162,170,180 (misses import line 26 and the definition).
q2 def merge_setting ✓
q3 callers api.request ✓ 9 (7 api + 2 tests)
q4 callees Session.request ✓ (prepare_request, merge_environment_settings, send, Request ctor, _is_prepared alias→is_prepared)
q5 entry api.get → null. GAP: Python library public API (re-exported in __init__) not an entry point; only kind main found (help.py:126)
q6 entry sessions.session → null (same gap)
q7 def get_netrc_auth from sessions.py:330 ✓ external utils.py:231
q8 sources verify@865: WRONG only parameter@836; misses reassignment at 856-860 inside `if self.trust_env:`/`if verify is True...` block
q9 reach from os.environ.get("REQUESTS_CA_BUNDLE") ✓ 48 edges into merge_setting and out to send_kwargs
q10 callers merge_setting ✓ 8
join pytest fixtures ✓ 146 edges, spot-checked httpbin/httpbin_secure
extra: def `requests.sessions.get_netrc_auth` (module attribute, test_requests.py:688) → [] WRONG, expected sessions.py:53 / utils.py:231
