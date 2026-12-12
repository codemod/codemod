from sqlalchemy import Column, Integer, String
from sqlalchemy.orm import declarative_base

Base = declarative_base()
NULLABLE = True
OPTIONS = {"nullable": False}


class Legacy(Base):
    __tablename__ = "legacy"

    id = Column("legacy_id", Integer, primary_key=True)
    code = Column(String(10), name="legacy_code")
    label = Column(String(10), nullable=NULLABLE)
    rest = Column(String(10), **OPTIONS)
    sentinel = Column(Integer, insert_sentinel=True)
    search = Column(String(50), unique=True, sqlite_on_conflict_unique="IGNORE")
