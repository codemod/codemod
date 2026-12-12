import datetime


def from_unix(seconds: float) -> datetime.datetime:
    return datetime.datetime.utcfromtimestamp(seconds)
