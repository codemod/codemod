from app.extensions import db as database
from app.models import User


def names():
    return [user.name for user in User.query.filter(User.name.isnot(None))]
