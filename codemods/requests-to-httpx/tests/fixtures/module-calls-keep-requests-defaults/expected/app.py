import httpx


def fetch(url, token):
    response = httpx.get(url, params={"q": "x"}, headers={"Authorization": token}, follow_redirects=True, timeout=None)
    response.raise_for_status()
    return response.json()


def check(url):
    return httpx.head(url, timeout=None).status_code


def send(url, payload):
    return httpx.post(url, json=payload, timeout=10, follow_redirects=True)


def custom(url):
    return httpx.request("PATCH", url, json={}, follow_redirects=True, timeout=None)
