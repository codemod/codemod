from datetime import date, datetime

from sqlalchemy import Column, Date, DateTime, Integer
from sqlalchemy.orm import declarative_base

Base = declarative_base()


class Event(Base):
    __tablename__ = "events"

    id = Column(Integer, primary_key=True)
    date = Column(Date)
    starts = Column(Date)
    created = Column(DateTime, default=datetime.utcnow)
