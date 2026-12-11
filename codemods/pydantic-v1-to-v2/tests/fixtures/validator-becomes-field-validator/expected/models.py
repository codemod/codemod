from pydantic import BaseModel, field_validator


class User(BaseModel):
    name: str
    email: str

    @field_validator("name", "email", mode="before")
    @classmethod
    def strip(cls, v):
        return v.strip()

    @field_validator("email")
    @classmethod
    def lowercase(cls, v):
        return v.lower()
