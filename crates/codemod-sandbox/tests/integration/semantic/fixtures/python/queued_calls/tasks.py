from celery import shared_task


@shared_task
def send_tactical_report(incident_id, channel="ops"):
    return incident_id


@shared_task
def archive(record_id):
    return record_id
