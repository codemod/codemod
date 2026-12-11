from httpx import Client, HTTPStatusError, NetworkError as ConnError, get


def fetch(url):
    try:
        response = get(url, follow_redirects=True, timeout=None)
        response.raise_for_status()
    except HTTPStatusError:
        return None
    except ConnError:
        return None
    return response.text


def client() -> Client:
    return Client(follow_redirects=True, timeout=None)
