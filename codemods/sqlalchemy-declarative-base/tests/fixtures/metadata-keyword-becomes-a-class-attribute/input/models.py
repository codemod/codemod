from sqlalchemy import Column, Integer, MetaData
from sqlalchemy.orm import declarative_base

convention = {"pk": "pk_%(table_name)s"}
Base = declarative_base(metadata=MetaData(naming_convention=convention))


class Thing(Base):
    __tablename__ = "things"

    id = Column(Integer, primary_key=True)
