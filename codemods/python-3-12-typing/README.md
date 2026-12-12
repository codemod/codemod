# python-3-12-typing

Moves Python typing annotations to the modern syntax: `typing.List`, `Dict`, `Tuple` and friends become the builtins (PEP 585), the abstract types come from `collections.abc`, and `Optional[X]` and `Union[X, Y]` become `X | None` and `X | Y` (PEP 604). It reads the Python versions each project supports and only writes syntax those versions can run. Typing imports that are no longer used are removed. Anything it can't change safely is left in place and listed in the workflow output.

```python
# before
import typing as t
from typing import Callable, Dict, List, Optional, Union


class Store:
    def __init__(self, loader: Callable[[str], Optional[bytes]]) -> None:
        self.loader = loader
        self.cache: Dict[str, List[bytes]] = {}

    def get(self, key: str, default: Union[bytes, str, None] = None) -> Optional[bytes]:
        return self.loader(key)

    def keys(self) -> t.Iterator[str]:
        return iter(self.cache)

    def parent(self) -> Optional["Store"]:
        return None

# after (requires-python = ">=3.12")
from collections.abc import Callable, Iterator


class Store:
    def __init__(self, loader: Callable[[str], bytes | None]) -> None:
        self.loader = loader
        self.cache: dict[str, list[bytes]] = {}

    def get(self, key: str, default: bytes | str | None = None) -> bytes | None:
        return self.loader(key)

    def keys(self) -> Iterator[str]:
        return iter(self.cache)

    def parent(self) -> "Store | None":
        return None
```

## What it handles

- Builtins: `List`, `Dict`, `Set`, `FrozenSet`, `Tuple` and `Type` become `list`, `dict`, `set`, `frozenset`, `tuple` and `type`. `Text` becomes `str`.
- `collections`: `Deque`, `DefaultDict`, `OrderedDict`, `Counter` and `ChainMap`.
- `collections.abc`: `Callable`, `Iterable`, `Iterator`, `Generator`, `Mapping`, `MutableMapping`, `Sequence`, `MutableSequence`, `Awaitable`, `Coroutine`, the `Async*` types, `Collection`, `Container`, `Reversible`, `MutableSet`, the views, `Hashable` and `Sized`. The import is added in sorted place next to the other standard-library imports, or merged into an existing `from collections.abc import ...`.
- `Optional[X]` becomes `X | None`, and `Union[...]` becomes `A | B`. Nested unions are flattened, duplicates are dropped, `None` is not added twice, and parentheses are added where a union is used in an expression (`(int | str).__args__`).
- Forward references: `Optional["Node"]` becomes `"Node | None"`, so the annotation stays a string where it was one.
- All the ways of naming them: `from typing import List`, `from typing import List as L`, `typing.List` and `import typing as t` with `t.List`.
- Imports: typing names that are no longer used are dropped, and a multi-line import is rebuilt in the same shape. `import typing` goes when nothing uses it. A comment on a removed import's line (`# noqa: I001`) goes with it. An `if TYPE_CHECKING:` block that held only those imports goes too. A name that still appears in a string annotation keeps its import. `from __future__ import annotations` is kept.

### Which Python versions it writes for

The first step reads each project's supported versions from, in order: `requires-python` in `pyproject.toml`, Poetry's `python` dependency, `python_requires` in `setup.cfg` or `setup.py`, then the ruff `target-version`, mypy `python_version` and black `target-version` settings (including `ruff.toml` and `mypy.ini`). Each file uses the nearest project above it, so a monorepo with an old package keeps that package's rules. With no config it assumes 3.12. Pass `--param target-version=3.12` to override.

Builtin and `collections` generics can be subscripted at runtime from 3.9, `collections.abc.Callable` from 3.10 (the same line ruff's UP035 draws), and `X | Y` from 3.10. Below those versions it only rewrites annotations that are never evaluated: everything in a file with `from __future__ import annotations`, and `type` statements. Module-level aliases (`Vector = List[float]`), default values, `cast()` and other runtime expressions keep the old syntax until the project supports the new one. Uses held back this way are counted under `needsNewerPython` by version, so you can see what a version bump would unlock.

In files that import a library that reads annotations at runtime (Pydantic, FastAPI, attrs, SQLAlchemy, typer and similar), and in `@x.register` functions (`singledispatch`), annotations are treated as evaluated even with the future import.

`node_modules`, virtualenvs, `.tox`, `site-packages`, `build` and `dist` are skipped. Running it twice changes nothing.

## What it leaves for review

These stay as they are and are listed under `leftForReview` in the workflow output, with the line:

- `base-class`: `class Foo(List[int])` and other typing generics used as base classes, where the builtin or `collections.abc` base changes how the class can be subscripted and what it inherits.
- `compared-at-runtime`: `x is List` or `origin == Union`, where the object identity matters.
- `read-at-runtime`: an annotation a runtime typing library reads, on a Python version that can't evaluate the new syntax.
- `string-operand`: a union with a string member that isn't a plain name, such as `Union[str, "os.PathLike[str]"]`, and string unions outside annotations (`Link = Optional["Node"]`), where joining them would change what the code evaluates.
- `unusual-operand`, `unexpected-arguments`, `comment-inside`: union members that are expressions it doesn't recognise, `Optional` with more than one argument, and unions with comments inside.
- `<name>-shadowed`: the new name is rebound in scope (a parameter called `list`, a local `Callable` from somewhere else).
- `star-import`: `from typing import *`. The file is not changed.

## What it doesn't touch

- Annotations that are already strings (`"Optional[int]"`). Removing the quotes is ruff's UP037.
- `typing_extensions` imports, `AbstractSet`, `ContextManager`, `Pattern` and `Match`, `NamedTuple`, `TypedDict`, `Literal`, `Any` and the other names with no builtin form.
- Re-exports: a module that imports `List` so others can import it from there will lose that name if nothing in the module uses it.
- `.pyi` stub files are handled like `.py` files, so on projects below 3.10 their module-level aliases are held back even though stubs are never run.
- Dependencies and the project's minimum version. Raising `requires-python` is up to you.

Ruff (`UP006`, `UP007`, `UP035`, `UP037`) and `pyupgrade --py310-plus` make the same kind of change. This codemod adds the per-project version reading and the runtime checks above. It hasn't been compared side by side with either.

## Validation

Run on two real projects, both written in Python 3.7-style typing:

| Project | Files changed | Rewritten | Left for review | Result |
| --- | --- | --- | --- | --- |
| click 8.1.7, as-is (supports 3.7) | 0 | none (about 750 uses counted under `needsNewerPython`) | none | No changes, as expected for a 3.7 project with no postponed annotations. |
| click 8.1.7, `--param target-version=3.12` | 15 | 752: 369 `Optional`, 79 `List`, 68 `Callable`, 48 `Union`, 34 `Tuple`, 32 `Sequence`, 30 `Type`, 26 `Dict`, and others | 1 `string-operand` | Every changed file parses under 3.12. pytest: 588 passed, 1 failed, against 589 before. The failure is `test_light_imports`, whose allowlist of imported modules doesn't include `collections.abc`. mypy `--python-version 3.12`: the same single pre-existing error as before. |
| rich 13.7.1, as-is (supports 3.7) | 5 | 19, only in files with `from __future__ import annotations` | 1 `base-class` | pytest: 802 passed, 24 skipped, as before. mypy: clean, as before. |
| rich 13.7.1, `--param target-version=3.12` | 77 | 1132: 546 `Optional`, 177 `List`, 107 `Union`, 85 `Tuple`, 53 `Iterable`, 51 `Type`, 41 `Dict`, and others | 1 `base-class`, 6 `string-operand` | Every changed file parses under 3.12. pytest: 802 passed, 24 skipped, as before. mypy `--python-version 3.12` with the project's pinned mypy 0.971: 2 errors on aliases like `int \| tuple[int, int]` in `rich/padding.py` and `rich/segment.py`. The same line in a one-line file gives the same error, so it is that old mypy's handling of `tuple[...] \| ...` aliases. |

A second run on each project changed no files.

## Development

```bash
pnpm install --ignore-workspace
pnpm test          # fixtures, project fixtures with their own Python versions, plus a second run on each expected output
pnpm check-types
pnpm validate
npx codemod jssg test --callback -l python src/scripts/modernize.ts tests/fixtures
```

`tests/fixtures` are single-file cases for the rewrite script, which assume Python 3.12. `tests/project-fixtures` run the whole workflow on small projects, to check that each project's Python version is read and respected.

## License

MIT
