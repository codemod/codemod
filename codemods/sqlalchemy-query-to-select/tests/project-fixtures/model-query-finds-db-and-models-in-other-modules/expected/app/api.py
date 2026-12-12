from sqlalchemy import select

from app.extensions import db as database
from app.models import User


def names():
    return [user.name for user in database.session.scalars(select(User).where(User.name.isnot(None)))]
