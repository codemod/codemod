from django.db import models


class Survey(models.Model):
    answered = models.BooleanField(null=True, blank=True)
    approved = models.BooleanField(default=None, help_text="Set by staff", null=True, blank=True)
    reviewed = models.BooleanField(
        "reviewed",
        db_index=True,
        null=True,
        blank=True,
    )
