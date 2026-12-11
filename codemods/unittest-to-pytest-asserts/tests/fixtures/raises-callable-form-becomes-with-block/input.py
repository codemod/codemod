import unittest


class TestErrors(unittest.TestCase):
    def test_errors(self):
        self.assertRaises(ZeroDivisionError, divide, 1, 0)
        self.assertRaisesRegex(ValueError, "bad", parse, "x", strict=True)
        if strict:
            self.assertRaises(TypeError, coerce)
