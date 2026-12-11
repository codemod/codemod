from typing import Optional

from pydantic import BaseModel


class User(BaseModel):
    name: str

    def payload(self):
        return self.model_dump(exclude_none=True)

    def changed(self):
        return self.model_fields_set


def to_json(user: User) -> str:
    return user.model_dump_json(indent=2, by_alias=True)


def maybe(user: Optional[User]):
    return user.model_dump() if user else None


def rename(name: str):
    user = User(name=name)
    return user.model_copy(update={"name": name.title()})


inline = User(name="Ada").model_dump()
