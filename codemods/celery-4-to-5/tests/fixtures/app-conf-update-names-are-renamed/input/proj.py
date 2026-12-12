from celery import Celery

app = Celery("proj")
app.conf.update(
    CELERY_TASK_SERIALIZER="json",
    CELERYD_PREFETCH_MULTIPLIER=1,
    task_acks_late=True,
)
app.conf.update({"CELERY_ALWAYS_EAGER": True, "BROKER_URL": "memory://"})
