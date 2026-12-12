from sqlalchemy import func, select

from app import models


def count_users():
    return models.db.session.scalar(select(func.count()).select_from(select(models.User).subquery()))
