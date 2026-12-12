from celery.utils.encoding import safe_str


def label(value):
    return safe_str(value)
