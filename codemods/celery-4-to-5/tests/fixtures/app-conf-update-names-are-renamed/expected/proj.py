from celery import Celery

app = Celery("proj")
app.conf.update(
    task_serializer="json",
    worker_prefetch_multiplier=1,
    task_acks_late=True,
)
app.conf.update({"task_always_eager": True, "broker_url": "memory://"})
