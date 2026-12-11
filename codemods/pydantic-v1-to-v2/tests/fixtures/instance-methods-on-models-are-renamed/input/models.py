from typing import Optional

from pydantic import BaseModel


class User(BaseModel):
    name: str

    def payload(self):
        return self.dict(exclude_none=True)

    def changed(self):
        return self.__fields_set__


def to_json(user: User) -> str:
    return user.json(indent=2, by_alias=True)


def maybe(user: Optional[User]):
    return user.dict() if user else None


def rename(name: str):
    user = User(name=name)
    return user.copy(update={"name": name.title()})


inline = User(name="Ada").dict()
