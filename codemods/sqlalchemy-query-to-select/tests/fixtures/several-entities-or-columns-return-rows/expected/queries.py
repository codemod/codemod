from sqlalchemy import Column, ForeignKey, Integer, String, func, select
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


def names(session: Session):
    return session.execute(select(User.id, User.name).order_by(User.id)).all()


def emails(session: Session):
    return session.execute(select(User.name, func.count(Address.id)).join(Address).group_by(User.name)).all()
