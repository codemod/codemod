from . import users
from .users import User


def read(row) -> dict:
    return User.model_validate(row).model_dump()


def create(user: users.User) -> dict:
    return user.model_dump(exclude_unset=True)
