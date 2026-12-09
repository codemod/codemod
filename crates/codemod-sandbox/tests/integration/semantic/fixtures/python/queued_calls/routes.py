from celery import chain
from fastapi import BackgroundTasks
from tasks import archive, send_tactical_report


async def report(incident, chan, background_tasks: BackgroundTasks):
    rid = incident.id
    send_tactical_report.delay(rid)
    send_tactical_report.apply_async((rid,), {"channel": chan}, countdown=5)
    background_tasks.add_task(archive, incident.key)
    chain(send_tactical_report.s(incident.ref), archive.si(incident.ref))()
    archive(incident.direct)


def pick(pg, table, n):
    if pg:
        sql = f"SELECT * FROM {table}"
    else:
        sql = f"SELECT * FROM `{table}`"
    sql += " LIMIT 10"
    if n:
        return sql
    return None
