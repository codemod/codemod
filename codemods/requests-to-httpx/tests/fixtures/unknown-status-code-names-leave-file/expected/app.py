import requests


def teapot(url):
    return requests.get(url).status_code == requests.codes.teapot
