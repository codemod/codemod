from sqlalchemy import Column, Integer, MetaData, String
from sqlalchemy.orm import as_declarative, declared_attr

metadata = MetaData()


@as_declarative(metadata=metadata)
class Base:
    """Gives every model an id and a table named after it."""

    id = Column(Integer, primary_key=True)

    @declared_attr
    def __tablename__(cls):
        return cls.__name__.lower()


class Thing(Base):
    name = Column(String(50))
