import requests


def search(url, query):
    return requests.get(url, json={"query": query}).json()
