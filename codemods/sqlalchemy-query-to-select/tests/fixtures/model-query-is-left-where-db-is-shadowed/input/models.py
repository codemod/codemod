from flask_sqlalchemy import SQLAlchemy

db = SQLAlchemy()


class User(db.Model):
    id = db.Column(db.Integer, primary_key=True)


def everyone():
    return User.query.all()


def everyone_in(db):
    return User.query.all()
