from django.conf.urls import url

from . import views

urlpatterns = [
    url(r"^posts/(?P<pk>\d+)/$", views.post),
]
