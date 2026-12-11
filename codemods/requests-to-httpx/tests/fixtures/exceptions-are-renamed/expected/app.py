import json
import httpx


def fetch(url):
    try:
        response = httpx.get(url, timeout=3, follow_redirects=True)
        response.raise_for_status()
    except httpx.HTTPStatusError as error:
        return error.response.status_code
    except (httpx.NetworkError, httpx.TimeoutException):
        return None
    except httpx.HTTPError:
        raise
    try:
        return response.json()
    except json.JSONDecodeError:
        return {}
