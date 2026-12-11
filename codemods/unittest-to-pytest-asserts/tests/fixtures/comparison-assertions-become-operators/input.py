import unittest


class TestOrder(unittest.TestCase):
    def test_compare(self):
        self.assertEqual(total, 3)
        self.assertNotEqual(a, b)
        self.assertIs(cache.get("k"), sentinel)
        self.assertIsNot(first, second)
        self.assertIn("id", payload)
        self.assertNotIn("password", payload)
        self.assertGreater(count, 0)
        self.assertGreaterEqual(count, 1)
        self.assertLess(elapsed, limit)
        self.assertLessEqual(elapsed, limit)
        self.assertDictEqual(got, {"a": 1})
        self.assertListEqual(items, [1, 2])
