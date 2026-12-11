import requests


def fetch(url):
    return requests.get(url, timeout=(3.05, 27)).text


TIMEOUT = (3.05, 27)


def fetch_configured(url):
    return requests.get(url, timeout=TIMEOUT).text
