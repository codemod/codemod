import unittest


class TestOrder(unittest.TestCase):
    def test_compare(self):
        assert total == 3
        assert a != b
        assert cache.get("k") is sentinel
        assert first is not second
        assert "id" in payload
        assert "password" not in payload
        assert count > 0
        assert count >= 1
        assert elapsed < limit
        assert elapsed <= limit
        assert got == {"a": 1}
        assert items == [1, 2]
