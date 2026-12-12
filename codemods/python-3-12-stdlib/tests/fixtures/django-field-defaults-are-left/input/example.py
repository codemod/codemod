from datetime import datetime

from django.db import models


class Post(models.Model):
    published = models.DateTimeField(default=datetime.utcnow)
