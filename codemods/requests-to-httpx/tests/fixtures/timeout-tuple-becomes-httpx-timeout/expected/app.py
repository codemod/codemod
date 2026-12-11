import httpx


def fetch(url):
    return httpx.get(url, timeout=httpx.Timeout(27, connect=3.05), follow_redirects=True).text


TIMEOUT = (3.05, 27)


def fetch_configured(url):
    return httpx.get(url, timeout=httpx.Timeout(TIMEOUT[1], connect=TIMEOUT[0]) if isinstance(TIMEOUT, tuple) else TIMEOUT, follow_redirects=True).text
