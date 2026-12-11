import unittest


class TestLegacy(unittest.TestCase):
    def test_aliases(self):
        self.assertEquals(a, b)
        self.assertNotEquals(a, c)
        self.assert_(ready)
        self.failUnless(ready)
        self.failIf(broken)
        self.failUnlessEqual(x, y)
