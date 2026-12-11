from pydantic import BaseModel, root_validator


class Point(BaseModel):
    x: int
    y: int

    @root_validator(pre=True)
    def from_tuple(cls, values):
        if isinstance(values, tuple):
            return {"x": values[0], "y": values[1]}
        return values
