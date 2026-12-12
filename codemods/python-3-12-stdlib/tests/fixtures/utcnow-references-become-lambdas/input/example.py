import datetime

from sqlalchemy import Column, DateTime

from .db import Base


class Event(Base):
    __tablename__ = "events"
    created = Column(DateTime, default=datetime.datetime.utcnow)
    updated = Column(DateTime, onupdate=datetime.datetime.utcnow)


clock = datetime.datetime.utcnow
parse = datetime.datetime.utcfromtimestamp
