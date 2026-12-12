from sqlalchemy import Column, ForeignKey, Integer, String, select
from sqlalchemy.orm import Session, declarative_base, joinedload, relationship, selectinload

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


def with_mail(session: Session):
    return session.scalars(select(User).join(Address).where(Address.email.like("%@x.org"))).unique().all()


def eager(session: Session):
    return session.scalars(select(User).options(joinedload(User.addresses)).limit(1)).unique().first()


def implicit(session: Session):
    return session.scalars(select(User).where(User.id == Address.user_id)).unique().all()


def selectin(session: Session):
    return session.scalars(select(User).options(selectinload(User.addresses))).all()
