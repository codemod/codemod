from flask import request
from flask_sqlalchemy import SQLAlchemy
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
    return Post.query.get_or_404(post_id, "No such post")


def by_slug(slug):
    return Post.query.filter_by(slug=slug).first_or_404()


def exactly(slug):
    return Post.query.filter_by(slug=slug).one_or_404(description="No such post")


def page():
    return Post.query.order_by(Post.id).paginate(page=request.args.get("page", 1, type=int), per_page=20)


# Flask-SQLAlchemy 2's positional arguments: 3.0 takes keywords only.
def old_page(number):
    return Post.query.paginate(number, 20, False)


# The helper reads every row, without the .unique() that the joined comments need.
def with_comments(slug):
    return Post.query.options(joinedload(Post.comments)).filter_by(slug=slug).one_or_404()
