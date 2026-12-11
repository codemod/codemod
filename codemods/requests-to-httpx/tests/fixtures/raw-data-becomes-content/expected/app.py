import json

import httpx


def upload(url, text, record, form):
    httpx.post(url, content=text.encode("utf-8"), follow_redirects=True, timeout=None)
    httpx.post(url, content=json.dumps(record), headers={"Content-Type": "application/json"}, follow_redirects=True, timeout=None)
    httpx.post(url, data=form, follow_redirects=True, timeout=None)
