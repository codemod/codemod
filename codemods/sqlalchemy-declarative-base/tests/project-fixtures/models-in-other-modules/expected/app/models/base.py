from sqlalchemy.orm import Mapped, mapped_column

from app.db import Base


class Model(Base):
    __abstract__ = True

    id: Mapped[int] = mapped_column(primary_key=True)
