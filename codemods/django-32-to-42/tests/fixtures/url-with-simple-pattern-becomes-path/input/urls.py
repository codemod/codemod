from django.conf.urls import url

from . import views

urlpatterns = [
    url(r"^$", views.index, name="index"),
    url(r"^about/$", views.about, name="about"),
    url(r"^articles/(?P<slug>[-a-zA-Z0-9_]+)/$", views.article, name="article"),
    url(r"^files/(?P<name>[^/]+)/$", views.file),
]
