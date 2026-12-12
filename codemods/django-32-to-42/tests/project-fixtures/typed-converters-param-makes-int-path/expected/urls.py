from django.urls import path

from . import views

urlpatterns = [
    path("posts/<int:pk>/", views.post),
    path("tokens/<uuid:token>/", views.token),
]
