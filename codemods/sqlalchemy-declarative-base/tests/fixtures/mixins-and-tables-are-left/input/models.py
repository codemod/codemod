import datetime

from sqlalchemy import Column, DateTime, ForeignKey, Integer, String, Table
from sqlalchemy.orm import declarative_base

Base = declarative_base()


class TimestampMixin:
    created = Column(DateTime, default=datetime.datetime.utcnow)


tags = Table(
    "post_tags",
    Base.metadata,
    Column("post_id", Integer, ForeignKey("posts.id"), primary_key=True),
    Column("tag", String(20), primary_key=True),
)


class Post(TimestampMixin, Base):
    __tablename__ = "posts"

    id = Column(Integer, primary_key=True)
    title = Column(String(100))


class Archive(Base):
    __table__ = Table(
        "archive",
        Base.metadata,
        Column("id", Integer, primary_key=True),
        Column("note", String(10)),
    )
