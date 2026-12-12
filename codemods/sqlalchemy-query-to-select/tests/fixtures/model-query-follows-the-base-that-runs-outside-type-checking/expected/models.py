import typing as t

from flask_sqlalchemy import SQLAlchemy
from sqlalchemy import select

db = SQLAlchemy()

if t.TYPE_CHECKING:
    from sqlalchemy.orm import DeclarativeBase

    class Base(DeclarativeBase):
        pass

else:
    Base = db.Model


class Topic(Base):
    id = db.Column(db.Integer, primary_key=True)


def topics():
    return db.session.scalars(select(Topic)).all()
