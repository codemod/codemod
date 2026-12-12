def next_url(request, url):
    from django.utils.http import url_has_allowed_host_and_scheme as is_safe_url

    if is_safe_url(url, allowed_hosts={request.get_host()}):
        return url
    return "/"


def quoted(path):
    from urllib.parse import quote as urlquote

    return urlquote(path)
