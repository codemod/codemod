from sqlalchemy import Column, ForeignKey, Integer, String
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
    return session.query(User).join(Address).filter(Address.email.like("%@x.org")).all()


def eager(session: Session):
    return session.query(User).options(joinedload(User.addresses)).first()


def implicit(session: Session):
    return session.query(User).filter(User.id == Address.user_id).all()


def selectin(session: Session):
    return session.query(User).options(selectinload(User.addresses)).all()
