from .extensions import db


class TimestampMixin(db.Model):
    __abstract__ = True
    created = db.Column(db.DateTime)


class Post(TimestampMixin):
    id = db.Column(db.Integer, primary_key=True)
    title = db.Column(db.String)
