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


def newest_id(session: Session):
    return session.execute(select(User.id).order_by(User.id.desc()).limit(1)).scalar_one_or_none()


def only_user(session: Session, name):
    return session.scalars(select(User).filter_by(name=name)).one_or_none()
