# helpers for the user tests
class TestUser(TestCase):
    def test_rename(self):
        self.assertEqual(user.name, "Ada")
        with self.assertRaises(ValueError):
            user.rename("")
