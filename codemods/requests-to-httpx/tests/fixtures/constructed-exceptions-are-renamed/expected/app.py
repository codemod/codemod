import httpx


class FlakyTransport:
    def get(self, url):
        raise httpx.TimeoutException("slow")


def fetch(transport, url):
    try:
        return transport.get(url)
    except httpx.TimeoutException:
        return None
