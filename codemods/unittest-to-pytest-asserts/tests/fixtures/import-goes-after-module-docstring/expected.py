"""Tests without imports of their own."""

import pytest


class TestErrors(Base):
    def test_errors(self):
        pytest.fail("unreachable")
