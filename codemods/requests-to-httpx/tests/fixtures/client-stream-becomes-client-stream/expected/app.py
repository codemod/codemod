import httpx


def download(url, path):
    with httpx.Client(follow_redirects=True, timeout=None) as session:
        with session.stream("GET", url, timeout=30) as response:
            with open(path, "wb") as out:
                for chunk in response.iter_bytes(chunk_size=None):
                    out.write(chunk)
