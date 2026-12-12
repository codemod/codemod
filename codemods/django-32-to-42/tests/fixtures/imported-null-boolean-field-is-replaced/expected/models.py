from django.db.models import BooleanField, CharField, Model


class Survey(Model):
    title = CharField(max_length=100)
    answered = BooleanField(null=True, blank=True)
