from pydantic import BaseModel, Extra


class User(BaseModel):
    name: str

    class Config:
        orm_mode = True
        extra = Extra.forbid
        allow_population_by_field_name = True
        anystr_strip_whitespace = True
        allow_mutation = False
        schema_extra = {
            "example": {"name": "Ada"},
        }
