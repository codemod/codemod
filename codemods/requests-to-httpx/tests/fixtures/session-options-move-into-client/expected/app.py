import httpx

session = httpx.Client(follow_redirects=True, timeout=None, verify="/etc/ssl/internal.pem", trust_env=False, proxy="http://proxy:3128")
session.headers["Accept"] = "application/json"


def fetch(url):
    return session.get(url).json()
