from __future__ import annotations

from typing import List, Optional

from pydantic import BaseModel


class User(BaseModel):
    name: str
    tags: List[str] = []
    email: Optional[str] = None


def emails(users: List[User]) -> List[str]:
    found: list[str] = [u.email for u in users if u.email]
    return found
