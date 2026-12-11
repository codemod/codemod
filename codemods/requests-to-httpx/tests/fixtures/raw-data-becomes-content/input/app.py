import json

import requests


def upload(url, text, record, form):
    requests.post(url, data=text.encode("utf-8"))
    requests.post(url, data=json.dumps(record), headers={"Content-Type": "application/json"})
    requests.post(url, data=form)
