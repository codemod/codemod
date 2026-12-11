import httpx


def location(url):
    response = httpx.get(url, follow_redirects=False, timeout=None)
    return response.headers["location"]


def follow_head(url):
    return httpx.head(url, follow_redirects=True, timeout=None)
