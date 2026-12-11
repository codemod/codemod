from typing import Optional

from .base import Schema


class User(Schema):
    name: str
    bio: Optional[str] = None
