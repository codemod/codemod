from typing import List

from pydantic import BaseModel, Field, conlist, constr


class Tag(BaseModel):
    slug: str = Field(pattern="^[a-z-]+$")
    labels: List[str] = Field(min_length=1, max_length=5)
    id: int = Field(frozen=True)
    code: constr(pattern="^[A-Z]{3}$")
    aliases: conlist(str, min_length=1)
