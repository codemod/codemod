from sqlalchemy import String
from sqlalchemy.orm import Mapped, mapped_column

from .base import Model


class User(Model):
    __tablename__ = "users"

    email: Mapped[str] = mapped_column(String(120), nullable=False, unique=True)
