from .extensions import db

Model = db.Model


class User(Model):
    id = db.Column(db.Integer, primary_key=True)
    name = db.Column(db.String)
