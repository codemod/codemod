from datetime import datetime

from sqlalchemy import Column, DateTime


def touch(record):
    record.seen = datetime.utcnow()


def expires(seconds):
    return datetime.utcfromtimestamp(seconds)


updated = Column(DateTime(timezone=True), onupdate=datetime.utcnow)
