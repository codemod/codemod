import httpx


def send(url) -> "httpx.Response":
    return httpx.post(url, follow_redirects=True, timeout=None)
