import requests


def send(url) -> "requests.Response":
    return requests.post(url)
