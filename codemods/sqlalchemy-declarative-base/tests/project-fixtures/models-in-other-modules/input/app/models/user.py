from sqlalchemy import Column, String

from .base import Model


class User(Model):
    __tablename__ = "users"

    email = Column(String(120), nullable=False, unique=True)
