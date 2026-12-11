import httpx


def download(url, path):
    with httpx.stream("GET", url, follow_redirects=True, timeout=None) as response:
        response.raise_for_status()
        with open(path, "wb") as out:
            for chunk in response.iter_bytes(chunk_size=8192):
                out.write(chunk)


def lines(url):
    with httpx.stream("GET", url, follow_redirects=True, timeout=None) as response:
        for line in response.iter_lines():
            print(line)
