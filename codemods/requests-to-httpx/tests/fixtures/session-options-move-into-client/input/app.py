import requests

session = requests.Session()
session.verify = "/etc/ssl/internal.pem"
session.trust_env = False
session.proxies = {"http": "http://proxy:3128", "https": "http://proxy:3128"}
session.headers["Accept"] = "application/json"


def fetch(url):
    return session.get(url).json()
