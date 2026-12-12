from django.utils.translation import gettext as ugettext


def gettext(message):
    return message.upper()


def title():
    return ugettext("Title")
