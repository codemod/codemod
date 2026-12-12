from celery import Celery

app = Celery("proj")
app.conf.task_always_eager = True
app.conf["broker_url"] = "memory://"
print(app.conf.worker_concurrency)
