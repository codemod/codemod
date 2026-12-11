import unittest


def helper(case):
    case.assertEqual(a, b)


def assertEqual(a, b):
    return a == b


class TestOther(unittest.TestCase):
    def test_other(self):
        other.assertEqual(a, b)
        assertEqual(a, b)
