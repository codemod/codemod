# pydantic-v1-to-v2

Moves Pydantic v1 code to the v2 API: `class Config` becomes `model_config`, `@validator` and `@root_validator(pre=True)` become their v2 decorators, renamed model methods and field options get their v2 names, optional fields get an explicit `None` default, and `BaseSettings` moves to `pydantic_settings`. Anything without a safe one-to-one replacement is left in place and listed in the workflow output.

```python
# before
from typing import List, Optional

from pydantic import BaseModel, BaseSettings, Field, validator


class Settings(BaseSettings):
    database_url: str

    class Config:
        env_file = ".env"


class User(BaseModel):
    id: int
    name: str
    email: Optional[str]
    tags: List[str] = Field(..., min_items=1)

    class Config:
        orm_mode = True

    @validator("name")
    def strip_name(cls, v, values):
        return v.strip()


def save(user: User) -> dict:
    return user.dict(exclude_unset=True)


def load(row) -> User:
    return User.from_orm(row)

# after
from typing import List, Optional

from pydantic import BaseModel, ConfigDict, Field, ValidationInfo, field_validator
from pydantic_settings import BaseSettings, SettingsConfigDict


class Settings(BaseSettings):
    database_url: str

    model_config = SettingsConfigDict(env_file=".env")


class User(BaseModel):
    id: int
    name: str
    email: Optional[str] = None
    tags: List[str] = Field(..., min_length=1)

    model_config = ConfigDict(from_attributes=True)

    @field_validator("name")
    @classmethod
    def strip_name(cls, v, info: ValidationInfo):
        return v.strip()


def save(user: User) -> dict:
    return user.model_dump(exclude_unset=True)


def load(row) -> User:
    return User.model_validate(row)
```

## What it handles

- `class Config` in a model becomes `model_config = ConfigDict(...)`, or `SettingsConfigDict(...)` in a settings class. Renamed keys get their v2 names (`orm_mode` → `from_attributes`, `allow_population_by_field_name` → `populate_by_name`, `anystr_*` → `str_*`, `validate_all` → `validate_default`, `schema_extra` → `json_schema_extra`, `keep_untouched` → `ignored_types`). `allow_mutation = False` becomes `frozen = True`, and `Extra.forbid` becomes `"forbid"`.
- `@validator(...)` becomes `@field_validator(...)` with `@classmethod`. `pre=True` becomes `mode="before"` and `allow_reuse` is dropped. A `values` parameter becomes `info: ValidationInfo`, and `values` inside the body becomes `info.data`.
- `@root_validator(pre=True)` becomes `@model_validator(mode="before")` with `@classmethod`.
- Optional fields with no default (`Optional[X]`, `Union[X, None]`, `X | None`) get `= None`, which v1 added for you and v2 doesn't. A `Field()` with no default gets `None` as its first argument.
- Field options in `Field`, `constr`, `conlist`, `conset` and `confrozenset`: `regex` → `pattern`, `min_items`/`max_items` → `min_length`/`max_length`, `allow_mutation` → `frozen`.
- Class methods on models: `parse_obj`, `from_orm` and `validate` → `model_validate`, `parse_raw` → `model_validate_json`, `construct` → `model_construct`, `schema` → `model_json_schema`, `update_forward_refs()` → `model_rebuild()`.
- Instance methods on models: `.dict()` → `.model_dump()`, `.json()` → `.model_dump_json()`, `.copy()` → `.model_copy()`, and `__fields__` / `__fields_set__` → `model_fields` / `model_fields_set`.
- `@validate_arguments` → `@validate_call`.
- `AnyUrl.build`, `PostgresDsn.build` and the other URL types: `user=` → `username=`.
- Imports: names that are no longer used (`validator`, `root_validator`, `Extra`) are dropped, new ones are added, and `BaseSettings` moves to `from pydantic_settings import ...`. Sorted import lists stay sorted, and long ones are split over several lines. Files that only `import pydantic` get `pydantic.ConfigDict` and so on.

A method is only renamed when the receiver is known to be a Pydantic model: the class itself, `self` inside a model, a parameter annotated with a model type (including `Optional[M]` and `module.M`), a variable assigned from a model constructor, or `M(...)` directly. The first step reads every Python file to find which classes are models, following subclasses, imports, re-exports and `import pkg.mod` across modules, so a model defined in one file and used in another is found, and an unrelated class with the same name (an ORM `User`, say) is not touched.

Files that import `pydantic.v1` are skipped: they asked for v1 on purpose. `node_modules`, virtualenvs, `site-packages`, `build` and `dist` are skipped. Running it twice changes nothing.

## What it leaves for review

These stay as they are and are listed under `leftForReview` in the workflow output, with the line:

- `Config` keys with no v2 equivalent (`getter_dict`, `copy_on_model_validation`, `underscore_attrs_are_private`, `fields` and others), and `Config` classes that inherit, hold statements other than assignments, or sit next to an existing `model_config`.
- Validators with `each_item=True`, `always=True`, a `field` or `config` parameter, or `*fields` splats. `@root_validator` without `pre=True`: v2's after-mode model validator receives the model, not a dict, so the body needs rewriting.
- `parse_file`, `schema_json`, `parse_raw` with options, and `.copy()` / `.dict()` / `.json()` with v1-only options (`include` on `copy`, `encoder`, `models_as_dict`).
- `Field(const=...)` and `unique_items`, which v2 removed.
- `__root__` custom root types (use `RootModel`) and `GenericModel` subclasses (v2 uses `BaseModel` with `Generic[T]`).
- A URL `build()` whose `path=` starts with `/`. v2 adds the slash itself, so it would be doubled.
- Settings used through a module attribute (`config.Settings`), where the import move needs a look.

## What it doesn't touch

- Dependencies: add `pydantic>=2` and, if you use settings, `pydantic-settings`.
- Network types are no longer `str` in v2. Code that passes a `PostgresDsn` or `HttpUrl` to a library expecting a string needs `str(...)` around it.
- SQLModel classes: they are not Pydantic models to this codemod. Their `from_orm` and `.dict()` calls are left alone.
- A model that reads from ORM objects needs `from_attributes=True` before `model_validate(obj)` works. The codemod renames `from_orm` but only sets `from_attributes` where `orm_mode` was set.
- Methods called on values it can't type (a function's return value, an item from a list, an untyped parameter).
- Behaviour changes with no syntax to rewrite, such as v2's stricter coercion (`int` no longer accepts `"1.5"`, `str` no longer accepts `1`).

## Validation

Run on three real projects:

| Project | Files changed | Rewritten | Left for review | Result |
| --- | --- | --- | --- | --- |
| FastAPI 0.99.1 `docs_src` (the last release on Pydantic v1) | 34 | 18 `.dict()`, 11 `Config`, 9 `BaseSettings` imports, 3 `.copy()`, 1 `schema`, 1 `parse_obj`, 1 optional default | 2 `Config.getter_dict` (the Peewee example) | Imported under Pydantic 2 and FastAPI 0.167: 32 of 34 modules load clean, against 14 before. The 2 left are the reported Peewee example and one that needs the `databases` package. `app.openapi()` builds on all 18 apps. |
| full-stack-fastapi-template, the commit before its Pydantic v2 upgrade (#615) | 3 | 5 validators with `values` → `info.data`, 3 `Config`, `BaseSettings` → `pydantic_settings`, 1 `PostgresDsn.build` | 1 `path="/..."` in `PostgresDsn.build` | Matches the project's own upgrade commit for these files, plus `@classmethod`, which the human commit left out. The settings load under Pydantic 2. Not done: the leading `/` in the DSN path, `str()` around the DSN where it is passed to SQLAlchemy, and the SQLModel `from_orm` calls, all of which the human commit changed by hand. |
| full-stack-fastapi-template, current main (already on v2) | 0 | none | none | No changes. |

A second run on each project changed no files. It hasn't been compared side by side with `bump-pydantic`.

## Development

```bash
pnpm install --ignore-workspace
pnpm test          # fixtures, project fixtures across modules, plus a second run on each expected output
pnpm check-types
pnpm validate
npx codemod jssg test --callback -l python src/scripts/migrate.ts tests/fixtures
```

`tests/fixtures` are single-file cases for the migration script. `tests/project-fixtures` run the whole workflow on small multi-file projects, to check that models are found across modules and that same-named classes elsewhere are left alone.

## License

MIT
