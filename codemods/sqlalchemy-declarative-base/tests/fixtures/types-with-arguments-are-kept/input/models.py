from sqlalchemy import BigInteger, Column, DateTime, Integer, Numeric, SmallInteger, String, Text, Unicode
from sqlalchemy.orm import declarative_base

Base = declarative_base()


class Account(Base):
    __tablename__ = "accounts"

    id = Column(BigInteger, primary_key=True)
    email = Column(String(255), unique=True, index=True, nullable=False)
    notes = Column(Text)
    title = Column(Unicode(100))
    rank = Column(SmallInteger, default=0)
    balance = Column(Numeric(10, 2), nullable=False, server_default="0")
    created = Column(DateTime(timezone=True))
    legacy_id = Column(type_=Integer)
