from django.conf.urls import url

from . import views

urlpatterns = [
    url(r"^posts/(?P<pk>[0-9]+)/$", views.post),
    url(r"^tokens/(?P<token>[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12})/$", views.token),
]
