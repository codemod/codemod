import unittest


class TestPrecedence(unittest.TestCase):
    def test_precedence(self):
        self.assertEqual(a or b, c)
        self.assertEqual(x if flag else y, 1)
        self.assertEqual(a < b, True)
        self.assertFalse(a and b)
        self.assertFalse(a == b)
        self.assertTrue(any(x for x in items))
