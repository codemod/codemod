from datetime import datetime, timezone

import pytz


def stamps():
    first = datetime.utcnow().replace(tzinfo=timezone.utc)
    second = pytz.utc.localize(datetime.utcnow())
    third = datetime.utcfromtimestamp(0).replace(tzinfo=pytz.utc)
    return first, second, third
