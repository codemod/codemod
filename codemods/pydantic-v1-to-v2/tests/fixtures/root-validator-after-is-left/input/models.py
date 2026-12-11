from pydantic import BaseModel, root_validator


class Range(BaseModel):
    start: int
    end: int

    @root_validator(skip_on_failure=True)
    def ordered(cls, values):
        assert values["start"] <= values["end"]
        return values
