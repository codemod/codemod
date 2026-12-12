import datetime
from typing import Optional

from sqlalchemy import (
    ForeignKey, Integer, String
)
from sqlalchemy.orm import (
    DeclarativeBase,
    Mapped,
    mapped_column,
    relationship,
)


class Base(DeclarativeBase):
    pass


class Shift(Base):
    __tablename__ = "shifts"

    id: Mapped[int] = mapped_column(primary_key=True)
    day: Mapped[Optional[datetime.date]] = mapped_column()
    starts: Mapped[Optional[datetime.time]] = mapped_column()
    logged: Mapped[Optional[datetime.datetime]] = mapped_column()
    worker_id: Mapped[Optional[int]] = mapped_column(Integer, ForeignKey("workers.id"))
    label: Mapped[Optional[str]] = mapped_column(String(40))


class Worker(Base):
    __tablename__ = "workers"

    id: Mapped[int] = mapped_column(primary_key=True)
    shifts = relationship(Shift)
