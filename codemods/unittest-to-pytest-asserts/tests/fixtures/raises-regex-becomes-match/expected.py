import unittest
import pytest


class TestErrors(unittest.TestCase):
    def test_errors(self):
        with pytest.raises(ValueError, match="invalid literal"):
            int("x")
