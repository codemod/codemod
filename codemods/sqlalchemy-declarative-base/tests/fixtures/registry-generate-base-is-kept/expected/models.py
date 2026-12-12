from typing import Optional

from sqlalchemy import String
from sqlalchemy.orm import Mapped, mapped_column, registry

mapper_registry = registry()
Base = mapper_registry.generate_base()


class Note(Base):
    __tablename__ = "notes"

    id: Mapped[int] = mapped_column(primary_key=True)
    text: Mapped[Optional[str]] = mapped_column(String(20))
