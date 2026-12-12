from django.db import models
from django.utils.translation import ugettext, ungettext


class Basket(models.Model):
    def label(self, count):
        return ugettext("Basket") + ungettext("%d item", "%d items", count) % count
