import json

from sqlalchemy import Column, Integer
from sqlalchemy.ext.declarative import DeclarativeMeta, declarative_base

Base = declarative_base()


class Thing(Base):
    __tablename__ = "things"

    id = Column(Integer, primary_key=True)


class AlchemyEncoder(json.JSONEncoder):
    def default(self, obj):
        if isinstance(obj.__class__, DeclarativeMeta):
            return {"id": obj.id}
        return super().default(obj)
