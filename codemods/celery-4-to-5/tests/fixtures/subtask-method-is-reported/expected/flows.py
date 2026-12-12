from celery import shared_task


@shared_task
def add(x, y):
    return x + y


def later():
    return add.subtask((1, 2), countdown=10)
