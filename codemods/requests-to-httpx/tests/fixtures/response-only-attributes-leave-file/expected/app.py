import requests


def fetch(url):
    response = requests.get(url)
    if response.apparent_encoding != "utf-8":
        response.encoding = response.apparent_encoding
    return response.text
