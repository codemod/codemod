def next_url(request, url):
    from django.utils.http import is_safe_url

    if is_safe_url(url, allowed_hosts={request.get_host()}):
        return url
    return "/"


def quoted(path):
    from django.utils.http import urlquote

    return urlquote(path)
