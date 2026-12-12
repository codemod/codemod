from datetime import datetime, timezone

import pytz


def stamps():
    first = datetime.now(timezone.utc)
    second = datetime.now(pytz.utc)
    third = datetime.fromtimestamp(0, pytz.utc)
    return first, second, third
