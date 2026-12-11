from requests import HTTPError, Session, get
from requests.exceptions import ConnectionError as ConnError


def fetch(url):
    try:
        response = get(url)
        response.raise_for_status()
    except HTTPError:
        return None
    except ConnError:
        return None
    return response.text


def client() -> Session:
    return Session()
