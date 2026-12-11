import requests


def download(url, path):
    with requests.Session() as session:
        with session.get(url, stream=True, timeout=30) as response:
            with open(path, "wb") as out:
                for chunk in response.iter_content(chunk_size=None):
                    out.write(chunk)
