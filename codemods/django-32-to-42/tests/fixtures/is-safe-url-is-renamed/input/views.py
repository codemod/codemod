from django.utils.http import is_safe_url


def next_url(request):
    url = request.GET.get("next")
    if is_safe_url(url, allowed_hosts={request.get_host()}):
        return url
    return "/"
