from typing import ClassVar, Optional, Union

from pydantic import BaseModel, Field


class Profile(BaseModel):
    bio: Optional[str]
    website: Union[str, None]
    avatar: str | None
    nickname: Optional[str] = Field(description="shown in the header")
    required: Optional[str] = Field(..., description="must be sent, even as null")
    age: Optional[int] = 0
    registry: ClassVar[Optional[dict]]
    name: str
