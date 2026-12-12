from celery import Celery

app = Celery("proj")
app.conf.CELERY_ALWAYS_EAGER = True
app.conf["BROKER_URL"] = "memory://"
print(app.conf.CELERYD_CONCURRENCY)
