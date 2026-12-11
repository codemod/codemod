import requests


def fetch_all(urls):
    with requests.Session() as session:
        session.headers.update({"User-Agent": "demo"})
        return [session.get(url).text for url in urls]


class Api:
    def __init__(self, base):
        self.base = base
        self.session = requests.Session()
        self.session.auth = ("user", "pass")

    def item(self, key):
        return self.session.get(f"{self.base}/items/{key}", timeout=5).json()

    def exists(self, key):
        return self.session.head(f"{self.base}/items/{key}").status_code == 200

    def close(self):
        self.session.close()
