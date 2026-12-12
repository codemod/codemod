import decimal
import uuid
from typing import Optional

from sqlalchemy import Float, Numeric
from sqlalchemy.dialects.postgresql import UUID
from sqlalchemy.orm import DeclarativeBase, Mapped, mapped_column


class Base(DeclarativeBase):
    pass


class Measure(Base):
    __tablename__ = "measures"

    id: Mapped[uuid.UUID] = mapped_column(primary_key=True, default=uuid.uuid4)
    external: Mapped[Optional[uuid.UUID]] = mapped_column(UUID(as_uuid=True))
    external_text: Mapped[Optional[str]] = mapped_column(UUID(as_uuid=False))
    ratio: Mapped[Optional[float]] = mapped_column(Numeric(5, 4, asdecimal=False))
    exact: Mapped[Optional[decimal.Decimal]] = mapped_column(Float(asdecimal=True))
    count: Mapped[int] = mapped_column(nullable=False, default=0)
