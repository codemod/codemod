import requests


class FlakyTransport:
    def get(self, url):
        raise requests.Timeout("slow")


def fetch(transport, url):
    try:
        return transport.get(url)
    except requests.Timeout:
        return None
