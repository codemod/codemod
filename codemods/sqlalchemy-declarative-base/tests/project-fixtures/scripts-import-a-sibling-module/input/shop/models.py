from database import Base
from sqlalchemy import Column, ForeignKey, Integer


class Order(Base):
    __tablename__ = "orders"

    id = Column(Integer, primary_key=True)
    customer_id = Column(ForeignKey("customers.id"))


class Customer(Base):
    __tablename__ = "customers"

    id = Column(Integer, primary_key=True)
