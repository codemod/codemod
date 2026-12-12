import unittest


class ExampleTest(unittest.TestCase):
    def test_parse(self):
        self.assertEquals(parse("1"), 1)
        self.assertRegexpMatches("abc", "^a")
        with self.assertRaisesRegexp(ValueError, "bad"):
            parse("x")
        self.assert_(True)
