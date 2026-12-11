from .db import User


def create(data) -> dict:
    return User.from_orm(data).dict()
