from django.db import models


class Survey(models.Model):
    answered = models.NullBooleanField()
    approved = models.NullBooleanField(default=None, help_text="Set by staff")
    reviewed = models.NullBooleanField(
        "reviewed",
        null=True,
        db_index=True,
    )
