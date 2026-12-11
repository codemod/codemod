import requests
import responses


@responses.activate
def test_fetch():
    responses.add(responses.GET, "http://example.com", json={"a": 1})
    assert requests.get("http://example.com").json() == {"a": 1}
