import unittest


class TestErrors(unittest.TestCase):
    def test_errors(self):
        with self.assertRaisesRegex(ValueError, "invalid literal"):
            int("x")
