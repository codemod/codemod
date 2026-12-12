import logging

from flask import abort
from sqlalchemy import select

from app import models
from app.extensions import db

log = logging.getLogger(__name__)


def posts():
    return db.session.scalars(select(models.Post).order_by(models.Post.created.desc())).all()


def post(post_id):
    found = db.session.get(models.Post, post_id)
    if found is None:
        abort(404)
    return found
