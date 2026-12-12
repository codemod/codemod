import asyncore
import imp
import unittest


class ExampleTest(unittest.TestCase):
    def test_subset(self):
        self.assertDictContainsSubset({"a": 1}, {"a": 1, "b": 2})


module = imp.load_source("plugin", "plugin.py")
