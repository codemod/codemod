import httpx


def fetch_all(urls):
    with httpx.Client(follow_redirects=True, timeout=None) as session:
        session.headers.update({"User-Agent": "demo"})
        return [session.get(url).text for url in urls]


class Api:
    def __init__(self, base):
        self.base = base
        self.session = httpx.Client(follow_redirects=True, timeout=None)
        self.session.auth = ("user", "pass")

    def item(self, key):
        return self.session.get(f"{self.base}/items/{key}", timeout=5).json()

    def exists(self, key):
        return self.session.head(f"{self.base}/items/{key}", follow_redirects=False).status_code == 200

    def close(self):
        self.session.close()
