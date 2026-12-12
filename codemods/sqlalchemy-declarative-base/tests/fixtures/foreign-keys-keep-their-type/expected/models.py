from typing import Optional

from sqlalchemy import BigInteger, Column, ForeignKey, Integer, String
from sqlalchemy.orm import DeclarativeBase, Mapped, mapped_column


class Base(DeclarativeBase):
    pass


class Parent(Base):
    __tablename__ = "parents"

    id: Mapped[int] = mapped_column(BigInteger, primary_key=True)
    code: Mapped[Optional[str]] = mapped_column(String(8), unique=True)


class Child(Base):
    __tablename__ = "children"

    id: Mapped[int] = mapped_column(primary_key=True)
    # The referenced column is a BIGINT, so the explicit INTEGER stays.
    parent_id: Mapped[int] = mapped_column(Integer, ForeignKey("parents.id"), nullable=False)
    # No type: it comes from the referenced column, and Mapped[] takes its Python type.
    other_parent_id: Mapped[Optional[int]] = mapped_column(ForeignKey("parents.id", ondelete="CASCADE"))
    parent_code: Mapped[Optional[str]] = mapped_column(ForeignKey("parents.code"))
    unknown_id = Column(ForeignKey("elsewhere.id"))
