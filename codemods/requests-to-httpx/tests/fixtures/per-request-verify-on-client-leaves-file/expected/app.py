import requests

session = requests.Session()


def fetch(url):
    return session.get(url, verify=False).text
