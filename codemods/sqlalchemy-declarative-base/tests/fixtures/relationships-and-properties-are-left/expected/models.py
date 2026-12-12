from typing import Optional

from sqlalchemy import Column, ForeignKey, Integer, String, select
from sqlalchemy.ext.hybrid import hybrid_property
from sqlalchemy.orm import (
    DeclarativeBase,
    Mapped,
    column_property,
    deferred,
    mapped_column,
    relationship,
    synonym,
)


class Base(DeclarativeBase):
    pass


class Author(Base):
    __tablename__ = "authors"

    id: Mapped[int] = mapped_column(primary_key=True)
    first: Mapped[Optional[str]] = mapped_column(String(50))
    last: Mapped[Optional[str]] = mapped_column(String(50))
    full = column_property(first + " " + last)
    bio = deferred(Column(String(500)))
    books = relationship("Book", back_populates="author")
    name = synonym("full")

    @hybrid_property
    def initials(self):
        return (self.first or "")[:1] + (self.last or "")[:1]


class Book(Base):
    __tablename__ = "books"

    id: Mapped[int] = mapped_column(primary_key=True)
    author_id: Mapped[Optional[int]] = mapped_column(Integer, ForeignKey("authors.id"))
    author = relationship("Author", back_populates="books")
    author_last = column_property(select(Author.last).where(Author.id == author_id).scalar_subquery())
