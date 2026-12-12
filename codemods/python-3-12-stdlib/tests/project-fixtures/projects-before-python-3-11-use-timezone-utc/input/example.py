import datetime as dt
from datetime import datetime


def stamps():
    return datetime.utcnow(), dt.datetime.utcfromtimestamp(0)
