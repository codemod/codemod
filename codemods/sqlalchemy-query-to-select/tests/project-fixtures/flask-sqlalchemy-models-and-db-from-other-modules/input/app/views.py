import logging

from flask import abort

from app import models
from app.extensions import db

log = logging.getLogger(__name__)


def posts():
    return db.session.query(models.Post).order_by(models.Post.created.desc()).all()


def post(post_id):
    found = db.session.query(models.Post).get(post_id)
    if found is None:
        abort(404)
    return found
