from django.conf.urls import url

from . import views

route = url
urlpatterns = [route(r"^$", views.index)]
