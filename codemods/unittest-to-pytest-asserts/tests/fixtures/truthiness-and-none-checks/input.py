import unittest


class TestFlags(unittest.TestCase):
    def test_flags(self):
        self.assertTrue(user.is_active)
        self.assertFalse(user.is_staff)
        self.assertIsNone(user.deleted_at)
        self.assertIsNotNone(user.created_at)
