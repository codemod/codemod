import enum

from sqlalchemy import Column, Enum, Integer
from sqlalchemy.orm import declarative_base

Base = declarative_base()


class Status(enum.Enum):
    open = "open"
    closed = "closed"


class Ticket(Base):
    __tablename__ = "tickets"

    id = Column(Integer, primary_key=True)
    status = Column(Enum(Status), nullable=False, default=Status.open)
    priority = Column(Enum("low", "high", name="priority"))
