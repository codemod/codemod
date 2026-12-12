from celery import task


@task.periodic_task(run_every=60)
def tick():
    pass
