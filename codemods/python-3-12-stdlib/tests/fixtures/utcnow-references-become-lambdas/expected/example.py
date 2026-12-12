import datetime

from sqlalchemy import Column, DateTime

from .db import Base


class Event(Base):
    __tablename__ = "events"
    created = Column(DateTime, default=lambda: datetime.datetime.now(datetime.UTC).replace(tzinfo=None))
    updated = Column(DateTime, onupdate=lambda: datetime.datetime.now(datetime.UTC).replace(tzinfo=None))


clock = lambda: datetime.datetime.now(datetime.UTC).replace(tzinfo=None)
parse = lambda timestamp: datetime.datetime.fromtimestamp(timestamp, datetime.UTC).replace(tzinfo=None)
