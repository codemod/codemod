from pydantic import BaseModel, validator


class Signup(BaseModel):
    password: str
    confirm: str

    @validator("confirm")
    def passwords_match(cls, v, values):
        if "password" in values and v != values["password"]:
            raise ValueError("passwords do not match")
        return v
