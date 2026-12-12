from django.urls import include, path, re_path
from django.utils.translation import gettext_lazy as _

from . import views

urlpatterns = [
    path("", views.index, name=_("index")),
    re_path(r"^(?P<year>[0-9]{4})/$", views.archive),
    path("blog/", include("blog.urls")),
]
