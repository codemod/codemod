from typing import ClassVar, Optional, Union

from pydantic import BaseModel, Field


class Profile(BaseModel):
    bio: Optional[str] = None
    website: Union[str, None] = None
    avatar: str | None = None
    nickname: Optional[str] = Field(None, description="shown in the header")
    required: Optional[str] = Field(..., description="must be sent, even as null")
    age: Optional[int] = 0
    registry: ClassVar[Optional[dict]]
    name: str
