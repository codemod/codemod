import sqlalchemy as sa
from sqlalchemy.orm import Session, declarative_base

Base = declarative_base()


class User(Base):
    __tablename__ = "users"
    id = sa.Column(sa.Integer, primary_key=True)


def count_users(session: Session):
    return session.query(User).count()
