from django.db.models import CharField, Model, NullBooleanField


class Survey(Model):
    title = CharField(max_length=100)
    answered = NullBooleanField()
