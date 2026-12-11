from unittest import mock

import app


def test_fetch():
    with mock.patch("app.requests.get") as get:
        get.return_value.json.return_value = {"a": 1}
        assert app.fetch("http://example.com") == {"a": 1}
