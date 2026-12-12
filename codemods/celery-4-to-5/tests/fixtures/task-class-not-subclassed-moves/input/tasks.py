from celery.task import Task


def is_task(obj):
    return isinstance(obj, Task)
