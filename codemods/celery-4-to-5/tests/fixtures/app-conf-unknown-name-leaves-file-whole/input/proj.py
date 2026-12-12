from celery import Celery

app = Celery("proj")
app.conf.update(CELERY_ALWAYS_EAGER=True, CELERY_CUSTOM_FLAG="on")
