from flask_sqlalchemy import SQLAlchemy
from flask_sqlalchemy.query import Query


class NotDeleted(Query):
    def get(self, ident):
        found = super().get(ident)
        return None if found is None or found.deleted else found


db = SQLAlchemy()
archive = SQLAlchemy(query_class=NotDeleted)


class Post(db.Model):
    query_class = NotDeleted
    id = db.Column(db.Integer, primary_key=True)
    deleted = db.Column(db.Boolean)


class Draft(Post):
    pass


class Note(archive.Model):
    id = db.Column(db.Integer, primary_key=True)


class Tag(db.Model):
    id = db.Column(db.Integer, primary_key=True)


def lookups(ident):
    return Post.query.get(ident), Draft.query.get(ident), Note.query.get(ident), db.session.get(Tag, ident)
