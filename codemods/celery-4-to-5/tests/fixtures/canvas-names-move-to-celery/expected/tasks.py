from celery import Celery, chord, group, signature

app = Celery("proj")


def fan_out(items):
    return chord(group(signature("proj.add", (i, i)) for i in items))(signature("proj.total"))
