# celery-4-to-5

Moves Celery 4 code to Celery 5. It replaces the `celery.task` imports that Celery 5 removed with `shared_task`, `Task` and the canvas names from `celery`. It renames the old upper-case settings to the lower-case names from Celery's own mapping table, in config modules, Django settings loaded with `namespace="CELERY"`, and `app.conf`. It also moves `-A` and the other global options in front of the sub-command in Procfiles, scripts, Dockerfiles, compose files and the like. Anything it can't move exactly, such as `periodic_task`, is listed under `leftForReview` in the workflow output.

Celery 5 still reads the old setting names, with a deprecation warning when a worker starts, and Celery 6 drops them. Celery refuses a configuration that mixes old and new names (`ImproperlyConfigured`), so a config module is renamed whole or not at all.

```python
# before
# celeryconfig.py
BROKER_URL = "memory://"
CELERY_RESULT_BACKEND = "cache+memory://"
CELERY_TASK_SERIALIZER = "json"
CELERY_ACCEPT_CONTENT = ["json"]
CELERYD_PREFETCH_MULTIPLIER = 1
CELERY_ALWAYS_EAGER = True
CELERYBEAT_SCHEDULE = {
    "cleanup": {"task": "proj.tasks.cleanup", "schedule": 3600.0},
}

# proj/app.py
from celery import Celery

app = Celery("proj")
app.config_from_object("celeryconfig")
app.conf.update(CELERY_TIMEZONE="UTC", CELERYD_CONCURRENCY=2)

# proj/tasks.py
from celery.task import task, group

from proj.app import app


@task(name="proj.tasks.add")
def add(x, y):
    return x + y


@task(name="proj.tasks.cleanup")
def cleanup():
    return "cleaned"


def fan_out():
    return group(add.s(i, i) for i in range(3))

# Procfile
worker: celery worker -A proj.app -l info
beat: celery beat -A proj.app

# after
# celeryconfig.py
broker_url = "memory://"
result_backend = "cache+memory://"
task_serializer = "json"
accept_content = ["json"]
worker_prefetch_multiplier = 1
task_always_eager = True
beat_schedule = {
    "cleanup": {"task": "proj.tasks.cleanup", "schedule": 3600.0},
}

# proj/app.py
from celery import Celery

app = Celery("proj")
app.config_from_object("celeryconfig")
app.conf.update(timezone="UTC", worker_concurrency=2)

# proj/tasks.py
from celery import group, shared_task

from proj.app import app


@shared_task(name="proj.tasks.add")
def add(x, y):
    return x + y


@shared_task(name="proj.tasks.cleanup")
def cleanup():
    return "cleaned"


def fan_out():
    return group(add.s(i, i) for i in range(3))

# Procfile
worker: celery -A proj.app worker -l info
beat: celery -A proj.app beat
```

The "before" project was run on Celery 4.4.7 and the "after" project on Celery 5.7.0. Both register the same two tasks, return `"cleaned"` and `[0, 2, 4]` from the eager calls, and give the same values for all nine settings. Celery 5.7 lists no deprecated settings for the "after" project and accepts `celery -A proj.app worker`. The "before" code doesn't import on 5.7 (`No module named 'celery.task'`), and its Procfile line fails with `No such option '-A'`.

## What it handles

- **Task imports**: `from celery.task import task` and `from celery.decorators import task` → `from celery import shared_task`; `Task`, `group`, `chord`, `subtask` and `current` → `Task`, `group`, `chord`, `signature` and `current_task` from `celery`. Uses are renamed. When the new name is already taken in the file, the import gets an alias (`shared_task as task`), and an import inside a function, `if` or `try` always keeps its local name that way.
- `from celery import task` used only as `@task`, `@task(...)` or `task(fn, ...)`, which called the `celery.task` module in Celery 4, → `shared_task`. `@celery.task` after `import celery` → `@celery.shared_task`.
- **Setting names** from Celery 5's `_TO_NEW_KEY` table (207 names; the 4.4.7 table is a subset with the same targets):
  - In a config module, the module named by `app.config_from_object("pkg.module")` or `config_from_object(module)` after importing it, or a file called `celeryconfig.py`: `CELERYD_CONCURRENCY = 4` → `worker_concurrency = 4`. Other uses of those names in the module are renamed with them.
  - In Django settings loaded with `config_from_object("django.conf:settings", namespace="CELERY")`: old names become the prefixed new name (`BROKER_URL` → `CELERY_BROKER_URL`, `CELERYD_CONCURRENCY` → `CELERY_WORKER_CONCURRENCY`). The settings module comes from `os.environ.setdefault("DJANGO_SETTINGS_MODULE", ...)` in the same file, and a settings package or `from .base import *` is renamed together. Reads of the renamed names elsewhere follow: `settings.X`, `getattr(settings, "X")` and `override_settings(X=...)`. Names of other libraries that share the prefix, such as `DATABASE_*` or `S3_*`, are left alone.
  - In `app.conf.update(X=...)`, `app.conf.update({"X": ...})`, `app.conf.X = ...`, `app.conf["X"]`, `app.conf.get("X")` and `app.conf.setdefault("X", ...)`.
- **Command lines**: `celery worker -A proj` → `celery -A proj worker`, for every sub-command, with `-A/--app`, `-b/--broker`, `--result-backend`, `--loader`, `--config`, `--workdir`, `-q/--quiet`, `-C/--no-color` and `--skip-checks`, which Celery 5 accepts only before the sub-command. Continuation lines and the `["celery", "worker", "-A", "proj"]` form of Dockerfiles and compose files are handled. `celery multi` keeps its own option order. It looks at `Procfile*`, `*.sh`, `Dockerfile*`, `*.yml`, `*.yaml`, `Makefile`, `*.mk`, `*.conf`, `*.ini` and `*.service`.
- Imports are rebuilt in place, keeping an alphabetical list alphabetical.

Running it twice changes nothing. `node_modules`, virtualenvs, `site-packages`, `build` and `dist` are skipped.

## What it leaves for review

Listed under `leftForReview`, with the reason, and left as they are:

- `periodic_task` and `PeriodicTask` (`use-beat-schedule`): move the schedule into `beat_schedule`.
- A subclass of the old `celery.task.Task`, which Celery 4 registered as a task by itself and Celery 5's `Task` does not (`subclass-was-auto-registered`). `BaseTask`, `discard_all`, `backend_cleanup` and other names Celery 5 doesn't have.
- `get_logger`, `establish_connection`, `get_publisher` and `get_consumer` called on an old-style task.
- `celery.task` or `celery.decorators` imported as a module, or `task.current` and similar attribute uses.
- `celery.utils.encoding`, which Celery 5 removed: its names are in `kombu.utils.encoding`.
- `.subtask(...)`, which still works in Celery 5 as an alias of `.signature(...)`.
- `CELERY_RESULT_BACKEND = "amqp"` and `Celery(backend="amqp")`: the amqp result backend was removed in 5.0; `rpc://` is the closest replacement.
- **A whole config module** when any name in it can't be mapped: a Celery-looking name that isn't in the table (`CELERY_CHORD_PROPAGATES`), a name Celery 5 removed (`CELERY_RIAK_BACKEND_SETTINGS`, `CELERY_QUEUE_HA_POLICY`), a new name already set, or a name another module imports. Renaming only part of it would mix old and new names, which Celery refuses. The same goes for an `app.conf` call with such a name.
- `config_from_object` that it can't follow: Django settings without `namespace="CELERY"` (their names must stay upper case and old, so rename them by hand to the prefixed form and add the namespace), another namespace, a namespace that isn't a string, an object instead of a module path, a Django settings module it can't find, or a module loaded in two ways. Old names in a module no `config_from_object` points to are reported too.

## What it doesn't touch

- Other 5.x changes: sub-command options that were renamed or dropped, `celery multi`, and behaviour changes in the worker and result backends.
- Settings held in class attributes (django-configurations) or built in functions: only module-level assignments are renamed.
- The old names under `namespace="CELERY"` whose new prefixed name is the same text (`CELERY_RESULT_BACKEND`, `CELERY_ACCEPT_CONTENT`, `CELERY_TASK_SERIALIZER`, `CELERY_IMPORTS` and a few others). They are already right, but Celery 5.7 still lists them as deprecated when a worker starts. No rename can fix that.

## Validation

Run on three open-source Celery 4 projects at a release tag, each with a second run on the result. None of their test suites run offline (they need PostgreSQL, Python 2 or network services), so each config was checked instead: the module-level settings were evaluated before and after and loaded into Celery 5.7.0 with the project's namespace, comparing every `app.conf` value and the deprecated settings Celery reports.

| Project | Files changed | Rewritten | Left for review | Result |
| --- | --- | --- | --- | --- |
| WikiWatershed/model-my-watershed 1.24.0 `bd56525` (Django, `namespace="CELERY"`, settings package) | 1 | 1 `CELERY_CREATE_MISSING_QUEUES` → `CELERY_TASK_CREATE_MISSING_QUEUES` | First run: the settings module whole, for `CELERY_CHORD_PROPAGATES` | One line changed by hand (removed `CELERY_CHORD_PROPAGATES`, which Celery 4 already ignored), then rerun. Same `app.conf` values before and after. Deprecated settings: 6 before, 5 after, all five the same-text names above. Second run: 0 files. |
| pulp/pulp 2.21.5 `8a8eab9` (plain app, `conf.update` calls) | 26 | 81: 68 `celery.task` → `shared_task` (decorators and `task(fn, base=Task)` calls), 11 settings in `conf.update` and `app.conf.CELERYBEAT_SCHEDULE` reads, 2 systemd units with `-A` after the sub-command | 2 `celery.task` used as a module (`task.current`, and an import shadowed by a local `task`) | Same `app.conf` values before and after. Deprecated settings: 7 before, none after, and no warnings. Second run: 0 files, the same 2 reports. |
| readthedocs/readthedocs.org 3.4.0 `3340364` (Django without a namespace, settings in class attributes) | 1 | 1 `celery worker -A` in `supervisord.conf` | 1 `config_from_object` without `namespace="CELERY"` | Settings left as they are, as they must stay upper case. Second run: 0 files, the same report. |

The fixtures' expected files all parse under Python. No public Celery 4 project with a plain `celeryconfig.py` of old names turned up, so that case is covered by the fixtures and the example above.

### Compared with `celery upgrade settings`

Celery 5.7's own `celery upgrade settings FILE [--django]` was run on the same settings files. Where both rename, the results match: Model My Watershed's `base.py` and the example's `celeryconfig.py` come out the same. The differences:

- It replaces text, so it also renames words in docstrings and comments, and a module-level variable that only shares a setting's name (pulp's `CELERYBEAT_SCHEDULE`). It writes a `.orig` backup beside each file.
- It renames the names it knows and leaves the rest. Model My Watershed kept `CELERY_CHORD_PROPAGATES` silently; this codemod reports the module instead, because a name it can't map is either dead or needs a decision.
- It works on one file you name. It doesn't find config modules, follow `config_from_object`, a settings package or `from .base import *`, or check the namespace, and it doesn't rename `settings.X` reads, `override_settings` or `app.conf` uses elsewhere.
- It doesn't touch task imports or command lines.

## Development

```bash
pnpm install --ignore-workspace
pnpm test                    # workflow fixtures, then a second run on each expected tree
pnpm run check-types
npx codemod jssg test --callback -l python src/scripts/migrate.ts tests/fixtures
npx codemod workflow validate -w src/workflow.ts
CODEMOD_UPDATE_FIXTURES=1 pnpm test   # update expected files after a change, then review them
```

Each directory in `tests/fixtures` holds one rule, with `input`, `expected` and the `data.json` that `codemod jssg test` checks. `tests/project-fixtures` hold cases that need the whole project, such as a Django settings package or command lines in a Procfile, and only the workflow runs them. `src/scripts/settings-table.ts` is Celery 5.7.0's `_TO_NEW_KEY` table.
