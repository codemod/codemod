import urllib.request


def fetch(url):
    with urllib.request.urlopen(url) as response:
        return response.read()
