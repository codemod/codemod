from __future__ import annotations

import datetime

from sqlalchemy import Column, Date, Integer, String
from sqlalchemy.orm import declarative_base

Base = declarative_base()


class Visit(Base):
    __tablename__ = "visits"

    id = Column(Integer, primary_key=True)
    day = Column(Date, default=datetime.date.today)
    note = Column(String(200))
