from pydantic import BaseModel


class User(BaseModel):
    name: str


user = User.parse_obj({"name": "Ada"})
row = User.from_orm(record)
fast = User.construct(name="Ada")
schema = User.schema()
raw = User.parse_raw('{"name": "Ada"}')
User.update_forward_refs()
fields = User.__fields__
