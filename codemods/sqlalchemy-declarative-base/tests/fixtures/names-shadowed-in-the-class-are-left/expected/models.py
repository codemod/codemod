from datetime import date, datetime
from typing import Optional

from sqlalchemy import Column, Date
from sqlalchemy.orm import DeclarativeBase, Mapped, mapped_column


class Base(DeclarativeBase):
    pass


class Event(Base):
    __tablename__ = "events"

    id: Mapped[int] = mapped_column(primary_key=True)
    date = Column(Date)
    starts = Column(Date)
    created: Mapped[Optional[datetime]] = mapped_column(default=datetime.utcnow)
