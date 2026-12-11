import httpx


def healthy(url):
    response = httpx.get(url, follow_redirects=True, timeout=None)
    if response.is_error:
        return False
    return not response.is_error


def summary(url):
    response = httpx.get(url, follow_redirects=True, timeout=None)
    return {"ok": (not response.is_error), "reason": response.reason_phrase}
