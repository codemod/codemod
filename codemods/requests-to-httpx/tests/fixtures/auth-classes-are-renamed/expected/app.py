import httpx
from httpx import DigestAuth


def fetch(url, user, password):
    basic = httpx.get(url, auth=httpx.BasicAuth(user, password), follow_redirects=True, timeout=None)
    digest = httpx.get(url, auth=DigestAuth(user, password), follow_redirects=True, timeout=None)
    return basic.text, digest.text
