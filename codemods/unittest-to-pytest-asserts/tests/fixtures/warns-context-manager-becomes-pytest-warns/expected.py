import unittest
import pytest


class TestWarnings(unittest.TestCase):
    def test_warnings(self):
        with pytest.warns(DeprecationWarning):
            old_api()
        with self.assertWarns(DeprecationWarning) as cm:
            old_api()
        assert "old_api" in str(cm.warning)
