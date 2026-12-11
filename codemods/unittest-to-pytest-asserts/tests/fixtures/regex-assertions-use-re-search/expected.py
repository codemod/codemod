import unittest
import re


class TestText(unittest.TestCase):
    def test_text(self):
        assert re.search(r"^\d+ items$", output)
        assert not re.search("error", output)
