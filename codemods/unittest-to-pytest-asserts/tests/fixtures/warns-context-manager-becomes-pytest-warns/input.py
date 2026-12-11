import unittest


class TestWarnings(unittest.TestCase):
    def test_warnings(self):
        with self.assertWarns(DeprecationWarning):
            old_api()
        with self.assertWarns(DeprecationWarning) as cm:
            old_api()
        self.assertIn("old_api", str(cm.warning))
