import pydantic


class User(pydantic.BaseModel):
    name: str

    model_config = pydantic.ConfigDict(from_attributes=True)

    @pydantic.field_validator("name")
    @classmethod
    def strip(cls, v):
        return v.strip()
