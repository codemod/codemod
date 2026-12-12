from sqlalchemy import select

from app.models import User, db


def users():
    return db.session.scalars(select(User).order_by(User.name)).all()


def user(user_id):
    return db.get_or_404(User, user_id)
