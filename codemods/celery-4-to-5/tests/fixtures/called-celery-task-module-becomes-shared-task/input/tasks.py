import celery
from celery import Task, task


class BaseTask(Task):
    abstract = True


@task(base=BaseTask)
def reap():
    pass


@celery.task
def ping():
    return "pong"
