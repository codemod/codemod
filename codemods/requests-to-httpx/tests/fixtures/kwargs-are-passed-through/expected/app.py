import httpx


def fetch(url, **kwargs):
    return httpx.get(url, **{"follow_redirects": True, "timeout": None, **kwargs})
