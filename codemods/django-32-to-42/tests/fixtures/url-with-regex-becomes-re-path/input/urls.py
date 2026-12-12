from django.conf.urls import url

from . import views

urlpatterns = [
    url(r"^archive/(?P<year>[0-9]{4})/$", views.archive),
    url(r"^(\w+)/$", views.page),
    url(r"^legacy", views.legacy),
]
