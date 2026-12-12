"""The base class every model derives from."""
from sqlalchemy import Column, Integer
from sqlalchemy.ext.declarative import declarative_base
from sqlalchemy.orm import sessionmaker

Base = declarative_base()
Session = sessionmaker()


class Thing(Base):
    __tablename__ = "things"

    id = Column(Integer, primary_key=True)


def create_all(engine):
    Base.metadata.create_all(engine)
