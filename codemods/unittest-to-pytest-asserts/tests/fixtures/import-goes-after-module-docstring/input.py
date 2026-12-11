"""Tests without imports of their own."""


class TestErrors(Base):
    def test_errors(self):
        self.fail("unreachable")
