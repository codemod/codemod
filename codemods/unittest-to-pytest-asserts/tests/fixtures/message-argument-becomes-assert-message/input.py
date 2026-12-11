import unittest


class TestMessages(unittest.TestCase):
    def test_messages(self):
        self.assertEqual(a, b, "a should equal b")
        self.assertTrue(ok, msg=f"failed for {case}")
