from flask_sqlalchemy import SQLAlchemy

db = SQLAlchemy()


class User(db.Model):
    id = db.Column(db.Integer, primary_key=True)
    name = db.Column(db.String)
    active = db.Column(db.Boolean)


def everyone():
    return User.query.all()


def active(limit):
    return User.query.filter_by(active=True).order_by(User.name).limit(limit).all()


def named(name):
    return User.query.filter(User.name == name).first()


def only(name):
    return User.query.filter_by(name=name).one_or_none()


def how_many():
    return User.query.filter_by(active=True).count()


def by_id(user_id):
    return User.query.get(user_id)


def names():
    return [user.name for user in User.query.order_by(User.name)]
