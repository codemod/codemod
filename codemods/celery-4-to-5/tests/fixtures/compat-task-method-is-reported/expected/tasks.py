from celery import shared_task


@shared_task
def report():
    logger = report.get_logger()
    logger.info("done")
