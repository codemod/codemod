import requests


def fetch(url):
    try:
        return requests.get(url, timeout=1).text
    except requests.RequestException as error:
        return error.response
