import uuid

from sqlalchemy import Column, Float, Integer, Numeric, Uuid
from sqlalchemy.dialects.postgresql import UUID
from sqlalchemy.orm import declarative_base

Base = declarative_base()


class Measure(Base):
    __tablename__ = "measures"

    id = Column(Uuid, primary_key=True, default=uuid.uuid4)
    external = Column(UUID(as_uuid=True))
    external_text = Column(UUID(as_uuid=False))
    ratio = Column(Numeric(5, 4, asdecimal=False))
    exact = Column(Float(asdecimal=True))
    count = Column(Integer, nullable=False, default=0)
