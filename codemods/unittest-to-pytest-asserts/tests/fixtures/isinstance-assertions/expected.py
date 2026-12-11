import unittest


class TestTypes(unittest.TestCase):
    def test_types(self):
        assert isinstance(value, (int, float))
        assert not isinstance(value, str)
