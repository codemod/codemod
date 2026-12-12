import celery
from celery import Task, shared_task


class BaseTask(Task):
    abstract = True


@shared_task(base=BaseTask)
def reap():
    pass


@celery.shared_task
def ping():
    return "pong"
