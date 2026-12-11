import requests


def fetch(url, token):
    response = requests.get(url, params={"q": "x"}, headers={"Authorization": token})
    response.raise_for_status()
    return response.json()


def check(url):
    return requests.head(url).status_code


def send(url, payload):
    return requests.post(url, json=payload, timeout=10)


def custom(url):
    return requests.request("PATCH", url, json={})
