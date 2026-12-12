import datetime as dt
from decimal import Decimal
from typing import List, Optional

from sqlalchemy import Numeric
from sqlalchemy.orm import DeclarativeBase, Mapped, mapped_column


class Base(DeclarativeBase):
    pass


DEFAULT_PRICE = Decimal("1.00")


class Sale(Base):
    __tablename__ = "sales"

    id: Mapped[int] = mapped_column(primary_key=True)
    at: Mapped[Optional[dt.datetime]] = mapped_column(default=dt.datetime.now)
    day: Mapped[Optional[dt.date]] = mapped_column()
    price: Mapped[Optional[Decimal]] = mapped_column(Numeric(8, 2), default=DEFAULT_PRICE)


def totals(sales: List[Sale]):
    return sum(s.price for s in sales)
