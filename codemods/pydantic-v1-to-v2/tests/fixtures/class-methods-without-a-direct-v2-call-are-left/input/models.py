from pydantic import BaseModel


class User(BaseModel):
    name: str


user = User.parse_file("user.json")
text = User.schema_json(indent=2)
typed = User.parse_raw(payload, content_type="application/json")
User.update_forward_refs(Address=Address)
