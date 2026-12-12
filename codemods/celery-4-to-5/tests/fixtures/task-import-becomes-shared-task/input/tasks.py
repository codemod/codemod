from celery.task import task


@task
def add(x, y):
    return x + y


@task(bind=True, max_retries=3)
def fetch(self, url):
    return url
