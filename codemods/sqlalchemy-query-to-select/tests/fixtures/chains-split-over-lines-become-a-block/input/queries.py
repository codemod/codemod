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


def recent(session: Session, name):
    users = (
        session.query(User)
        .filter(User.name == name)
        # newest first
        .order_by(User.id.desc())
        .all()
    )
    total = (
        session.query(User)
        .filter(User.name == name)
        .count()
    )
    return users, total
