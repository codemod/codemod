import requests


def location(url):
    response = requests.get(url, allow_redirects=False)
    return response.headers["location"]


def follow_head(url):
    return requests.head(url, allow_redirects=True)
