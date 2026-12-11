import unittest


class TestErrors(unittest.TestCase):
    def test_errors(self):
        with self.assertRaises(ValueError):
            parse("")
        with self.assertRaises(KeyError) as ctx:
            lookup("missing")
        self.assertEqual(ctx.exception.args[0], "missing")
