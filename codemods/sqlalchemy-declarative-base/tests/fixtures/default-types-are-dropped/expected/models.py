import datetime
import decimal
from typing import Optional

from sqlalchemy.orm import DeclarativeBase, Mapped, mapped_column


class Base(DeclarativeBase):
    pass


class Reading(Base):
    __tablename__ = "readings"

    id: Mapped[int] = mapped_column(primary_key=True)
    label: Mapped[str] = mapped_column(nullable=False)
    valid: Mapped[Optional[bool]] = mapped_column()
    taken_at: Mapped[Optional[datetime.datetime]] = mapped_column()
    day: Mapped[Optional[datetime.date]] = mapped_column()
    hour: Mapped[Optional[datetime.time]] = mapped_column()
    value: Mapped[Optional[float]] = mapped_column()
    price: Mapped[Optional[decimal.Decimal]] = mapped_column()
    raw: Mapped[Optional[bytes]] = mapped_column()
