from datetime import UTC, datetime

from sqlalchemy import Column, DateTime


def touch(record):
    record.seen = datetime.now(UTC)


def expires(seconds):
    return datetime.fromtimestamp(seconds, UTC)


updated = Column(DateTime(timezone=True), onupdate=lambda: datetime.now(UTC))
