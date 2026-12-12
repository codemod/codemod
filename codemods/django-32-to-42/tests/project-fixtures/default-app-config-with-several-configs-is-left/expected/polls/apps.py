from django.apps import AppConfig


class PollsConfig(AppConfig):
    name = "polls"


class PollsAdminConfig(PollsConfig):
    verbose_name = "Polls (admin)"
