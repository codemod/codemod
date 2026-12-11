import unittest


class TestTypes(unittest.TestCase):
    def test_types(self):
        self.assertIsInstance(value, (int, float))
        self.assertNotIsInstance(value, str)
