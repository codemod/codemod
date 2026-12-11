import unittest
import pytest


class TestFlow(unittest.TestCase):
    def test_flow(self):
        if not ready:
            pytest.fail("never became ready")
