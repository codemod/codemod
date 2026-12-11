from pydantic import BaseModel


class User(BaseModel):
    name: str


def encode(user: User):
    return user.json(encoder=str), user.copy(include={"name"}), user.dict(skip_defaults=True)
