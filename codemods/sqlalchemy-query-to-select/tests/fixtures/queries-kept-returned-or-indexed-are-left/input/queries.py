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


def base_query(session: Session):
    return session.query(User).filter(User.name != None)


def built_up(session: Session, name):
    query = session.query(User)
    if name:
        query = query.filter(User.name == name)
    return query.all()


def third(session: Session):
    return session.query(User).order_by(User.id)[2]
