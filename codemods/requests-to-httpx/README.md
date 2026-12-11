# requests-to-httpx

Moves synchronous `requests` code to `httpx`: calls, sessions, exceptions, auth classes, status codes and the response attributes that differ. It keeps requests' behaviour where the two libraries' defaults differ, so redirects are still followed and nothing times out after httpx's default 5 seconds. Code with no safe httpx equivalent stops the run and is listed in the workflow output, so a project is never left half on requests and half on httpx.

```python
# before
import requests

session = requests.Session()
session.verify = False


def get_user(base, user_id):
    try:
        response = session.get(f"{base}/users/{user_id}", timeout=(3, 10))
        response.raise_for_status()
    except requests.HTTPError as error:
        if error.response.status_code == 404:
            return None
        raise
    except requests.ConnectionError:
        return None
    return response.json()


def download(url, path):
    with requests.get(url, stream=True) as response:
        if not response.ok:
            return False
        with open(path, "wb") as out:
            for chunk in response.iter_content(chunk_size=8192):
                out.write(chunk)
    print(f"saved {response.url}")
    return True

# after
import httpx

session = httpx.Client(follow_redirects=True, timeout=None, verify=False)


def get_user(base, user_id):
    try:
        response = session.get(f"{base}/users/{user_id}", timeout=httpx.Timeout(10, connect=3))
        response.raise_for_status()
    except httpx.HTTPStatusError as error:
        if error.response.status_code == 404:
            return None
        raise
    except httpx.NetworkError:
        return None
    return response.json()


def download(url, path):
    with httpx.stream("GET", url, follow_redirects=True, timeout=None) as response:
        if response.is_error:
            return False
        with open(path, "wb") as out:
            for chunk in response.iter_bytes(chunk_size=8192):
                out.write(chunk)
    print(f"saved {response.url}")
    return True
```

The "after" code was run with httpx 0.29 against a local server: a found user, a 404, a refused connection and a redirected download all behave as they did with requests.

## What it handles

- `requests.get/post/put/patch/delete/head/options/request` become the httpx functions. Positional arguments after the URL become keywords, because httpx takes fewer positionals.
- Defaults: module calls get `follow_redirects=True` (not on `head`, which requests doesn't redirect either) and `timeout=None`, which is what requests does. `Session.head(...)` gets `follow_redirects=False`, because a requests session doesn't redirect `HEAD` while the client below does. Delete `timeout=None` where you're happy with httpx's 5-second default.
- `allow_redirects=` → `follow_redirects=`. `stream=False` is dropped.
- `data=` with a string or bytes body (a literal, `.encode(...)`, `json.dumps(...)`) → `content=`. Form dicts stay `data=`.
- A `(connect, read)` timeout pair → `httpx.Timeout(read, connect=connect)`. A name the file assigns a pair to (`TIMEOUT = (5, 15)`) is passed as `httpx.Timeout(T[1], connect=T[0]) if isinstance(T, tuple) else T`, which keeps numbers and `None` working.
- `proxies=` with one proxy for both schemes → `proxy=`.
- `get`, `head`, `options` and `delete` with a body (`json=`, `data=`, `files=`) → `request("GET", ...)`, because httpx's shortcuts take no body.
- `with requests.get(url, stream=True) as r` → `with httpx.stream("GET", url, ...) as r`, and the same for a client.
- `requests.Session()` → `httpx.Client(follow_redirects=True, timeout=None)`, in assignments, `with` blocks and `self.session = ...`. `verify`, `cert`, `proxies`, `trust_env` and `max_redirects` set straight after the session is made move into the constructor, because httpx only takes them there. `headers`, `auth`, `cookies` and `params` still work as attributes.
- Exceptions, in `except` clauses, `raise` and anywhere else: `HTTPError` → `HTTPStatusError`, `RequestException` → `HTTPError`, `ConnectionError` → `NetworkError`, `Timeout` → `TimeoutException`, `SSLError` → `ConnectError`, `MissingSchema`/`InvalidSchema` → `UnsupportedProtocol`, `ChunkedEncodingError` → `RemoteProtocolError`, `ContentDecodingError` → `DecodingError`, `JSONDecodeError` → `json.JSONDecodeError`; `ConnectTimeout`, `ReadTimeout`, `TooManyRedirects`, `InvalidURL` and `ProxyError` keep their names.
- `HTTPBasicAuth` → `BasicAuth`, `HTTPDigestAuth` → `DigestAuth`, `requests.codes.x` → `httpx.codes.x`.
- Responses: `.ok` → `not .is_error` (`not r.ok` → `r.is_error`), `.reason` → `.reason_phrase`, `.url` → `str(r.url)` where it's used as a string, `.iter_content()` → `.iter_bytes()` (`.iter_text()` with `decode_unicode=True`), `.iter_lines(decode_unicode=True)` → `.iter_lines()`.
- A value counts as a response when it comes from a converted call, a `with ... as r`, a parameter annotated `requests.Response`, or `e.response` in an `except requests.HTTPError as e` block. A value counts as a session when it is assigned from `Session()` or annotated `requests.Session`, including `self.session` across a class's methods.
- Imports: `import requests` → `import httpx`, and every `from requests[.x] import ...` merges into one `from httpx import ...` with the new names. Aliases are kept, and a new name that would clash with one in the file is imported under the old name. String annotations such as `"requests.Response"` are renamed too.

Running it twice changes nothing. `node_modules`, virtualenvs, `site-packages`, `build` and `dist` are skipped.

## What stops the run

A module that still raises `requests` exceptions doesn't match `except httpx.TimeoutException` in a converted caller, and the reverse. So if any file has code below, **nothing is written** and each case is listed under `leftForReview` with its line, and `blockedFiles` counts the files. Fix or exclude those files and run again, or pass `--param allow-partial=true` to convert the other files anyway and finish the rest by hand.

- **`responses`, `requests_mock`, `betamax`, `httmock` and other `requests_*` packages.** They patch requests itself and **don't intercept httpx**, so tests built on them would hit the network or fail after the move. Switch those tests to `respx` or `pytest-httpx` first.
- `session.mount`, adapters, `max_retries`, `requests.packages.urllib3`, `requests.utils`, `Request`/`PreparedRequest`, `AuthBase` and other names with no httpx equivalent. httpx retries are configured with `httpx.HTTPTransport(retries=...)`, and custom transports replace adapters.
- `hooks=` (httpx has `event_hooks` on the client, with a different signature), per-request `verify`, `cert` or `proxies` on a session call, `cert=` on a module call, and `proxies` that send each scheme to a different proxy (use `mounts`).
- `stream=True` outside a `with` block, a non-literal `stream=`, and a streamed response read whole with `.content`, `.text` or `.json()`; httpx needs `.read()` first.
- `with requests.get(url) as r` without `stream=True`: an httpx response isn't a context manager.
- Session attributes httpx doesn't have, or options (`verify`, `proxies`, ...) set after other code has run.
- `requests` or one of its functions used as a value (`self.http = requests`, `getattr(requests, method)`), star imports, subclassing `Session` or `Response`, building a `Response`, and `HTTPError(...)` built by hand (httpx's needs a request and a response).
- Response attributes httpx lacks: `apparent_encoding`, `raw`, `is_permanent_redirect`, `next`, `connection`. `e.response` on anything but `HTTPStatusError`: other httpx errors have no response.
- Calls with `*args`, unknown keyword arguments or too many positionals, and a body or `stream=True` on a function imported by name (`from requests import get`), which would need a different httpx function.

## What it leaves for review

These are converted but listed under `leftForReview`:

- `**kwargs` passed through to a call: the defaults are merged in front of them, but the keys inside may still be requests names (`allow_redirects`, `stream`, `verify` on a client).
- Strings and attributes that point at requests for patching, such as `mock.patch("app.requests.get")` and `monkeypatch.setattr(mod.requests, ...)`. Point them at httpx.
- `.ok` or `.iter_content` on a value the codemod can't trace to a response, and calls with requests-only options on an object it can't trace to a session.

## What it doesn't touch

- Dependencies: add `httpx` and remove `requests` when nothing else needs it.
- `raise_for_status()` raises for every non-2xx status in httpx, including 3xx such as 304, and requests raises only for 4xx and 5xx. With `follow_redirects=True` you only see a 3xx when redirects run out or for a 304.
- `httpx.Client` follows 20 redirects at most, and requests follows 30.
- `except requests.ConnectionError` also caught connect timeouts. `httpx.ConnectTimeout` is a `TimeoutException`, not a `NetworkError`, so add it where that matters.
- A `data=` variable holding a str or bytes body works in httpx 0.29 but warns that it should be `content=`.
- A timeout pair passed through a value the file doesn't assign (a parameter, a config object) still needs `httpx.Timeout`.
- Import order: new imports go where the requests imports were. Run your import sorter and formatter afterwards; the added arguments can make lines long.
- Async code: this codemod moves synchronous calls to `httpx.Client` only.

## Validation

Run on six real projects that use requests synchronously, each with a second run afterwards:

| Project | Files changed | Rewritten | Left for review | Result |
| --- | --- | --- | --- | --- |
| goldsmith/Wikipedia `d867847` | 2 | 1 `Session()`, 1 `Session.get()`, 1 timeout pair in a variable, 7 exceptions (3 in the library, 4 in tests) | 5 test patches of `wiki.requests` | Offline suite: 143 passed, 1 skipped before; 143 passed, 1 skipped after 7 hand-changed test lines (the 5 reported patches, and 2 assertions that the timeout is the tuple `(5, 15)`). Searches, a redirect, a read timeout, a refused connection and a 503 against a local fake API give the same results before and after. Second run: 0 files. |
| MicroPyramid/forex-python `e64dedc` | 2 | 10 `requests.get()` | none | Its tests call live APIs, so it was checked against a local rates server: rates, rates by date, decimal mode, a 400, a missing currency and a redirect give identical output before and after. Second run: 0 files. |
| nidhaloff/deep-translator `fa67ada` | 0 | — | 12 in 7 files: per-scheme `proxies=` passed through (8), `requests.utils.requote_uri` (2), `requests` used as a value, a hand-built `Response` | Stopped; nothing written. |
| lovvskillz/python-discord-webhook `98cce42` | 0 | — | 5: `requests.patch`/`requests.delete` passed as values (3), per-scheme `proxies=` (2) | Stopped; nothing written. Without the stop, `examples/timeout.py` would catch `httpx.TimeoutException` from a library still raising `requests.Timeout`. |
| ipinfo/python `6895083` | 0 | — | 20 in tests: hand-built `Response` objects (10), `requests` used as a value (10) | Stopped; nothing written. |
| ellisonleao/pyshorteners `940bde1` | 0 | — | 4: per-request `cert=` and per-scheme `proxies=` | Stopped; nothing written. |

The fixtures' expected files all parse under Python, and 15 of them were run with httpx 0.29 against a local server with `DeprecationWarning` as an error. No general requests-to-httpx converter was found to compare with; `bump-testclient` only covers Starlette's `TestClient`.

## Development

```bash
pnpm install --ignore-workspace
pnpm test                    # workflow fixtures, then a second run on each expected tree
pnpm run check-types
npx codemod jssg test --callback -l python src/scripts/migrate.ts tests/fixtures
npx codemod workflow validate -w src/workflow.ts
CODEMOD_UPDATE_FIXTURES=1 pnpm test   # update expected files after a change, then review them
```

Each directory in `tests/fixtures` holds one rule, with `input`, `expected` and the `data.json` that `codemod jssg test` checks. `tests/project-fixtures` hold cases that need the whole project, such as a blocked file stopping the run, and only the workflow runs them.
