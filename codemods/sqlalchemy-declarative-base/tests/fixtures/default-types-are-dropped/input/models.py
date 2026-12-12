from sqlalchemy import Boolean, Column, Date, DateTime, Float, Integer, LargeBinary, Numeric, String, Time
from sqlalchemy.orm import declarative_base

Base = declarative_base()


class Reading(Base):
    __tablename__ = "readings"

    id = Column(Integer, primary_key=True)
    label = Column(String, nullable=False)
    valid = Column(Boolean)
    taken_at = Column(DateTime())
    day = Column(Date)
    hour = Column(Time)
    value = Column(Float)
    price = Column(Numeric)
    raw = Column(LargeBinary)
