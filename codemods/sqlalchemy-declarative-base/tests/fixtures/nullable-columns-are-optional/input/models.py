from sqlalchemy import Column, Integer, String
from sqlalchemy.orm import declarative_base

Base = declarative_base()


class Pair(Base):
    __tablename__ = "pairs"

    left = Column(Integer, primary_key=True)
    right = Column(Integer, primary_key=True, autoincrement=False)
    required = Column(String(20), nullable=False)
    optional = Column(String(20), nullable=True)
    implicit = Column(String(20))
    with_default = Column(String(20), server_default="x")
