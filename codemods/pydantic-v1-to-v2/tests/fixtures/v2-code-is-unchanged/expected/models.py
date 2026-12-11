from typing import Optional

from pydantic import BaseModel, ConfigDict, field_validator


class User(BaseModel):
    model_config = ConfigDict(from_attributes=True)

    name: str
    bio: Optional[str] = None

    @field_validator("name")
    @classmethod
    def strip(cls, v):
        return v.strip()


def dump(user: User):
    return user.model_dump()
