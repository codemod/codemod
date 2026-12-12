from celery import shared_task as task


@task
def run_all(tasks):
    for task in tasks:
        task.delay()
