from flask_sqlalchemy import SQLAlchemy

db = SQLAlchemy()


class User(db.Model):
    id = db.Column(db.Integer, primary_key=True)
    name = db.Column(db.String)
    banned = db.Column(db.Boolean)

    @property
    def peers(self):
        return User.query.filter(User.id != self.id)

    @classmethod
    def named(cls, name):
        return cls.query.filter_by(name=name).first()


def lookups():
    found = User.query.filter_by(banned=False)
    ids = User.query.with_entities(User.id).all()
    User.query.filter_by(banned=True).delete()
    User.query.filter_by(name="").update({"name": None})
    return found, ids
