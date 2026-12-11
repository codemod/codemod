import unittest


class TestFlags(unittest.TestCase):
    def test_flags(self):
        assert user.is_active
        assert not user.is_staff
        assert user.deleted_at is None
        assert user.created_at is not None
