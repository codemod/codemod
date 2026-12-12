from celery.task import task


@task
def report():
    logger = report.get_logger()
    logger.info("done")
