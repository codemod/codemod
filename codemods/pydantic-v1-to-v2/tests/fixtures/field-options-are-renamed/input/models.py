from typing import List

from pydantic import BaseModel, Field, conlist, constr


class Tag(BaseModel):
    slug: str = Field(regex="^[a-z-]+$")
    labels: List[str] = Field(min_items=1, max_items=5)
    id: int = Field(allow_mutation=False)
    code: constr(regex="^[A-Z]{3}$")
    aliases: conlist(str, min_items=1)
