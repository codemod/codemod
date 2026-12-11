import requests
from requests.adapters import HTTPAdapter

session = requests.Session()
session.mount("https://", HTTPAdapter(max_retries=3))


def fetch(url):
    return session.get(url, timeout=5).json()
