from app.models import User

db = "reports.sqlite"


def first_user():
    return User.query.first()
