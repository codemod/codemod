from celery import Celery, shared_task

app = Celery("proj")
app.config_from_object("celeryconfig")
app.conf.update(task_always_eager=True, broker_url="memory://")


@shared_task
def add(x, y):
    return x + y
