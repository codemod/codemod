from flask_sqlalchemy import SQLAlchemy
from sqlalchemy import func, select

db = SQLAlchemy()


class User(db.Model):
    id = db.Column(db.Integer, primary_key=True)
    name = db.Column(db.String)
    active = db.Column(db.Boolean)


def everyone():
    return db.session.scalars(select(User)).all()


def active(limit):
    return db.session.scalars(select(User).filter_by(active=True).order_by(User.name).limit(limit)).all()


def named(name):
    return db.session.scalars(select(User).where(User.name == name).limit(1)).first()


def only(name):
    return db.session.scalars(select(User).filter_by(name=name)).one_or_none()


def how_many():
    return db.session.scalar(select(func.count()).select_from(select(User).filter_by(active=True).subquery()))


def by_id(user_id):
    return db.session.get(User, user_id)


def names():
    return [user.name for user in db.session.scalars(select(User).order_by(User.name))]
