from django.utils.encoding import force_text, smart_text


def label(value):
    return force_text(value) + smart_text(value)
