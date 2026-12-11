import requests


def download(url, path):
    with requests.get(url, stream=True) as response:
        response.raise_for_status()
        with open(path, "wb") as out:
            for chunk in response.iter_content(chunk_size=8192):
                out.write(chunk)


def lines(url):
    with requests.get(url, stream=True) as response:
        for line in response.iter_lines(decode_unicode=True):
            print(line)
