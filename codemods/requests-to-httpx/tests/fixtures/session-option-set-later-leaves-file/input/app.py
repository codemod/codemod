import requests

session = requests.Session()


def configure(ca_bundle):
    session.verify = ca_bundle


def fetch(url):
    return session.get(url).json()
