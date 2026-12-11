from . import users
from .users import User


def read(row) -> dict:
    return User.from_orm(row).dict()


def create(user: users.User) -> dict:
    return user.dict(exclude_unset=True)
