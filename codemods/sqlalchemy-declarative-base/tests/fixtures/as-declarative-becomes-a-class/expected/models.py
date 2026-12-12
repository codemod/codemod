from typing import Optional

from sqlalchemy import Column, Integer, MetaData, String
from sqlalchemy.orm import DeclarativeBase, Mapped, declared_attr, mapped_column

metadata = MetaData()


class Base(DeclarativeBase):
    """Gives every model an id and a table named after it."""
    metadata = metadata

    id = Column(Integer, primary_key=True)

    @declared_attr
    def __tablename__(cls):
        return cls.__name__.lower()


class Thing(Base):
    name: Mapped[Optional[str]] = mapped_column(String(50))
