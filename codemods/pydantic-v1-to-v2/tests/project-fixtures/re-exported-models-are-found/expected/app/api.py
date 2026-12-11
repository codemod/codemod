from app.schemas import User


def create(data) -> dict:
    return User.model_validate(data).model_dump()
