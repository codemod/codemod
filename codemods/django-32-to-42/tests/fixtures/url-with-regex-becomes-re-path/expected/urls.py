from django.urls import re_path

from . import views

urlpatterns = [
    re_path(r"^archive/(?P<year>[0-9]{4})/$", views.archive),
    re_path(r"^(\w+)/$", views.page),
    re_path(r"^legacy", views.legacy),
]
