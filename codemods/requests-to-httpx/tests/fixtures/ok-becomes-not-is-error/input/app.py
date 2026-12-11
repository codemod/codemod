import requests


def healthy(url):
    response = requests.get(url)
    if not response.ok:
        return False
    return response.ok


def summary(url):
    response = requests.get(url)
    return {"ok": response.ok, "reason": response.reason}
