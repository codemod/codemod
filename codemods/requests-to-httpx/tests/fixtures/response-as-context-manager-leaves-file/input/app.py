import requests


def fetch(url):
    with requests.get(url) as response:
        return response.text
