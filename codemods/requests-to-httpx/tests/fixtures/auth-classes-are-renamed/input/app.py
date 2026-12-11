import requests
from requests.auth import HTTPDigestAuth


def fetch(url, user, password):
    basic = requests.get(url, auth=requests.auth.HTTPBasicAuth(user, password))
    digest = requests.get(url, auth=HTTPDigestAuth(user, password))
    return basic.text, digest.text
