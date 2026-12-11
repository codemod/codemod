import unittest


class TestText(unittest.TestCase):
    def test_text(self):
        self.assertRegex(output, r"^\d+ items$")
        self.assertNotRegex(output, "error")
