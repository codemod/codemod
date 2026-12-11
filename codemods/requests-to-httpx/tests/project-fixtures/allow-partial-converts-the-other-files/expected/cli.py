import httpx

from client import fetch


def main(url):
    try:
        print(fetch(url))
    except httpx.TimeoutException:
        print("timed out")
