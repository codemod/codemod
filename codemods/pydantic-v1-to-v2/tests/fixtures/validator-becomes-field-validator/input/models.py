from pydantic import BaseModel, validator


class User(BaseModel):
    name: str
    email: str

    @validator("name", "email", pre=True, allow_reuse=True)
    def strip(cls, v):
        return v.strip()

    @validator("email")
    def lowercase(cls, v):
        return v.lower()
