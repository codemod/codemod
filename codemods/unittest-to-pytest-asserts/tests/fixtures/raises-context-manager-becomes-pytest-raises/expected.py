import unittest
import pytest


class TestErrors(unittest.TestCase):
    def test_errors(self):
        with pytest.raises(ValueError):
            parse("")
        with pytest.raises(KeyError) as ctx:
            lookup("missing")
        assert ctx.value.args[0] == "missing"
