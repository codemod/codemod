from sqlalchemy import (
    Column, Date, DateTime, ForeignKey, Integer, String, Time
)
from sqlalchemy.orm import (
    declarative_base,
    relationship,
)

Base = declarative_base()


class Shift(Base):
    __tablename__ = "shifts"

    id = Column(Integer, primary_key=True)
    day = Column(Date)
    starts = Column(Time)
    logged = Column(DateTime)
    worker_id = Column(Integer, ForeignKey("workers.id"))
    label = Column(String(40))


class Worker(Base):
    __tablename__ = "workers"

    id = Column(Integer, primary_key=True)
    shifts = relationship(Shift)
