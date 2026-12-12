from django.utils.translation import ugettext


def gettext(message):
    return message.upper()


def title():
    return ugettext("Title")
