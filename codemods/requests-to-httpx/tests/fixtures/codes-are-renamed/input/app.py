import requests


def found(url):
    response = requests.get(url)
    return response.status_code == requests.codes.ok


def missing(url):
    return requests.get(url).status_code == requests.codes.not_found
