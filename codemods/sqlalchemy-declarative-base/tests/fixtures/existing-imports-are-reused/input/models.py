import datetime as dt
from decimal import Decimal
from typing import List

from sqlalchemy import Column, Date, DateTime, Integer, Numeric
from sqlalchemy.orm import declarative_base

Base = declarative_base()
DEFAULT_PRICE = Decimal("1.00")


class Sale(Base):
    __tablename__ = "sales"

    id = Column(Integer, primary_key=True)
    at = Column(DateTime, default=dt.datetime.now)
    day = Column(Date)
    price = Column(Numeric(8, 2), default=DEFAULT_PRICE)


def totals(sales: List[Sale]):
    return sum(s.price for s in sales)
