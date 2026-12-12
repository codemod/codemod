from sqlalchemy import BigInteger, Column, ForeignKey, Integer, String
from sqlalchemy.orm import declarative_base

Base = declarative_base()


class Parent(Base):
    __tablename__ = "parents"

    id = Column(BigInteger, primary_key=True)
    code = Column(String(8), unique=True)


class Child(Base):
    __tablename__ = "children"

    id = Column(Integer, primary_key=True)
    # The referenced column is a BIGINT, so the explicit INTEGER stays.
    parent_id = Column(Integer, ForeignKey("parents.id"), nullable=False)
    # No type: it comes from the referenced column, and Mapped[] takes its Python type.
    other_parent_id = Column(ForeignKey("parents.id", ondelete="CASCADE"))
    parent_code = Column(ForeignKey("parents.code"))
    unknown_id = Column(ForeignKey("elsewhere.id"))
