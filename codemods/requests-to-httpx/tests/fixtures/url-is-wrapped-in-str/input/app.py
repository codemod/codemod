import requests


def final_url(url):
    response = requests.get(url)
    print(f"landed on {response.url}")
    return response.url


def is_https(url):
    return requests.get(url).url.startswith("https://")
