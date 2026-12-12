from django.utils.http import urlencode, urlquote, urlunquote_plus


def link(path, query):
    return urlquote(path) + "?" + urlencode(query) + urlunquote_plus("a+b")
