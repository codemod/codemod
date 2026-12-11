import unittest


class TestLong(unittest.TestCase):
    def test_long(self):
        self.assertEqual(
            render(template, context),
            "expected output",
        )
