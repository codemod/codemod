import httpx


def final_url(url):
    response = httpx.get(url, follow_redirects=True, timeout=None)
    print(f"landed on {response.url}")
    return str(response.url)


def is_https(url):
    return str(httpx.get(url, follow_redirects=True, timeout=None).url).startswith("https://")
