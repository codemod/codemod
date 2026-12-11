from pydantic import BaseModel, model_validator


class Point(BaseModel):
    x: int
    y: int

    @model_validator(mode="before")
    @classmethod
    def from_tuple(cls, values):
        if isinstance(values, tuple):
            return {"x": values[0], "y": values[1]}
        return values
