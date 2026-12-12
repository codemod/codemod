from flask_sqlalchemy import SQLAlchemy
from sqlalchemy.orm import backref

db = SQLAlchemy()


class Team(db.Model):
    id = db.Column(db.Integer, primary_key=True)
    members = db.relationship("User", lazy="joined")


class User(db.Model):
    id = db.Column(db.Integer, primary_key=True)
    team_id = db.Column(db.ForeignKey(Team.id))


class Badge(db.Model):
    id = db.Column(db.Integer, primary_key=True)
    owner_id = db.Column(db.ForeignKey(User.id))
    owner = db.relationship("Article", backref=backref("badges", lazy="joined"))


class Article(db.Model):
    id = db.Column(db.Integer, primary_key=True)


class Comment(db.Model):
    id = db.Column(db.Integer, primary_key=True)
    article_id = db.Column(db.ForeignKey(Article.id))
    article = db.relationship(Article, lazy="select")


def teams():
    return Team.query.all()


def team(name):
    return Team.query.filter_by(id=name).one_or_none()


def first_team():
    return Team.query.first_or_404()


def articles():
    return db.session.query(Article).all()


def comments():
    return Comment.query.all()
