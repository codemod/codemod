import unittest


class TestFloats(unittest.TestCase):
    def test_floats(self):
        self.assertAlmostEqual(ratio, 0.3333333)
        self.assertAlmostEqual(ratio, 0.33, places=2)
        self.assertAlmostEqual(ratio, 0.33, 2)
        self.assertAlmostEqual(price, 9.99, delta=0.01)
        self.assertNotAlmostEqual(a, b)
