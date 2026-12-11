import httpx


def found(url):
    response = httpx.get(url, follow_redirects=True, timeout=None)
    return response.status_code == httpx.codes.ok


def missing(url):
    return httpx.get(url, follow_redirects=True, timeout=None).status_code == httpx.codes.not_found
