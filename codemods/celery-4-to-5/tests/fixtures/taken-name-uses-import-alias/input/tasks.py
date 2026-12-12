from celery.task import task


@task
def run_all(tasks):
    for task in tasks:
        task.delay()
