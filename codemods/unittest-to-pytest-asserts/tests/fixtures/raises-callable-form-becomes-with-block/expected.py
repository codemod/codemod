import unittest
import pytest


class TestErrors(unittest.TestCase):
    def test_errors(self):
        with pytest.raises(ZeroDivisionError):
            divide(1, 0)
        with pytest.raises(ValueError, match="bad"):
            parse("x", strict=True)
        if strict:
            with pytest.raises(TypeError):
                coerce()
