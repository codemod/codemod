from sqlalchemy import Column, ForeignKey, Integer, String
from sqlalchemy.orm import Session, declarative_base, relationship

Base = declarative_base()


class User(Base):
    __tablename__ = "users"
    id = Column(Integer, primary_key=True)
    name = Column(String)
    addresses = relationship("Address")


class Address(Base):
    __tablename__ = "addresses"
    id = Column(Integer, primary_key=True)
    user_id = Column(ForeignKey("users.id"))
    email = Column(String)


def methods(session: Session):
    a = session.query(User).with_entities(User.id).all()
    b = session.query(User).yield_per(100).all()
    c = session.query(User).filter("name = 'a'").all()
    d = session.query(User).join(User.addresses, Address.user_id).all()
    e = session.query(User).subquery()
    f = session.query(User).statement
    return a, b, c, d, e, f
