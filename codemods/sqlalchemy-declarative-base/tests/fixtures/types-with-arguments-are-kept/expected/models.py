import datetime
import decimal
from typing import Optional

from sqlalchemy import (
    BigInteger,
    DateTime,
    Numeric,
    SmallInteger,
    String,
    Text,
    Unicode,
)
from sqlalchemy.orm import DeclarativeBase, Mapped, mapped_column


class Base(DeclarativeBase):
    pass


class Account(Base):
    __tablename__ = "accounts"

    id: Mapped[int] = mapped_column(BigInteger, primary_key=True)
    email: Mapped[str] = mapped_column(String(255), unique=True, index=True, nullable=False)
    notes: Mapped[Optional[str]] = mapped_column(Text)
    title: Mapped[Optional[str]] = mapped_column(Unicode(100))
    rank: Mapped[Optional[int]] = mapped_column(SmallInteger, default=0)
    balance: Mapped[decimal.Decimal] = mapped_column(Numeric(10, 2), nullable=False, server_default="0")
    created: Mapped[Optional[datetime.datetime]] = mapped_column(DateTime(timezone=True))
    legacy_id: Mapped[Optional[int]] = mapped_column()
