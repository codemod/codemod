# fastapi-on-event-to-lifespan

Moves FastAPI and Starlette `@app.on_event("startup")` / `@app.on_event("shutdown")` handlers, and `app.add_event_handler(...)` calls, into a `lifespan` context manager passed to the app's constructor. The handler functions stay as they are and the lifespan calls them in the order they were registered: startup handlers before `yield`, shutdown handlers after it. Async handlers are awaited and sync ones are called directly, as FastAPI did. Once an app has `lifespan=`, FastAPI ignores its `on_event` handlers, so an app is converted whole or left whole, never half.

```python
# before
from fastapi import FastAPI

LOG = []

app = FastAPI(title="Inventory")


@app.on_event("startup")
async def connect_db():
    LOG.append("connect")


@app.on_event("startup")
def warm_cache():
    LOG.append("warm")


@app.on_event("shutdown")
async def disconnect_db():
    LOG.append("disconnect")
```

```python
# after
from contextlib import asynccontextmanager

from fastapi import FastAPI

LOG = []


@asynccontextmanager
async def lifespan(app: FastAPI):
    await connect_db()
    warm_cache()
    try:
        yield
    finally:
        await disconnect_db()


app = FastAPI(title="Inventory", lifespan=lifespan)


async def connect_db():
    LOG.append("connect")


def warm_cache():
    LOG.append("warm")


async def disconnect_db():
    LOG.append("disconnect")
```

Both versions were run with FastAPI 0.168 under `with TestClient(app)`: each logs `connect`, `warm`, then `disconnect` at shutdown. The "before" code raises 6 `on_event` deprecation warnings and the "after" code none.

## What it handles

- `name = FastAPI(...)` or `Starlette(...)`, imported directly, under an alias or as `fastapi.FastAPI`, at module level or inside a factory function. In a factory the lifespan is defined in the factory, just above the app.
- `@app.on_event("startup"|"shutdown")` on a function beside the app, including one function registered for both events. Decorators apply bottom-up, so the order follows that.
- `app.add_event_handler("startup"|"shutdown", fn)` where `fn` is a plain function in the module. FastAPI 0.168 no longer has `add_event_handler` on the app (only on `app.router`), so this code already fails there; the rewrite makes it run again.
- Shutdown handlers go in `finally`, because FastAPI ran them from the lifespan's `__aexit__`, which also runs when serving is cancelled. A startup handler that raises stops startup and skips shutdown, before and after.
- `lifespan=lifespan` is added to the constructor in its layout (one line, or one argument per line with a trailing comma). `asynccontextmanager` is added to an existing `from contextlib import ...` in sort order, or as a new import in the standard-library block; with `import contextlib` the decorator is `@contextlib.asynccontextmanager`.
- An app's handlers registered from another module of the project (`from app.main import app` then `@app.on_event(...)`) are found by a scan first, and that app is left whole.

## What it leaves for review

Each is listed under `leftForReview` in the workflow output with its line.

- Apps that already pass `lifespan=`, `on_startup=` or `on_shutdown=`, or unpack `*args` / `**kwargs` into the constructor.
- Registrations inside an `if`, loop, `try` or another function, or with an event that isn't the literal `"startup"` / `"shutdown"`.
- Handlers with other decorators (for example `@repeat_every`), and `add_event_handler` with an imported function, a lambda or a call, since whether the registered object is async can't be told.
- Apps registered on from another module, apps assigned more than once, `app.router.on_startup` / `lifespan_context` used directly, and modules that already use the name `lifespan`.
- `APIRouter.on_event` handlers. `include_router` passes them to the app: on FastAPI 0.112.2 and later they keep running after the app gets a lifespan (once, where FastAPI 0.115 and 0.168 ran them twice without one), but before 0.112.2 they stop running. Give the router its own `lifespan=` by hand.
- Converted apps that are mounted in another app (`api.mount("/admin", admin)`) are noted: Starlette doesn't run a mounted app's lifespan, and it didn't run its `on_event` handlers either.
- Handlers registered on an object the codemod can't trace to a `FastAPI()` call.

## What it doesn't touch

- Tests. `TestClient(app)` without `with` runs neither startup handlers nor a lifespan, before or after. Tests that assert the `on_event` `DeprecationWarning` (`pytest.warns(DeprecationWarning)`) fail after the rewrite and need that assertion removed.
- FastAPI's newer "lifespan dependencies" (`Depends(..., scope="lifespan")`), which its deprecation message also suggests. The codemod writes the `lifespan=` context manager.
- Libraries that register handlers for you (for example `register_tortoise`).

## Validation

FastAPI 0.165 and 0.168, dependencies from each project's `uv.lock` in a `/tmp` virtualenv.

| Project | Files changed | Rewritten | Left for review | Result |
| --- | --- | --- | --- | --- |
| fastapi/fastapi `a11076c`, `docs_src` | 3 | 2 startup, 1 shutdown | none | Event tutorial tests: 5 passed before. After, all 5 fail only on `pytest.warns(DeprecationWarning)` around the import; with those 3 lines removed, 5 passed with `-W error::DeprecationWarning`. The startup data is served and the shutdown handler writes `log.txt`. Second run: 0 files. (On `tests/`, 7 router and name-clash registrations are left for review and nothing is written.) |
| fastapi/sqlmodel `57cbdff` | 13 | 13 startup | none | `tests/test_tutorial/test_fastapi`: 19 passed before and after, each against a fresh in-memory SQLite database whose tables only the startup handler creates. `on_event` warnings: 14 before, 0 after. Ruff's import-sort and format checks pass on the changed files. Second run: 0 files. |

A mixed module (async and sync startup, one handler on both events, `add_event_handler`, an included router with its own handler) logs the app handlers in the same order before and after on FastAPI 0.110.3, 0.115 and 0.168; the router handler runs as described above. Every fixture's expected file parses under Python.

No existing converter was found: the Codemod registry has no FastAPI lifespan package, and ruff's FastAPI rules (FAST001 to FAST003) don't cover `on_event`.

## Development

```bash
pnpm install --ignore-workspace
pnpm test                    # workflow fixtures, then a second run on each expected tree
pnpm run check-types
npx codemod jssg test --callback -l python src/scripts/migrate.ts tests/fixtures
npx codemod workflow validate -w src/workflow.ts
CODEMOD_UPDATE_FIXTURES=1 pnpm test   # update expected files after a change, then review them
```

Each directory in `tests/fixtures` holds one rule, with `input`, `expected` and the `data.json` that `codemod jssg test` checks. `tests/project-fixtures` hold cases that need the whole project, such as handlers registered from another module, and only the workflow runs them.
