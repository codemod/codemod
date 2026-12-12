# sqlalchemy-declarative-base

Moves SQLAlchemy models to the 2.0 declarative style: `Base = declarative_base()` becomes `class Base(DeclarativeBase)`, and simple `Column` attributes on mapped classes become `Mapped[...]` annotations with `mapped_column()`. The SQL that each table creates stays the same. Everything it can't convert exactly is left as it is and listed in the workflow output, because SQLAlchemy 2.0 still maps un-annotated `Column`s and `relationship()`s on a `DeclarativeBase` class.

```python
# before
import enum

from sqlalchemy import Column, DateTime, Enum, ForeignKey, Integer, MetaData, Numeric, String, func
from sqlalchemy.ext.declarative import declarative_base
from sqlalchemy.orm import relationship

Base = declarative_base(metadata=MetaData(schema="shop"))


class Status(enum.Enum):
    OPEN = "open"
    PAID = "paid"


class Customer(Base):
    __tablename__ = "customers"

    id = Column(Integer, primary_key=True)
    email = Column(String(255), nullable=False, unique=True)
    name = Column(String)
    orders = relationship("Order", back_populates="customer")


class Order(Base):
    __tablename__ = "orders"

    id = Column(Integer, primary_key=True)
    customer_id = Column(ForeignKey("shop.customers.id"), nullable=False)
    status = Column(Enum(Status), default=Status.OPEN)
    total = Column(Numeric(10, 2))
    created = Column(DateTime, server_default=func.now())
    customer = relationship(Customer, back_populates="orders")

# after
import datetime
import decimal
import enum
from typing import Optional

from sqlalchemy import Enum, ForeignKey, MetaData, Numeric, String, func
from sqlalchemy.orm import DeclarativeBase, Mapped, mapped_column, relationship


class Base(DeclarativeBase):
    metadata = MetaData(schema="shop")


class Status(enum.Enum):
    OPEN = "open"
    PAID = "paid"


class Customer(Base):
    __tablename__ = "customers"

    id: Mapped[int] = mapped_column(primary_key=True)
    email: Mapped[str] = mapped_column(String(255), nullable=False, unique=True)
    name: Mapped[Optional[str]] = mapped_column()
    orders = relationship("Order", back_populates="customer")


class Order(Base):
    __tablename__ = "orders"

    id: Mapped[int] = mapped_column(primary_key=True)
    customer_id: Mapped[int] = mapped_column(ForeignKey("shop.customers.id"), nullable=False)
    status: Mapped[Optional[Status]] = mapped_column(Enum(Status), default=Status.OPEN)
    total: Mapped[Optional[decimal.Decimal]] = mapped_column(Numeric(10, 2))
    created: Mapped[Optional[datetime.datetime]] = mapped_column(server_default=func.now())
    customer = relationship(Customer, back_populates="orders")
```

Both versions were run with SQLAlchemy 2.0.59. `CREATE TABLE` is the same on the sqlite and postgresql dialects, and a create, insert and select round trip on sqlite gives the same results. With `DeprecationWarning` as an error, the "before" code stops at `sqlalchemy.ext.declarative.declarative_base` and the "after" code runs. The two `relationship()`s stay as they are and are listed as `relationship: not-annotated`.

## What it handles

- The base:
  - `Base = declarative_base()` at module level, from `sqlalchemy.orm` or `sqlalchemy.ext.declarative`, becomes `class Base(DeclarativeBase): pass`. An annotation on the assignment, such as `Base: Any = declarative_base()`, is dropped.
  - `metadata=` and `type_annotation_map=` become class attributes.
  - `@as_declarative()` on a class without bases becomes `class Base(DeclarativeBase)` with the class body kept, including a `@declared_attr` `__tablename__`.
- Columns: on a class mapped through such a base (directly, through abstract bases and mixins, or imported from another module of the project), `name = Column(...)` becomes `name: Mapped[X] = mapped_column(...)`:
  - The Python type comes from the SQL type: `Integer` → `int`, `String`/`Text`/`Unicode` → `str`, `Boolean` → `bool`, `Float` → `float`, `Numeric` → `decimal.Decimal`, `DateTime`/`Date`/`Time`/`Interval` → `datetime`, `LargeBinary` → `bytes`, `Uuid` → `uuid.UUID`, and the uppercase and dialect variants of these. `Enum(Status)` gives `Status`, and `Enum("a", "b")` gives `str`. `asdecimal=` on `Numeric` and `Float` and `as_uuid=False` pick `float`, `Decimal` or `str` as SQLAlchemy does.
  - `Optional[X]` when the column is nullable: no `nullable=False` and not a primary key. `nullable=True` on a primary key is left for review.
  - The SQL type is dropped only when it is written bare or with empty parentheses and is the type that `Mapped[X]` gives by default, such as `Integer` or `String()`. Any other type stays as the first argument (`String(255)`, `BigInteger`, `Enum(Status)`, `Text`), so the DDL doesn't change.
  - Foreign keys keep their written type. A `Column(ForeignKey("users.id"))` without one takes `Mapped[int]` from the referenced column when that column is mapped in the project, and `mapped_column` copies the referenced SQL type as `Column` did.
  - Every other argument (`nullable`, `unique`, `index`, `default`, `server_default`, `doc`, `info`, `comment`, `ForeignKey`, `Sequence`, `Identity`, `Computed`, dialect keywords such as `sqlite_on_conflict_unique`) is kept as written.
- `X | None` instead of `Optional[X]` when the project needs Python 3.10 or later, read from `requires-python`, `python_requires`, `target-version` in ruff or black, and `python_version` in mypy settings. When no version is found, `Optional` is used.
- Imports: `DeclarativeBase`, `Mapped` and `mapped_column` are added to an existing `from sqlalchemy.orm import ...`, keeping its order if it was sorted and its line layout. `Optional`, `datetime`, `decimal` and `uuid` are added only when used, in the standard-library section. Names the conversion leaves unused, such as `declarative_base`, `Integer` or `DateTime`, are removed from their SQLAlchemy import, unless `__all__` lists them.
- Partly converted classes: a class can have converted columns next to columns and properties that stay as they are. `DeclarativeBase` maps un-annotated `Column`s and `relationship()`s as before, so no `__allow_unmapped__` is added, and column order in the table is kept.

Running it twice changes nothing. `node_modules`, virtualenvs, `.tox`, `site-packages`, `build` and `dist` are skipped.

## What it leaves for review

These stay as they are and are listed under `leftForReview` with a reason:

- The base:
  - `declarative_base: keyword cls`, `keyword name`, `keyword metaclass`, `keyword class_registry`, `keyword constructor`, and positional or `**` arguments: these have no exact `DeclarativeBase` form.
  - `declarative_base: not-a-module-level-assignment`, such as `class Model(declarative_base())` inside a function.
  - `as_declarative: class-has-bases` and `not-called`.
  - `DeclarativeMeta: DeclarativeBase-classes-are-not-DeclarativeMeta`: `isinstance(x, DeclarativeMeta)` and the like, anywhere in a file that imports it. A `DeclarativeBase` class's metaclass is not `DeclarativeMeta`, so such checks stop matching converted models.
- Columns:
  - `column-name-argument`: `Column("db_name", ...)`, whose name `mapped_column` takes too, but which is worth a look.
  - `keyword X` for `Column` keywords that `mapped_column` doesn't take, and `splat-arguments`.
  - `type X` for types without a known Python type, such as `JSON`, `JSONB`, `ARRAY`, `PickleType` and SQLAlchemy types with unusual arguments, and `type-not-from-sqlalchemy` for custom `TypeDecorator`s and other names.
  - `foreign-key-type-unknown` and `no-type`: no type written and none found.
  - `primary_key-not-literal`, `nullable-not-literal` and `nullable-primary-key`.
  - `annotated-without-Mapped` (`x: int = Column(...)`) and `assigned-to-several-names`.
  - `name-X-shadowed-in-class` and `name-X-taken`, when a class attribute or a module name would hide `int`, `str`, `Optional`, `Mapped` or `mapped_column`.
  - `on-the-base-class` and `on-a-class-that-is-not-mapped`: columns on mixins without a mapped base, on the base itself, or on classes that aren't known to be mapped.
- `relationship`, `column_property`, `deferred`, `synonym`, `composite`, `query_expression`, `dynamic_loader` and `association_proxy`: `not-annotated`. They keep working without an annotation. Adding `Mapped[List["Address"]]` needs the target class and collection type, which a review gets right more reliably.
- `declared_attr: left-as-it-is` for `@declared_attr` attributes other than dunder names.
- `__table__: imperative-table`: classes that set `__table__ = Table(...)` are left whole.

## What it doesn't touch

- `Table(...)` columns, `hybrid_property`, `hybrid_method`, `validates` and other methods.
- A base from `registry().generate_base()`, which shares its registry with other code. Its models' columns are still converted, because the bases that 2.0's registry makes map `Mapped[]` too.
- Flask-SQLAlchemy's `db.Model` and `db.Column`, and SQLModel.
- Code that runs `session.query()`. The `sqlalchemy-query-to-select` codemod covers that.
- Dependencies: `DeclarativeBase`, `Mapped` and `mapped_column` need SQLAlchemy 2.0.
- Formatting: converted lines can be long. Run your formatter afterwards.

## Validation

Run with SQLAlchemy 2.0.59 on three real projects, each with a second run afterwards. DDL is every metadata's `CREATE TABLE` and `CREATE INDEX` compiled for sqlite and postgresql, compared before and after.

| Project | Files changed | Rewritten | Left for review | Result |
| --- | --- | --- | --- | --- |
| graphene-sqlalchemy `4ea6ee8` | 10 | 98: `Column` 93, `declarative_base` 5 | 39: `relationship` 19, `type-not-from-sqlalchemy` 5, `on-a-class-that-is-not-mapped` 4, `association_proxy` 3, `not-a-module-level-assignment` 3, `column_property` 2, `composite` 1, `column-name-argument` 1, `DeclarativeMeta` 1 | Tests: 234 passed before. After conversion, 5 hybrid-property tests failed at the library's own `safe_isinstance(DeclarativeMeta)` dispatch, the line the codemod listed. With that line also matching `DeclarativeBase` subclasses, 234 passed. DDL identical for the two test metadatas (24 tables) and the three examples (10 tables; two examples pass 1.x's `convert_unicode` to `create_engine`, so their DDL was compiled with that argument dropped). Second run: 0 files. |
| sqlalchemy-mixins `9877efd` | 16 | 139: `Column` 137, `declarative_base` 2 | 54: `relationship` 52, `on-a-class-that-is-not-mapped` 2 | Tests: 90 passed before and after. The seven examples run without errors before and after. DDL identical for 17 metadatas (46 tables). mypy 1.1.1 with the project's `mypy.ini` and SQLAlchemy plugin: the package has no errors before and after; with the examples, 48 errors before and 47 after, none new. Second run: 0 files. |
| sqlalchemy-filters `e03b1ae` | 1 | 5 `Column` | 8: `declarative_base: keyword cls` 2, `on-a-class-that-is-not-mapped` 3, `relationship` 2, `type ARRAY` 1 | Its bases use `declarative_base(cls=...)` and stay as they are; the models' columns still convert, because 2.0's `declarative_base()` maps `Mapped[]` too. Tests on sqlite: the same 193 passed, 19 failed, 14 skipped and 1 error before and after (the failures are the project's own 2.0 incompatibilities). DDL identical for both metadatas. Python 3.7 target, so `Optional`. Second run: 0 files. |

The one hand change was the graphene-sqlalchemy line above. The fixtures' expected files all parse, and each fixture's input and expected models give identical DDL on sqlite and postgresql with SQLAlchemy 2.0.59.

## Existing tools

- `sqlalchemy-v1-to-v2` 0.0.1 on the Codemod registry, a community package by stormforge942. It wasn't run for this comparison.
- [sqlacodegen](https://github.com/agronholm/sqlacodegen) generates 2.0-style declarative models from a live database. It can serve as an oracle for the expected `Mapped[]` types of an existing schema, but it writes new files rather than changing existing code.

## Development

```bash
pnpm install --ignore-workspace
pnpm test                    # workflow fixtures, then a second run on each expected tree
pnpm run check-types
npx codemod jssg test --callback -l python src/scripts/migrate.ts tests/fixtures
npx codemod workflow validate -w src/workflow.ts
CODEMOD_UPDATE_FIXTURES=1 pnpm test   # update expected files after a change, then review them
```

Each directory in `tests/fixtures` holds one rule, with `input`, `expected` and the `data.json` that `codemod jssg test` checks. `tests/project-fixtures` hold cases that need the whole project, such as a base and models in different modules or a `requires-python` setting, and only the workflow runs them.
