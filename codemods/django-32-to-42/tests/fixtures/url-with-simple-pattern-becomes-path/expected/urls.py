from django.urls import path

from . import views

urlpatterns = [
    path("", views.index, name="index"),
    path("about/", views.about, name="about"),
    path("articles/<slug:slug>/", views.article, name="article"),
    path("files/<str:name>/", views.file),
]
