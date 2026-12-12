from sqlalchemy import Column, ForeignKey, Integer, String, select
from sqlalchemy.ext.hybrid import hybrid_property
from sqlalchemy.orm import column_property, declarative_base, deferred, relationship, synonym

Base = declarative_base()


class Author(Base):
    __tablename__ = "authors"

    id = Column(Integer, primary_key=True)
    first = Column(String(50))
    last = Column(String(50))
    full = column_property(first + " " + last)
    bio = deferred(Column(String(500)))
    books = relationship("Book", back_populates="author")
    name = synonym("full")

    @hybrid_property
    def initials(self):
        return (self.first or "")[:1] + (self.last or "")[:1]


class Book(Base):
    __tablename__ = "books"

    id = Column(Integer, primary_key=True)
    author_id = Column(Integer, ForeignKey("authors.id"))
    author = relationship("Author", back_populates="books")
    author_last = column_property(select(Author.last).where(Author.id == author_id).scalar_subquery())
