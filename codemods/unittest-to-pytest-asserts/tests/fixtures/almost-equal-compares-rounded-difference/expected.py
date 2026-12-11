import unittest


class TestFloats(unittest.TestCase):
    def test_floats(self):
        assert round(abs(ratio - 0.3333333), 7) == 0
        assert round(abs(ratio - 0.33), 2) == 0
        assert round(abs(ratio - 0.33), 2) == 0
        assert abs(price - 9.99) <= 0.01
        assert round(abs(a - b), 7) != 0
