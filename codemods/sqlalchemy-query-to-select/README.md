# sqlalchemy-query-to-select

Moves SQLAlchemy 1.x `session.query(...)` calls to the 2.0 style with `select()`, for the simple cases: a query on known mapped classes or columns, built with methods that `Select` has too, and ended with `.all()`, `.first()`, `.one()`, `.one_or_none()`, `.scalar()`, `.count()`, `.get()` or a `for` loop. Flask-SQLAlchemy's `Model.query` gets the same treatment on `db.session`, and its `get_or_404`, `first_or_404`, `one_or_404` and `paginate` move to the `db` helpers. Everything else is left as it is and listed in the workflow output, because SQLAlchemy 2.0 still runs `Query` as a legacy API.

```python
# before (User and Order are mapped classes in the same file)
from sqlalchemy import ForeignKey, create_engine


def big_spenders(session: Session, minimum):
    return (
        session.query(User)
        .join(Order)
        .filter(Order.total >= minimum)
        .order_by(User.name)
        .all()
    )


def first_order(session: Session, user_id):
    return session.query(Order).filter_by(user_id=user_id).order_by(Order.id).first()


def order_count(session: Session):
    return session.query(Order).count()


def find(session: Session, user_id):
    return session.query(User).get(user_id)


def names(session: Session):
    return [name for (name,) in session.query(User.name).order_by(User.name)]


def close_all(session: Session):
    session.query(Order).filter(Order.total == 0).delete()

# after
from sqlalchemy import ForeignKey, create_engine, func, select


def big_spenders(session: Session, minimum):
    return (
        session.scalars(
            select(User)
            .join(Order)
            .where(Order.total >= minimum)
            .order_by(User.name)
        )
        .unique()
        .all()
    )


def first_order(session: Session, user_id):
    return session.scalars(select(Order).filter_by(user_id=user_id).order_by(Order.id).limit(1)).first()


def order_count(session: Session):
    return session.scalar(select(func.count()).select_from(select(Order).subquery()))


def find(session: Session, user_id):
    return session.get(User, user_id)


def names(session: Session):
    return [name for (name,) in session.execute(select(User.name).order_by(User.name))]


def close_all(session: Session):
    session.query(Order).filter(Order.total == 0).delete()
```

Both versions were run with SQLAlchemy 2.0.59 on sqlite with the same data and return the same results. The "after" code runs with `DeprecationWarning` as an error, and the "before" code stops there at `Query.get()`. Without `.unique()`, `big_spenders` would return a user once for each matching order. The bulk delete in `close_all` stays as it is and is listed as `session.query: .delete()`.

## What it handles

- `session.query(A)` → `select(A)`, and `session.query(A.x, B)` with several entities or columns → `select(A.x, B)`.
- `.filter()` → `.where()`. These are kept as they are: `where`, `filter_by`, `order_by`, `group_by`, `having`, `limit`, `offset`, `slice`, `distinct`, `join`, `outerjoin`, `select_from`, `options`, `execution_options` and `with_for_update`.
- Results:
  - One full entity → `session.scalars(stmt).all()` (and the same for `first`, `one` and `one_or_none`).
  - Columns or several entities → `session.execute(stmt).all()`, which returns rows as `Query` did.
  - `.first()` adds `.limit(1)`, as `Query.first()` did.
  - `.scalar()` → `session.scalars(stmt).one_or_none()` for one entity and `session.execute(stmt).scalar_one_or_none()` otherwise, so several rows still raise `MultipleResultsFound`.
  - `.count()` → `session.scalar(select(func.count()).select_from(stmt.subquery()))`, which counts the same rows as `Query.count()`.
  - `.get(pk)` → `session.get(Model, pk)`.
  - `for row in session.query(...)` and comprehensions → iterate over `session.scalars(stmt)` or `session.execute(stmt)`.
- `.unique()`: `Query` removed duplicate entities from its results and `select()` doesn't, so `.unique()` is added when a full entity is selected and the query has a join, `select_from`, a loader option that can repeat rows (such as `joinedload`), a relationship declared with `lazy="joined"` on the selected class (or given to it by a `backref(..., lazy="joined")`), or a filter on an entity that isn't selected.
- Sessions: only calls on something known to be a `Session` are changed. These count as sessions:
  - a parameter annotated `Session` or `Optional[Session]`
  - a variable or `self.attr` assigned from `Session(...)`, `scoped_session(...)`, a `sessionmaker()` factory or `with Factory.begin() as session`
  - Flask-SQLAlchemy's `db.session`
  - any of these imported from another module of the project
- Mapped classes are found across the project: subclasses of `declarative_base()`, `DeclarativeBase`, `@as_declarative` or `db.Model`, including through abstract bases and re-exports.
- Imports: `select` and `func` are added to an existing `from sqlalchemy import ...` (kept sorted if it was), or on a new line in the third-party section. With only `import sqlalchemy as sa`, the code uses `sa.select`.
- Chains split over several lines become one block per call, and comments between the lines are kept.

### Flask-SQLAlchemy's `Model.query`

`Model.query` is `db.session.query(Model)` under another name, so a chain on it is converted like the queries above, on the session of the model's own `SQLAlchemy()` object:

```python
# before
user = User.query.filter_by(name=name).first()
users = User.query.order_by(User.name).all()
total = User.query.count()
found = User.query.get(user_id)

# after
user = db.session.scalars(select(User).filter_by(name=name).limit(1)).first()
users = db.session.scalars(select(User).order_by(User.name)).all()
total = db.session.scalar(select(func.count()).select_from(select(User).subquery()))
found = db.session.get(User, user_id)
```

- The code uses `select` from `sqlalchemy`, imported as for `session.query`. `db.select` is the same function; the plain import keeps one form across the converted code and works for queries on any session.
- Flask-SQLAlchemy's own query methods move to the `SQLAlchemy()` helpers that 3.0 added, which do the same:
  - `.get_or_404(pk, "message")` → `db.get_or_404(Model, pk, description="message")`
  - `.first_or_404()` → `db.first_or_404(stmt.limit(1))`
  - `.one_or_404()` → `db.one_or_404(stmt)`
  - `.paginate(page=..., per_page=...)` → `db.paginate(stmt, page=..., per_page=...)`
  These need Flask-SQLAlchemy 3.0 or later, which SQLAlchemy 2.0 needs anyway.
- Which `SQLAlchemy()` object a model belongs to is found across the project: `class User(db.Model)`, through abstract bases, `Model = db.Model`, and the base that runs in the `else` of `if TYPE_CHECKING:`. With two objects, each model uses its own.
- The code names that object the way the file already does (`db`, an alias, or `models.db`). When the file doesn't import it, `db` is added to the `from ... import` line the model comes from, if that module has it and the file doesn't use the name `db` for something else.

Running it twice changes nothing. `node_modules`, virtualenvs, `site-packages`, `build` and `dist` are skipped.

## What it leaves for review

These stay as `session.query(...)`, which SQLAlchemy 2.0 still runs, and are listed under `leftForReview` with a reason:

- `Model.query`, listed as `Model.query` with these reasons, besides the ones below:
  - `db-not-in-scope`: the model's `SQLAlchemy()` object has no name where the query is, and can't be imported beside the model, for example because `db` is a parameter or another variable there.
  - `model-not-flask-sqlalchemy`: a `query` attribute on a mapped class that doesn't come from a known `db.Model`, such as SQLAlchemy's own `query_property()`.
  - `custom-query-class`: the model or its `SQLAlchemy()` sets `query_class`, whose methods a `select()` would skip.
  - `query-on-cls-or-self`: `cls.query` and `self.query` inside a model, where the class isn't known.
  - `.one_or_404()-needs-unique`: `db.one_or_404()` reads every row without `.unique()`, which fails when joined eager loading needs it.
  - `paginate-arguments` and the like: positional arguments, as Flask-SQLAlchemy 2 took them.
- Bulk `.update()` and `.delete()`, `.with_entities()`, `.subquery()`, `.yield_per()`, `.paginate()`, `.from_self()` and any other method that `Select` doesn't have: listed by method name, such as `.update()`.
- A query that is stored, returned or passed on without a result method (`query-kept`), indexed (`query-indexed`), or read as an attribute like `.statement`.
- `.get()` after other methods, or on an aliased entity or columns.
- Raw SQL strings in `filter`, `order_by` and the like (`string-sql`), joins with keywords other than `isouter`/`full` (`join-keywords`), and joins along a relationship path or with several targets (`join-path`).
- Queries on a receiver that isn't known to be a session (`receiver-not-known-session`), such as a pytest fixture, and on arguments that aren't known mapped classes or columns (`entity-not-known`), such as `Model = get_model()`.
- A query inside another converted query (`nested-query`), and files where `select` or `func` already names something else (`name-select-taken`, `name-func-taken`).

## What it doesn't touch

- Dependencies: `session.scalars()` needs SQLAlchemy 1.4.24 or later.
- `.unique()` hashes the rows, so it fails on a column that holds an unhashable value such as a JSON list. Pass `.unique(strategy=...)` where that happens.
- `session.execute()` returns `Row` objects, where `Query` returned `Row` in 1.4 and keyed tuples before that. Code that relies on `KeyedTuple` methods needs a look.
- Formatting: converted lines can be long. Run your formatter afterwards.
- Async sessions, the `Model.query` and `session.query` calls this codemod lists, and other 1.x APIs such as `autocommit=True` and `engine.execute()`.

## Checking with SQLAlchemy's 2.0 warnings

In SQLAlchemy 1.4, `SQLALCHEMY_WARN_20=1` turns on `RemovedIn20Warning` for APIs that 2.0 removes. `session.query()` isn't one of them, because 2.0 keeps `Query` as a legacy API, so these warnings don't list the queries to convert. They do show that converted code adds nothing that 2.0 removes. In the validation below they ran as errors before and after conversion. Equal results come from each project's tests and the checks described in the table.

## Validation

Run on four real projects, each with a second run afterwards:

| Project | Files changed | Rewritten | Left for review | Result |
| --- | --- | --- | --- | --- |
| CTFd `794de5d` (SQLAlchemy 1.4.54, Flask-SQLAlchemy 3.0.5) | 125 | 896: `Model.query` `count` 325, `first` 315, `all` 114, `first_or_404` 102, `get` 18, `paginate` 11, iteration 2, `one` 2; `session.query` `all` 6, `count` 1 | 109: `Model.query` `.delete()` 31, `.with_entities()` 23, `query-kept` 14, `db-not-in-scope` 11, `.add_columns()` 6, `query-on-cls-or-self` 1; `session.query` `query-kept` 9, `entity-not-known` 8, `.subquery()` 5, `.update()` 1 | The whole test suite: 747 passed and 2 skipped before and after. With `RemovedIn20Warning` as an error, the same 113 tests fail before and after, all from CTFd's own code. 47 pages and API calls (users, teams, scoreboard, solves, admin lists and search, paging, missing ids) in users and teams mode give the same status and output before and after. Not run on 2.0, because CTFd pins 1.4. Second run: 0 files. |
| flaskbb `e7b220e` (SQLAlchemy 2.1.9, Flask-SQLAlchemy 3.1.1) | 3 | 18: `Model.query` `count` 15, `paginate` 2, `all` 1 | none | Unit tests: 849 passed before and after. Second run: 0 files. |
| absent1706/sqlalchemy-mixins `9877efd` (needs SQLAlchemy 2.0) | 6 | 68: 39 `all`, 18 `first`, 8 `get`, 3 `one_or_none` | 13: `Model.query: model-not-flask-sqlalchemy` 8 (its own `query` property), `.get()` after other methods 3, `receiver-not-known-session` 2 | 80 tests passed before and after on SQLAlchemy 2.0.59. Second run: 0 files. |
| fastapi `0.99.1`, `docs_src/sql_databases` | 3 | 12: 6 `first`, 6 `all` | none | The tutorial tests need fastapi 0.99's pinned dependencies, so the converted `crud.py` functions were called on sqlite in all three variants instead: same results before and after on 1.4.54 with `RemovedIn20Warning` as an error, and on 2.0.59. Second run: 0 files. |

CTFd's first run without the `lazy="joined"` check failed four tests with "The unique() method must be invoked", which is why relationships loaded with joins now add `.unique()`.

Also scanned, with little to convert: graphene-sqlalchemy (26 queries on pytest fixture sessions, left as `receiver-not-known-session`), flask-admin (1 conversion, 17 unknown receivers), wtforms-sqlalchemy and marshmallow-sqlalchemy (nothing converted).

The fixtures' expected files all parse under Python. The ten `session.query` fixtures that convert queries were run on SQLAlchemy 1.4.54 and 2.0.59 against the same sqlite data, including duplicate rows, and give the same results and the same `NoResultFound` and `MultipleResultsFound` errors before and after. The `Model.query` fixtures were not run this way; CTFd and flaskbb cover those rules.

## Existing tools

- `sqlalchemy-v1-to-v2` 0.0.1 on the Codemod registry, a community package by stormforge942. It wasn't run for this comparison.
- SQLAlchemy 1.4's `SQLALCHEMY_WARN_20=1` mode, described above, finds removed APIs but not `session.query()`.

## Development

```bash
pnpm install --ignore-workspace
pnpm test                    # workflow fixtures, then a second run on each expected tree
pnpm run check-types
npx codemod jssg test --callback -l python src/scripts/migrate.ts tests/fixtures
npx codemod workflow validate -w src/workflow.ts
CODEMOD_UPDATE_FIXTURES=1 pnpm test   # update expected files after a change, then review them
```

Each directory in `tests/fixtures` holds one rule, with `input`, `expected` and the `data.json` that `codemod jssg test` checks. `tests/project-fixtures` hold cases that need the whole project, such as models and sessions defined in other modules, and only the workflow runs them.
