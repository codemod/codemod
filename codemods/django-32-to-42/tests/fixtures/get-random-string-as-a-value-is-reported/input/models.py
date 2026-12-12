from django.db import models
from django.utils.crypto import get_random_string


class Invite(models.Model):
    code = models.CharField(max_length=12, default=get_random_string)
