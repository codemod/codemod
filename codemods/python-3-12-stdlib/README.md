# python-3-12-stdlib

Replaces the standard-library APIs Python 3.12 deprecated or removed: `datetime.utcnow()` and `utcfromtimestamp()`, `distutils`, the old `unittest.TestCase` aliases and the `configparser` aliases. Each rewrite keeps the values the old code produced; anything without an exact replacement is left in place and listed in the workflow output.

It is a separate package from `python-3-12-typing` on purpose: that one changes annotations, which type checkers read, and this one changes runtime values. They can be run one after the other in either order.

```python
# before
from datetime import datetime, timedelta
from distutils.util import strtobool
from distutils.version import StrictVersion

from sqlalchemy import Column, DateTime


class Token(Base):
    created = Column(DateTime, default=datetime.utcnow)
    expiration = Column(DateTime)

    def expired(self) -> bool:
        return datetime.utcnow() >= self.expiration


DEBUG = bool(strtobool(os.environ.get("DEBUG", "false")))
NEEDS_UPGRADE = StrictVersion(installed) < StrictVersion(__version__)

# after (requires-python = ">=3.11")
from datetime import UTC, datetime, timedelta

from packaging.version import Version
from sqlalchemy import Column, DateTime


def strtobool(val):
    """Convert a string representation of truth to 1 or 0, as distutils.util.strtobool did."""
    ...


class Token(Base):
    created = Column(DateTime, default=lambda: datetime.now(UTC).replace(tzinfo=None))
    expiration = Column(DateTime)

    def expired(self) -> bool:
        return datetime.now(UTC).replace(tzinfo=None) >= self.expiration


DEBUG = bool(strtobool(os.environ.get("DEBUG", "false")))
NEEDS_UPGRADE = Version(installed) < Version(__version__)
```

## `utcnow()`: naive by default

`datetime.utcnow()` returns a naive datetime, and `datetime.now(UTC)` returns an aware one. Python refuses to compare or subtract the two, and a `DateTime` column without `timezone=True` stores naive values, so swapping one for the other breaks any code that mixes them. That is most code that used `utcnow()`: in CTFd, `datetime.now(UTC) >= token.expiration` raises `TypeError` because `expiration` comes back from the database naive.

So by default every call becomes `datetime.now(UTC).replace(tzinfo=None)`, which returns exactly what `utcnow()` did, without the deprecation warning. `utcfromtimestamp(ts)` becomes `datetime.fromtimestamp(ts, UTC).replace(tzinfo=None)`. The `.replace(tzinfo=None)` is left off only where the result can't differ:

- `datetime.utcnow().replace(tzinfo=timezone.utc)` and `pytz.utc.localize(datetime.utcnow())` already wanted an aware value, so they become `datetime.now(timezone.utc)` and `datetime.now(pytz.utc)`.
- `.date()`, `.time()`, `.year` through `.microsecond`, `.weekday()`, `.isocalendar()` and `.strftime()` with a format that has no `%z` or `%Z` read the same from either.
- `datetime.utcnow().timestamp()` becomes `datetime.now(UTC).timestamp()`. A naive datetime's `timestamp()` reads it as local time, so the old code was only right on machines set to UTC; the new one is right everywhere. These are listed under `changesBehaviour`.

Pass `--param utcnow=aware` to write `datetime.now(UTC)` everywhere instead, for code that has already moved its comparisons, arithmetic and columns to aware datetimes. Nothing checks that for you: run the tests.

`datetime.utcnow` used as a value (`default=datetime.utcnow` on a SQLAlchemy column, a callback, `clock = datetime.utcnow`) becomes a `lambda` that returns the same thing. The lambda looks `datetime` up each time it runs, so freezegun and `mock.patch` now reach it where the bound method kept the real clock. In CTFd, rows created inside `freeze_time` started getting the frozen date, and two rate-limit tests that relied on the real clock failed by one second. These are listed under `changesBehaviour` as `follows-patched-clock`. Three uses stay as they are and are listed:

- `class-attribute`: `now = datetime.utcnow` in a class body, where a lambda would become a method and receive `self`.
- `django-field-default`: `default=datetime.utcnow` in a file that imports Django, since `makemigrations` can't serialize a lambda. Use a module-level function, or `django.utils.timezone.now` with `USE_TZ`.
- `assigned`: `datetime.utcnow = ...`.

`UTC` is new in Python 3.11. For projects that support older versions it writes `timezone.utc`. It reads the supported versions the same way `python-3-12-typing` does (`requires-python`, `python_requires`, then the ruff, mypy and black settings), or takes `--param target-version=3.10`. The import is added to the existing `from datetime import ...`, or spelled `datetime.UTC` where the file imports the module. If the file already uses `UTC` and `timezone` for something else, the call is listed under `utc-name-taken`.

Tests that stub `utcnow` (`mock_datetime.utcnow.return_value = ...`) won't affect the new `now()` calls. They are listed as `stubbed-in-tests` so you can stub `now` instead. freezegun still freezes the rewritten calls; see `follows-patched-clock` above for the one place it now reaches further.

## distutils

Python 3.12 removed `distutils`. setuptools installs a copy that still answers `import distutils` where it is installed, so code can keep working by accident until it runs somewhere setuptools isn't (`SETUPTOOLS_USE_DISTUTILS=stdlib` shows what breaks).

| Old | New | When |
| --- | --- | --- |
| `distutils.util.strtobool` | the same function, added to the file | a top-level import |
| `distutils.spawn.find_executable(name, path)` | `shutil.which(name, path=path)` | every use is a call |
| `distutils.dir_util.copy_tree(src, dst)` | `shutil.copytree(src, dst, dirs_exist_ok=True)` | Python 3.8+, two arguments, return value unused |
| `distutils.dir_util.mkpath(path)` | `os.makedirs(path, exist_ok=True)` | return value unused |
| `distutils.sysconfig.get_python_lib()` / `get_python_inc()` | `sysconfig.get_paths()["purelib"]` (`platlib`, `include`, `platinclude`) | no arguments but `plat_specific` |
| `distutils.sysconfig.get_config_var(s)`, `distutils.util.get_platform` | the same names in `sysconfig` | always |
| `distutils.version.StrictVersion` | `packaging.version.Version` | every use is `StrictVersion(a) < StrictVersion(b)` |
| `distutils.core.setup`, `Extension`, `Command`, `distutils.cmd.Command` | `setuptools` | always |
| `distutils.command.build_py` and other commands setuptools ships | `setuptools.command.*` | build, build_clib, build_ext, build_py, develop, egg_info, install_lib, install_scripts, sdist |

`StrictVersion` only moves for comparisons: `Version` accepts every string `StrictVersion` does and orders them the same, but prints `1.0.0` where `StrictVersion` printed `1.0` and has no `.version` tuple. `packaging` then becomes a dependency, listed under `needsDependency`.

These stay and are listed under `leftForReview`:

- `LooseVersion` (`different-ordering`): it accepts any string and sorts `1.0rc1` after `1.0`; `packaging.version.Version` does neither, so each use needs a decision.
- setuptools' `install`, `build_scripts` and `install_data` commands, which behave differently from distutils', and everything else in distutils with no standard-library twin: `distutils.log`, `convert_path`, `change_root`, `distutils.errors` (`no-direct-replacement`).
- Uses the table doesn't cover: `copy_tree` whose return value is read (`return-value-used`), extra options (`unexpected-arguments`), a function passed around (`used-as-value`), names imported but not used in the file, which are most likely re-exported (`not-used-here`), and `import distutils.util` (`module-import`).

## Other removals

- `self.assertEquals`, `assertNotEquals`, `assertAlmostEquals`, `assert_`, `failUnless`, `failIf`, `assertRegexpMatches`, `assertRaisesRegexp` and the rest of the `TestCase` aliases become their current names. A class that defines a method with the old name keeps it. `assertDictContainsSubset` has no replacement and is listed.
- `parser.readfp(f, filename=x)` becomes `parser.read_file(f, source=x)`, and `configparser.SafeConfigParser` becomes `ConfigParser`, in files that import `configparser`. `from configparser import SafeConfigParser` is listed.
- Imports of `imp`, `asyncore`, `asynchat` and `smtpd`, and `ssl.wrap_socket`, are listed as `removed-in-3.12`.

## What it doesn't touch

- `datetime.utcnow` inside libraries that build their own datetime classes (freezegun's `FakeDatetime.utcnow`), `arrow.utcnow()` and `pendulum`: only the `datetime` class from the standard library is matched.
- `time.gmtime()`, `calendar.timegm()` and other UTC helpers that aren't deprecated.
- The rest of the 3.12 and 3.13 removals (`locale.getdefaultlocale`, `unittest.makeSuite`, `pkgutil.find_loader`, `typing.io`).

`node_modules`, virtualenvs, `.tox`, `site-packages`, `build` and `dist` are skipped. Running it twice changes nothing.

## Workflow output

```json
{
  "files": 25,
  "versions": { ".": "3.11 (pyproject.toml requires-python)" },
  "utcnow": "naive",
  "rewritten": {
    "distutils.version.StrictVersion": 2,
    "datetime.utcnow()": 48,
    "distutils.util.strtobool": 1,
    "datetime.utcnow": 11,
    "datetime.utcfromtimestamp()": 10
  },
  "changesBehaviour": { "datetime.utcnow: follows-patched-clock": 11 },
  "leftForReview": {},
  "needsDependency": ["packaging"]
}
```

## Development

```bash
pnpm install --ignore-workspace
pnpm test
pnpm run check-types
pnpm run validate
codemod jssg test --callback -l python src/scripts/stdlib.ts tests/fixtures
```

`tests/fixtures` hold one rule each and also run through `codemod jssg test`; `tests/project-fixtures` need a project config or a parameter, so only the workflow runs them.
