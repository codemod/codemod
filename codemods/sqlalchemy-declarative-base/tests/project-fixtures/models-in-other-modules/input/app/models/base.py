from sqlalchemy import Column, Integer

from app.db import Base


class Model(Base):
    __abstract__ = True

    id = Column(Integer, primary_key=True)
