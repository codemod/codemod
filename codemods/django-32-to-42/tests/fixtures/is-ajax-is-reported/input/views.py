from django.http import JsonResponse


def save(request):
    if request.is_ajax():
        return JsonResponse({"ok": True})
