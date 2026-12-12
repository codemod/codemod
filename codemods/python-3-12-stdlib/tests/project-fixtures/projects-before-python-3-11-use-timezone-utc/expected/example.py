import datetime as dt
from datetime import datetime, timezone


def stamps():
    return datetime.now(timezone.utc).replace(tzinfo=None), dt.datetime.fromtimestamp(0, dt.timezone.utc).replace(tzinfo=None)
