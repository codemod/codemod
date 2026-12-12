from sqlalchemy import Column, ForeignKey, Integer, String, select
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


def exactly_one(session: Session, user_id):
    return session.scalars(select(User).where(User.id == user_id)).one()


def maybe_one(session: Session, user_id):
    return session.scalars(select(User).where(User.id == user_id)).one_or_none()
