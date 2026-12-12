from django.utils.http import urlencode
from urllib.parse import quote, unquote_plus


def link(path, query):
    return quote(path) + "?" + urlencode(query) + unquote_plus("a+b")
