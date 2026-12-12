from sqlalchemy import Column, Integer

from app.db import Session


class NotAModel:
    """A plain class: its Column attribute is reported, not changed."""

    id = Column(Integer)


def users():
    with Session() as session:
        return session.execute("select 1")
