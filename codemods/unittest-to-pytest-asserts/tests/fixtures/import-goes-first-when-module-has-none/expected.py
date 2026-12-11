# helpers for the user tests
import pytest

class TestUser(TestCase):
    def test_rename(self):
        assert user.name == "Ada"
        with pytest.raises(ValueError):
            user.rename("")
