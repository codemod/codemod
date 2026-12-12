from __future__ import annotations

import datetime
from typing import Optional

from sqlalchemy import String
from sqlalchemy.orm import DeclarativeBase, Mapped, mapped_column


class Base(DeclarativeBase):
    pass


class Visit(Base):
    __tablename__ = "visits"

    id: Mapped[int] = mapped_column(primary_key=True)
    day: Mapped[Optional[datetime.date]] = mapped_column(default=datetime.date.today)
    note: Mapped[Optional[str]] = mapped_column(String(200))
