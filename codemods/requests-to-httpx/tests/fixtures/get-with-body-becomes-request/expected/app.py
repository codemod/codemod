import httpx


def search(url, query):
    return httpx.request("GET", url, json={"query": query}, follow_redirects=True, timeout=None).json()
