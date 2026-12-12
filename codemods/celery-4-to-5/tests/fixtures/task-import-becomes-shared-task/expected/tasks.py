from celery import shared_task


@shared_task
def add(x, y):
    return x + y


@shared_task(bind=True, max_retries=3)
def fetch(self, url):
    return url
