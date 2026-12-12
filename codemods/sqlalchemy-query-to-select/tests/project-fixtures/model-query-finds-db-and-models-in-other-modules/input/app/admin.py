from app import models


def count_users():
    return models.User.query.count()
