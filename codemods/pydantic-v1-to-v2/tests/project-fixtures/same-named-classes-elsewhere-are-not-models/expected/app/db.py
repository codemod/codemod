from typing import Optional

from sqlmodel import SQLModel


class User(SQLModel):
    name: str
    bio: Optional[str]
