import pydantic


class User(pydantic.BaseModel):
    name: str

    class Config:
        orm_mode = True

    @pydantic.validator("name")
    def strip(cls, v):
        return v.strip()
