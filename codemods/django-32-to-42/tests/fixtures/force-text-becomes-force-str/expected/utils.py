from django.utils.encoding import force_str, smart_str


def label(value):
    return force_str(value) + smart_str(value)
