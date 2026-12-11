import requests


def fetch(url):
    try:
        response = requests.get(url, timeout=3)
        response.raise_for_status()
    except requests.exceptions.HTTPError as error:
        return error.response.status_code
    except (requests.ConnectionError, requests.Timeout):
        return None
    except requests.RequestException:
        raise
    try:
        return response.json()
    except requests.JSONDecodeError:
        return {}
