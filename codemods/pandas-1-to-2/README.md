# pandas-1-to-2

Replaces the pandas 1.x APIs that pandas 2.0 removed: `DataFrame.append` and `Series.append` become `pd.concat`, `.iteritems()` becomes `.items()`, and a set of other removed names and arguments get their 2.x spelling. It only rewrites a call when it can tell the value is a pandas DataFrame or Series and the new code gives the same result. Everything else is left in place and listed in the workflow output, with the reason.

```python
# before (pandas 1.5)
import pandas as pd
import pandas.util.testing as tm


def load(path: str) -> pd.DataFrame:
    return pd.read_csv(path)


def summarize(paths):
    totals = pd.DataFrame()
    for path in paths:
        totals = totals.append(load(path), ignore_index=True)
    totals = totals.append({"region": "all", "sales": totals["sales"].sum()}, ignore_index=True)
    totals["note"].fillna("", inplace=True)
    for name, column in totals.iteritems():
        print(name, column.dtype)
    totals["region"] = totals["region"].str.replace(r"\s+", "_")
    return totals


def check(frame: pd.DataFrame):
    tm.assert_frame_equal(frame, frame.copy())
    return frame.set_index("region").sales.is_monotonic

# after (pandas 2.x)
import pandas as pd
import pandas.testing as tm


def load(path: str) -> pd.DataFrame:
    return pd.read_csv(path)


def summarize(paths):
    totals = pd.DataFrame()
    for path in paths:
        totals = pd.concat([totals, load(path)], ignore_index=True)
    totals = pd.concat([totals, pd.DataFrame([{"region": "all", "sales": totals["sales"].sum()}])], ignore_index=True)
    totals["note"] = totals["note"].fillna("")
    for name, column in totals.items():
        print(name, column.dtype)
    totals["region"] = totals["region"].str.replace(r"\s+", "_", regex=True)
    return totals


def check(frame: pd.DataFrame):
    tm.assert_frame_equal(frame, frame.copy())
    return frame.set_index("region").sales.is_monotonic_increasing
```

The "before" file on pandas 1.5.3 and the "after" file on pandas 2.3.3 print the same frame, the same dtypes and the same result. Appending in a loop copies the whole frame each time, in both versions. Collecting the parts in a list and calling `pd.concat` once is faster, but that changes the code's shape, so it is left to you.

## How it knows what is a DataFrame

`append` and `iteritems` are common method names (a list has `append`), so each file that imports pandas is read for what each name holds. It follows assignments, annotated parameters (`df: pd.DataFrame`, `Optional[pd.Series]`, `pd.DataFrame | None`), return annotations and return values of functions in the same file, `self.x` attributes, and what pandas functions and methods return (`pd.read_csv`, `pd.concat`, `df.groupby(...).sum()`, `df["a"]`, `df.iloc[0]`, `df.T` and so on). A name counts as a DataFrame only if every assignment in its scope agrees. Untyped parameters, loop variables, values from other modules and dictionary entries are unknown. Files that don't mention `pandas` are skipped.

## What it handles

- `append`:
  - `df.append(other)` with a DataFrame, or a list or tuple of DataFrames, becomes `pd.concat([df, other])`. `ignore_index`, `verify_integrity` and `sort`, also passed by position, are kept as keywords. A call over several lines becomes a `pd.concat(...)` over several lines. Chained appends (`a.append(b).append(c)`) become nested `concat` calls.
  - A dict row, or a list of dict rows, becomes `pd.DataFrame([row])`, only on a DataFrame with `ignore_index=True` (pandas raised without it), and only when one of the row's values is a string, a bool or `str(...)`. pandas 1.x built the row through a Series, which turned an all-number row such as `{"a": 1, "b": 2.5}` into floats, and `pd.DataFrame` keeps the int.
  - The receiver may also be unknown when the call passes `ignore_index`, `verify_integrity` or `sort` and the argument is a known DataFrame, since no other common `append` takes those.
- `iteritems()` becomes `items()` on DataFrames and Series. `--param unknown-iteritems=rewrite` renames it on every value in files that import pandas.
- `is_monotonic` becomes `is_monotonic_increasing` on DataFrames, Series, indexes and `.index` or `.columns`.
- `to_csv(line_terminator=...)` becomes `lineterminator=`.
- `squeeze=True` in `read_csv`, `read_table`, `read_fwf` and `read_excel` becomes `.squeeze("columns")` on the result. `squeeze=False` is dropped.
- `pd.np` becomes `np`, adding `import numpy as np`. `pd.datetime` becomes `datetime`, using an existing `from datetime import datetime` or adding one.
- `pd.Int64Index(x)`, `UInt64Index` and `Float64Index` become `pd.Index(x, dtype="int64")` and so on, keeping a `dtype` that is already there.
- `pandas.util.testing` becomes `pandas.testing` in `import ... as`, `from ... import` and `pd.util.testing.assert_frame_equal(...)`, when only the four public functions are used.
- `.str.replace(pattern, repl)` with no `regex=` gets `regex=True` when the 1.x default of `regex=True` mattered: a pattern of two or more characters with regex syntax in it, a replacement with a backslash, a `re.compile(...)` pattern, or a callable replacement. 2.x defaults to `regex=False`. One-character patterns were always literal and stay as they are.
- `df.sum(level=0)` and the other reductions with `level=` (`prod`, `product`, `mean`, `median`, `min`, `max`, `std`, `var`, `sem`, `any`, `all`) become `df.groupby(level=0, sort=False).sum()`, which is what pandas 1.x ran.
- Chained `inplace=True` on one column, as a statement: `df["a"].fillna(0, inplace=True)` becomes `df["a"] = df["a"].fillna(0)`. This applies to `fillna`, `replace`, `clip`, `where`, `mask`, `interpolate`, `ffill`, `bfill`, `pad` and `backfill`, which keep the column's length. The chained form already warns in 2.x and stops changing `df` under Copy-on-Write, the default in pandas 3.0.

`node_modules`, virtualenvs, `.tox`, `site-packages`, `build` and `dist` are skipped. Running it twice changes nothing.

## What it leaves for review

These stay as they are and are listed under `leftForReview` in the workflow output, as `rule: reason`, with the line:

- `append: unknown-receiver-type` or `iteritems: unknown-receiver`: the value might not be pandas, such as an untyped parameter. For `iteritems`, `--param unknown-iteritems=rewrite` renames these.
- `append: unknown-argument`: the value appended is a variable whose type isn't known, such as a list of frames built elsewhere.
- `append: series-row`: a Series appended as a row (`df.append(df.iloc[0])`). The 2.x form is `pd.concat([df, row.to_frame().T])`, and the dtypes can change, so it is left to you.
- `append: dict-row-dtypes`: a dict row of only numbers or variables, where `pd.DataFrame([row])` might keep ints that pandas 1.x made floats.
- `append: dict-without-ignore-index`, `unexpected-arguments`, `comment-inside`, `no-pandas-import`.
- `append: result-discarded`: an `append` used as a statement, whose result was thrown away and which never changed the frame. It is still rewritten, and listed because the line probably has a bug.
- `inplace: chained-indexer` (`df.loc[:, "a"].fillna(..., inplace=True)`), `attribute-column` (`df.a.fillna(..., inplace=True)`), `chained-subscript`, `changes-shape` (`dropna`, `drop_duplicates` and other calls that change the column's length), `result-used`.
- `Int64Index: type-check` (`isinstance(x, pd.Int64Index)`), `not-a-call`, `imported-name`.
- `pandas.util.testing: private-helpers` (`tm.makeDataFrame()` and the other helpers that 2.x removed) and `imported-without-alias`.
- `str.replace: pattern-not-a-literal`, `one-character-pattern` (with a callable replacement), `unexpected-arguments` (`*args`).
- `<reduction>: no-groupby-count` and the same for `skew`, `kurt` and `mad`, whose groupby forms differ; `<reduction>: axis`, `skipna` and `unexpected-arguments` for level reductions with those or positional arguments.
- `squeeze: with-chunks`, `not-a-literal`; `line_terminator: both-spellings`; `pd.np: np-taken` and `pd.datetime: datetime-taken`, when the name is already used for something else.
- `mad: removed`, `lookup: removed`: removed with no one-line replacement.

## What it doesn't touch

- Behaviour that changed without a removal: the `numeric_only=False` default in reductions, `groupby(...).mean()` on text columns, datetime parsing and `date_parser`, `use_inf_as_na`, the index dtype of empty frames, and the warning `pd.concat` gives in 2.1+ when a part is empty or all missing.
- `Index.append`, which still exists, and `append` on other libraries' frames (pyam's `IamDataFrame.append` with its own keywords is left alone).
- `inplace=True` on a whole frame (`df.fillna(0, inplace=True)`), which still works.
- `.ix`, `Panel` and other APIs removed before 1.0.
- Your pandas version requirement.

Ruff's `PD002` flags `inplace=True` and can sometimes rewrite it, and pandas-vet has the same rule as a flake8 plugin. Neither has rules for `append`, `iteritems` or the other 2.0 removals. Neither was run side by side here, because ruff couldn't be installed in this environment.

## Validation

Two projects whose tests run offline, at commits written for pandas 1.x. Tests ran on pandas 1.5.3 before the change and on pandas 2.3.3 after it.

| Project | FutureWarnings on 1.5.3 (covered APIs) | Rewritten | Left for review | Tests on 1.5.3, before | Tests on 2.3.3, before | Tests on 2.3.3, after |
| --- | --- | --- | --- | --- | --- | --- |
| finta af01fa5 (2022), `tests/test_unit.py` and `tests/test_utils_unit.py` | 13 `iteritems` | 3 `iteritems` | 2 `iteritems: unknown-receiver` (`x` and `y`, rebound by a `for` loop) | 88 passed, 2 failed | 84 passed, 6 failed | 85 passed, 5 failed. With `--param unknown-iteritems=rewrite`: 88 passed, 2 failed, the same 2 as on 1.5.3 (`test_obv`, `test_wto`). |
| empyrical 40f61b4 (2020) | 2 `squeeze`, 1 `pandas.util.testing` | 11 `pandas.util.testing`, 2 `squeeze` | none | 692 passed, 13 failed, 30 skipped | 691 passed, 14 failed | 692 passed, 13 failed, the same 13 tests as on 1.5.3 (scipy regressions). |

empyrical ran on pandas 2.3.3 with NumPy 1.26, because on NumPy 2 it fails 124 tests on `np.NINF`, which NumPy removed. finta gives the same results on 2.3.3 with either NumPy.

It also ran on 20 more projects at pandas 1.x tags, among them seaborn 0.11.2, sktime 0.10.0, lifelines 0.26.4, pvlib 0.9.0, evidently 0.1.51, pybaseball 2.2.1, quantstats 0.0.59, sweetviz 2.1.4, plotnine 0.8.0 and pyam 1.3.0. Across all 22 it made 53 rewrites (17 `pandas.util.testing`, 12 `Int64Index`, 9 `squeeze`, 6 `append`, 5 `iteritems`, 4 `inplace`) and left 66 for review (26 `iteritems: unknown-receiver`, 12 `Int64Index: not-a-call`, 8 `append: unknown-argument`, and others). The converted `append` calls in pybaseball, evidently and sktime and the `inplace` calls in quantstats were run on sample data: the old code on 1.5.3 and the new code on 2.3.3 give the same frames and dtypes. pyam's own `append` was left alone. Two projects have a commit that fixed pandas 2 by hand: before datacompy's, the codemod makes the same `pandas.testing` import change in `tests/test_core.py`; ffn's fix was about `infer_freq` and frequency names, which this codemod doesn't cover, and it changes nothing there.

A second run on each project changed no files.

## Development

```bash
pnpm install --ignore-workspace
pnpm test          # fixtures, plus a second run on each expected output
pnpm check-types
pnpm validate
npx codemod jssg test --callback -l python src/scripts/upgrade.ts tests/fixtures
```

`tests/fixtures` are single-file cases for the rewrite script. `tests/project-fixtures` run the whole workflow with parameters.

## License

MIT
