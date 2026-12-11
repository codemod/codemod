from pydantic import BaseModel, ConfigDict


class User(BaseModel):
    name: str

    model_config = ConfigDict(
        from_attributes=True,
        extra="forbid",
        populate_by_name=True,
        str_strip_whitespace=True,
        frozen=True,
        json_schema_extra={
            "example": {"name": "Ada"},
        },
    )
