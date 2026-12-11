import requests


def fetch(url):
    with requests.get(url, stream=True) as response:
        return response.content
