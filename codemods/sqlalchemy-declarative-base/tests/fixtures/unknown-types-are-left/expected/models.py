from sqlalchemy import JSON, Column, PickleType, String, TypeDecorator
from sqlalchemy.dialects.postgresql import ARRAY, JSONB
from sqlalchemy.orm import DeclarativeBase, Mapped, mapped_column


class Base(DeclarativeBase):
    pass


class LowerString(TypeDecorator):
    impl = String
    cache_ok = True

    def process_bind_param(self, value, dialect):
        return value.lower() if value is not None else None


class Document(Base):
    __tablename__ = "documents"

    id: Mapped[int] = mapped_column(primary_key=True)
    data = Column(JSON)
    extra = Column(JSONB)
    tags = Column(ARRAY(String))
    blob = Column(PickleType)
    slug = Column(LowerString(40))
