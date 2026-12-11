from typing import Optional

from pydantic.v1 import BaseModel, validator


class Legacy(BaseModel):
    bio: Optional[str]

    class Config:
        orm_mode = True

    @validator("bio")
    def strip(cls, v):
        return v and v.strip()
