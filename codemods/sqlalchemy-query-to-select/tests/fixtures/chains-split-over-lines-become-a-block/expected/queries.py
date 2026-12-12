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


def recent(session: Session, name):
    users = (
        session.scalars(
            select(User)
            .where(User.name == name)
            # newest first
            .order_by(User.id.desc())
        )
        .all()
    )
    total = (
        session.scalar(
            select(func.count()).select_from(
                select(User)
                .where(User.name == name)
                .subquery()
            )
        )
    )
    return users, total
