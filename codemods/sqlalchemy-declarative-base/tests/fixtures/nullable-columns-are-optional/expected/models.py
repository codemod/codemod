from typing import Optional

from sqlalchemy import String
from sqlalchemy.orm import DeclarativeBase, Mapped, mapped_column


class Base(DeclarativeBase):
    pass


class Pair(Base):
    __tablename__ = "pairs"

    left: Mapped[int] = mapped_column(primary_key=True)
    right: Mapped[int] = mapped_column(primary_key=True, autoincrement=False)
    required: Mapped[str] = mapped_column(String(20), nullable=False)
    optional: Mapped[Optional[str]] = mapped_column(String(20), nullable=True)
    implicit: Mapped[Optional[str]] = mapped_column(String(20))
    with_default: Mapped[Optional[str]] = mapped_column(String(20), server_default="x")
