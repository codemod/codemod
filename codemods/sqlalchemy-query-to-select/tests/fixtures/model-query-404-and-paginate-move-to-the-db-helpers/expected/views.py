from flask import request
from flask_sqlalchemy import SQLAlchemy
from sqlalchemy import select
from sqlalchemy.orm import joinedload

db = SQLAlchemy()


class Post(db.Model):
    id = db.Column(db.Integer, primary_key=True)
    slug = db.Column(db.String)
    comments = db.relationship("Comment")


class Comment(db.Model):
    id = db.Column(db.Integer, primary_key=True)
    post_id = db.Column(db.ForeignKey(Post.id))


def post(post_id):
    return db.get_or_404(Post, post_id, description="No such post")


def by_slug(slug):
    return db.first_or_404(select(Post).filter_by(slug=slug).limit(1))


def exactly(slug):
    return db.one_or_404(select(Post).filter_by(slug=slug), description="No such post")


def page():
    return db.paginate(select(Post).order_by(Post.id), page=request.args.get("page", 1, type=int), per_page=20)


# Flask-SQLAlchemy 2's positional arguments: 3.0 takes keywords only.
def old_page(number):
    return Post.query.paginate(number, 20, False)


# The helper reads every row, without the .unique() that the joined comments need.
def with_comments(slug):
    return Post.query.options(joinedload(Post.comments)).filter_by(slug=slug).one_or_404()
