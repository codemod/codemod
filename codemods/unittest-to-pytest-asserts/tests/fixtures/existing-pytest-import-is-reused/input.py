import unittest

import pytest


class TestErrors(unittest.TestCase):
    def test_errors(self):
        with self.assertRaises(ValueError):
            parse("")
