# setup-py-to-pyproject

Moves a setuptools project's metadata from `setup.py` (and `setup.cfg`) into `pyproject.toml` as PEP 621 `[project]` metadata, with `[tool.setuptools]` tables for the packaging options and a `[build-system]` that uses setuptools. It evaluates `setup()` keywords statically, without running `setup.py`. What can't move stays in a minimal `setup.py` (and is listed as `dynamic`), and `setup.py` is deleted when nothing is left.

```python
# before: setup.py
import os
import sys
from codecs import open

from setuptools import setup
from setuptools.command.test import test as TestCommand

here = os.path.abspath(os.path.dirname(__file__))

# The README, for PyPI.
with open(os.path.join(here, "README.md"), "r", "utf-8") as f:
    readme = f.read()


class PyTest(TestCommand):
    def run_tests(self):
        sys.exit(0)


setup(
    name="tidy",
    version="1.2.0",
    long_description=readme,
    long_description_content_type="text/markdown",
    packages=["tidy"],
    cmdclass={"test": PyTest},
)
```

```python
# after: setup.py
import sys

from setuptools import setup
from setuptools.command.test import test as TestCommand


class PyTest(TestCommand):
    def run_tests(self):
        sys.exit(0)


setup(
    cmdclass={"test": PyTest},
)
```

```toml
# after: pyproject.toml
[build-system]
requires = ["setuptools>=61.0"]
build-backend = "setuptools.build_meta"

[project]
name = "tidy"
version = "1.2.0"
readme = "README.md"

[tool.setuptools]
packages = ["tidy"]
include-package-data = false
```

## What it handles

- `setup()` at the top level of `setup.py`, under `if __name__ == "__main__":`, or as the only statement of a function such as `def main():` that the file calls.
- Values it can read without running code: strings, numbers, lists, dicts, names assigned once at the top level, `+` of strings and lists, helper functions that return `open(...).read()`, `os.path.join`/`dirname`/`abspath` of `__file__`, `pathlib.Path`, `open`/`io.open`/`codecs.open`, and `.read()`, `.decode()`, `.strip()`, `.splitlines()`.
- `name`, `description`, `python_requires` (as `requires-python`), `classifiers` and `keywords` (a string is split on commas, or else on spaces).
- `version`: a literal stays a literal. A version read from the package (`exec(f.read(), about)` then `about["__version__"]`, `from pkg import __version__`, or a regex over `pkg/__init__.py` that has a literal `__version__`) becomes `dynamic = ["version"]` with `[tool.setuptools.dynamic] version = { attr = ... }`, mapped through `package_dir`, so the version keeps one place to bump. A `VERSION` file becomes `{ file = ... }`.
- `long_description` read from one file becomes `readme = "README.md"` (or a table with the content type when the extension doesn't imply it). Several files joined become a dynamic readme; inline text becomes `{ text = ..., content-type = ... }`.
- `author`/`author_email` and `maintainer`/`maintainer_email` become `authors` and `maintainers` tables; comma-separated names and emails are paired.
- `license`: an SPDX identifier, or a common spelling of one ("MIT License", "Apache 2.0"), becomes an SPDX `license` string when the project needs Python 3.9 or newer, and the `License ::` classifiers are removed, because setuptools 77 refuses them next to an SPDX license. `[build-system]` then asks for `setuptools>=77.0`. Otherwise it becomes `license = { text = ... }`. `license_file(s)` becomes `license-files`.
- `url` (as `Homepage`), `download_url` (as `Download`) and `project_urls` become `[project.urls]`.
- `install_requires` becomes `dependencies`. A requirements file read in `setup.py` becomes a dynamic `dependencies = { file = ... }` when it holds only requirements (no `-r`, `-e` or other pip options).
- `extras_require` becomes `[project.optional-dependencies]`. Keys with environment markers (`':python_version < "3.11"'`, `'yaml:sys_platform == "win32"'`) become requirements with the marker, in `dependencies` or in the named extra.
- `entry_points` (as a dict or as INI text): `console_scripts` become `[project.scripts]`, `gui_scripts` become `[project.gui-scripts]`, and other groups become `[project.entry-points."group"]`.
- `packages` lists, and `find_packages()`/`find_namespace_packages()` as `[tool.setuptools.packages.find]` (with `namespaces = false` for `find_packages`, which skips directories without `__init__.py`). Also `package_dir`, `package_data` and `exclude_package_data` (the `""` key becomes `"*"`), `py_modules` and `platforms`.
- `include_package_data` is always written: `pyproject.toml` turns it on by default, so a project that didn't set it gets `include-package-data = false`.
- `zip_safe` is removed; setuptools no longer builds eggs.
- `setup.cfg`: `[metadata]`, `[options]`, `[options.extras_require]`, `[options.entry_points]`, `[options.package_data]`, `[options.exclude_package_data]` and `[options.packages.find]`, including `file:`, `attr:`, `find:` and `find_namespace:`. Moved keys are removed, emptied sections go, and the file is deleted when nothing is left. Other sections (`[flake8]`, `[bdist_wheel]`, `[tool:pytest]`) stay. Where `setup.py` and `setup.cfg` both give a keyword, the `setup.py` value wins, as it does in setuptools.
- An existing `pyproject.toml` keeps its tool sections; the new tables go after `[build-system]`, whose `setuptools` requirement is raised to the version the new tables need.
- In `setup.py`, the top-level assignments, `with` blocks, helper functions and imports that only fed keywords that moved are removed, with the comment lines above them.

Running it twice changes nothing: a `setup.py` without `name` next to a `pyproject.toml` with `[project]` is skipped.

## What it leaves for review

These are listed under `leftForReview` in the workflow output, with a reason:

- Keywords setuptools only takes from `setup.py`: `cmdclass` (`custom-commands`), `ext_modules`, `libraries`, `distclass`, `options`, `setup_requires`, `tests_require`, `test_suite`, `dependency_links`, `namespace_packages`, `data_files`, `scripts`, `use_scm_version` and the old distutils `provides`/`requires`/`obsoletes`. They stay in the `setup.py` shim. `setup_requires` should become `[build-system] requires`, and a `cmdclass` command built on `setuptools.command.test` needs setuptools older than 72 to build at all.
- Keywords whose value is computed (`not-static`): list comprehensions, values changed after assignment (`requires.append(...)` under an `if`), names assigned under `if`/`try`, and calls it doesn't know. They stay in `setup.py` and the field is listed in `dynamic`.
- `license-as-text`: the license isn't an SPDX identifier, or the project still supports Python older than 3.9, which setuptools 77 doesn't run on. setuptools 84 warns that license tables are deprecated (removal planned for 18 February 2027), so switch to an SPDX string when you drop old Pythons.
- `no-version (set to 0.0.0)`: `setup()` gave no version, which setuptools also builds as 0.0.0.
- `setup.py: other-code-kept`: code that does something besides feeding `setup()` (a Python version check, a `publish` shortcut). The shim keeps it.
- Unknown `setup.cfg` keys in `[metadata]`/`[options]` are kept there.
- Files left alone, with the reason: `setup()` inside a function with parameters or other code (`setup-call-not-top-level`), positional or `**kwargs` arguments, a name that isn't static, a `pyproject.toml` that already has `[project]` or `[tool.setuptools]`, another build backend, or a `setuptools` requirement pinned with `<`, `==`, `!=` or `~=`.

## What it doesn't touch

- Projects with only a `setup.cfg` and no `setup.py`, and `setup.py` files under `node_modules`, `.venv`, `venv`, `.tox`, `site-packages`, `build` and `dist`.
- `MANIFEST.in`, `tox.ini`, CI files and docs that run `python setup.py ...`.
- Comments inside `setup()` next to keywords that moved.
- Formatting changes in the built metadata that come with PEP 621 itself: `Author: A` and `Author-email: a@x` become `Author-email: A <a@x>`, `Home-page` becomes `Project-URL: Homepage, ...`, `Requires-Python` is normalized, and `Description-Content-Type` is written. A dynamic readme from several files is joined with one newline, so the description can differ in blank lines.

Existing tools: the setuptools guide [Configuring setuptools using pyproject.toml files](https://setuptools.pypa.io/en/latest/userguide/pyproject_config.html) describes the target by hand. `ini2toml` converts `setup.cfg` only. `hatch new --init` and `pdm import -f setuppy setup.py` run `setup.py` and switch the project to their own build backends. The Codemod registry had no pyproject migration. On flask 1.1.4 and requests 2.31.0, `pdm import` (2.29.8) wrote the same `[project]` fields with the version as a literal, sorted lists, and `pdm-backend` as the backend; it didn't keep `package_dir`, `packages`, `package_data`, `include_package_data` or `license_file`, didn't change `setup.py`, and dropped `cmdclass` without a note. This codemod keeps setuptools as the backend, keeps one source for a version read from the package, and reports what stays in `setup.py`.

## Validation

Run on three real projects still on `setup.py`. Each was built with `python -m build` (sdist and wheel) before and after, and the wheels' `METADATA`, entry points and file lists were compared:

| Project | Files changed | Rewritten | Left for review | Wheel files | `METADATA` |
| --- | --- | --- | --- | --- | --- |
| flask 1.1.4 (`1ca199f`), with `examples/tutorial` and `examples/javascript` | 9 (3 `setup.py` deleted, 3 `pyproject.toml` created, 3 `setup.cfg` trimmed) | 46 | 3 (licenses kept as text) | 20 = 20; examples 12 = 12, 6 = 6 | Same name, version, requires-dist, extras, classifiers, entry points and description |
| requests 2.31.0 (`147c851`) | 3 (`setup.py` shim, `pyproject.toml` merged, `setup.cfg` trimmed) | 17 | 6 (`cmdclass`, `tests_require`, the version-check and `publish` code, license as text, 2 unknown `setup.cfg` keys) | 18 = 18 | Same, apart from the PEP 621 formatting changes above |
| pluggy 0.13.1 (`b1b07a3`), with `docs/examples/eggsample` and `eggsample-spam` | 7 (`setup.py` shim with `def main()`, `pyproject.toml` merged, `setup.cfg` trimmed, 2 example `setup.py` replaced by `pyproject.toml`) | 25 | 6 (computed `classifiers`, `use_scm_version`, `setup_requires`, license as text, 2 examples without a version) | 6 = 6; examples 4 = 4, 1 = 1 | Same; the dynamic readme has one blank line fewer between `README.rst` and `CHANGELOG.rst` |

- flask and pluggy built with setuptools 84.2.1 in isolated builds (pluggy with `SETUPTOOLS_SCM_PRETEND_VERSION=0.13.1`, since the edits make the checkout dirty). requests imports `setuptools.command.test`, removed in setuptools 72, so both of its builds used setuptools 71.1.0 with `--no-isolation`; its shim still needs that until `cmdclass` goes.
- The sdists differ only by the moved files, and by `requests.egg-info/not-zip-safe` now that `zip_safe` is gone.
- simplejson 3.19.3 (`6932004`) calls `setup(**kw)` inside `run_setup(with_binary)`; it was left unchanged and reported as `setup-call-not-top-level`.
- A second run on every converted project changed no files. Every `pyproject.toml` written parses with `tomllib`, and every changed `setup.py` parses with `ast`.
- The projects' test suites were not run, because that needs installing the dependencies they list.

## Development

```bash
pnpm install --ignore-workspace
pnpm test          # fixtures, plus a second run on each expected output
pnpm check-types
pnpm validate
npx codemod jssg test --callback -l python src/scripts/migrate.ts tests/fixtures/callback
```

`tests/fixtures/workflow` run the whole workflow. `tests/fixtures/callback` run the callback alone; a callback test keeps only edits to the file under test, so it holds the cases that leave `setup.py`, `setup.cfg` and `pyproject.toml` alone.

## License

MIT
