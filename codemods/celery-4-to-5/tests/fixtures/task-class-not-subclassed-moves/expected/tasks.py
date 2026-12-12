from celery import Task


def is_task(obj):
    return isinstance(obj, Task)
