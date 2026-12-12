from django.db import models
from django.utils.translation import gettext, ngettext


class Basket(models.Model):
    def label(self, count):
        return gettext("Basket") + ngettext("%d item", "%d items", count) % count
