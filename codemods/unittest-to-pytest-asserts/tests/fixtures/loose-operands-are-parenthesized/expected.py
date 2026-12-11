import unittest


class TestPrecedence(unittest.TestCase):
    def test_precedence(self):
        assert (a or b) == c
        assert (x if flag else y) == 1
        assert (a < b) == True
        assert not (a and b)
        assert not a == b
        assert any(x for x in items)
