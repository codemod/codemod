import unittest


class ExampleTest(unittest.TestCase):
    def test_parse(self):
        self.assertEqual(parse("1"), 1)
        self.assertRegex("abc", "^a")
        with self.assertRaisesRegex(ValueError, "bad"):
            parse("x")
        self.assertTrue(True)
