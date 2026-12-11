from typing import List

from pydantic import BaseModel, validator


class Order(BaseModel):
    items: List[int]
    note: str = ""

    @validator("items", each_item=True)
    def positive(cls, v):
        assert v > 0
        return v

    @validator("note", always=True)
    def default_note(cls, v):
        return v or "none"

    @validator("note")
    def uses_field(cls, v, values, field):
        return v
