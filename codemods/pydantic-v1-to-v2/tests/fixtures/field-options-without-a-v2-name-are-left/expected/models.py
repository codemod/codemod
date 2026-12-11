from typing import List

from pydantic import BaseModel, Field


class Kind(BaseModel):
    type: str = Field("user", const=True)
    tags: List[str] = Field(unique_items=True)
