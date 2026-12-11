from pydantic import BaseModel


class User(BaseModel):
    name: str


user = User.model_validate({"name": "Ada"})
row = User.model_validate(record)
fast = User.model_construct(name="Ada")
schema = User.model_json_schema()
raw = User.model_validate_json('{"name": "Ada"}')
User.model_rebuild()
fields = User.model_fields
