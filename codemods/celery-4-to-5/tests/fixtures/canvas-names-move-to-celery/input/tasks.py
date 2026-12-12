from celery import Celery
from celery.task import chord, group, subtask

app = Celery("proj")


def fan_out(items):
    return chord(group(subtask("proj.add", (i, i)) for i in items))(subtask("proj.total"))
