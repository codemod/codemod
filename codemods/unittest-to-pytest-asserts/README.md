# unittest-to-pytest-asserts

Rewrites `self.assert*` calls in unittest test methods to plain `assert` statements and `pytest.raises` / `pytest.warns` blocks, so pytest's assertion rewriting can show rich diffs. Test classes stay `unittest.TestCase` subclasses; pytest runs them as they are.

```python
# before
class TestUser(unittest.TestCase):
    def test_user(self):
        self.assertEqual(user.name, "Ada")
        self.assertIsNone(user.deleted_at, "should be live")
        self.assertAlmostEqual(user.score, 0.3, places=2)
        with self.assertRaisesRegex(ValueError, "too long") as cm:
            user.rename("x" * 300)
        self.assertIn("300", str(cm.exception))

# after
import pytest

class TestUser(unittest.TestCase):
    def test_user(self):
        assert user.name == "Ada"
        assert user.deleted_at is None, "should be live"
        assert round(abs(user.score - 0.3), 2) == 0
        with pytest.raises(ValueError, match="too long") as cm:
            user.rename("x" * 300)
        assert "300" in str(cm.value)
```

## What it handles

- Comparisons: `assertEqual` (and the `Dict`/`List`/`Tuple`/`Set`/`Sequence`/`MultiLineEqual` variants), `assertNotEqual`, `assertIs`, `assertIsNot`, `assertIn`, `assertNotIn`, `assertGreater`, `assertGreaterEqual`, `assertLess`, `assertLessEqual`.
- `assertTrue`, `assertFalse`, `assertIsNone`, `assertIsNotNone`, `assertIsInstance`, `assertNotIsInstance`.
- `assertAlmostEqual` / `assertNotAlmostEqual` with `places` or `delta`.
- `assertRegex` / `assertNotRegex` as `re.search(...)`, adding `import re`.
- `assertRaises` / `assertRaisesRegex` / `assertWarns` / `assertWarnsRegex` as context managers, and the callable form `self.assertRaises(E, f, *args)` as a `with pytest.raises(E):` block. `cm.exception` becomes `cm.value` in the same method.
- `self.fail(msg)` becomes `pytest.fail(msg)`.
- Deprecated aliases: `assertEquals`, `failUnlessEqual`, `assert_`, `failUnless`, `failIf`, `assertRegexpMatches`, `assertRaisesRegexp`, and others.
- The `msg` argument becomes the assert message. Operands that bind looser than the operator are parenthesized, and multi-line arguments are wrapped so the result stays one statement.
- `import pytest` is added after the last top-level import (or after the module docstring) only when it is needed and missing.

Only calls on `self` inside a method whose first parameter is `self` are rewritten. Running it twice changes nothing.

## What it leaves alone

These are reported in the workflow output under `leftForReview`:

- Calls with a comment or a `*args` / `**kwargs` splat inside the arguments.
- Calls that are not whole statements, for example `x = self.assertTrue(y)` or a call inside a lambda.
- `assertCountEqual`, `assertItemsEqual`, `assertDictContainsSubset`, `assertLogs`, `assertNoLogs`. These have no one-line pytest equivalent.
- `with self.assertWarns(W) as cm:` when `cm` is used, because `cm.warning` has no direct pytest name.

It also does not convert `TestCase` classes to plain classes, `setUp`/`tearDown` to fixtures, or `self.subTest` to `parametrize`. `assertAlmostEqual` on two infinities passes in unittest but the rewritten `round(abs(a - b))` raises, so check tests that compare `inf`.

## Validation

Run on two real projects, with their test suites before and after:

| Project | Files changed | Calls rewritten | Left for review | Tests after |
| --- | --- | --- | --- | --- |
| simplejson (main) | 33 | 584 | 3 (1 comment, 2 star-args) | 575 passed, 48 skipped (same as before) |
| python-dateutil (master) | 5 | 798 | 3 (star-args) | 5059 passed, same 8 time zone failures as before |

A second run on both changed no files.

## Development

```bash
pnpm install
pnpm test          # fixtures, plus a second run on each expected output
pnpm check-types
pnpm validate
npx codemod jssg test --callback -l python src/scripts/rewrite-asserts.ts tests/fixtures
```

## License

MIT
