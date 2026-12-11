from app.schemas import User


def create(data) -> dict:
    return User.parse_obj(data).dict()
