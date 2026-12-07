from extensions import db


class Conversation(db.Model):
    __tablename__ = "conversations"


class Message(db.Model):
    pass
