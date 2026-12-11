import requests

from client import fetch


def main(url):
    try:
        print(fetch(url))
    except requests.Timeout:
        print("timed out")
