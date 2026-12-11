import requests


def download(url):
    response = requests.get(url, stream=True)
    return response.iter_content(1024)
