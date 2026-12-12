from django.utils.http import url_has_allowed_host_and_scheme


def next_url(request):
    url = request.GET.get("next")
    if url_has_allowed_host_and_scheme(url, allowed_hosts={request.get_host()}):
        return url
    return "/"
