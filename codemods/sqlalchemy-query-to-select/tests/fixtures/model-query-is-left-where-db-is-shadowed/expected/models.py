from flask_sqlalchemy import SQLAlchemy
from sqlalchemy import select

db = SQLAlchemy()


class User(db.Model):
    id = db.Column(db.Integer, primary_key=True)


def everyone():
    return db.session.scalars(select(User)).all()


def everyone_in(db):
    return User.query.all()
