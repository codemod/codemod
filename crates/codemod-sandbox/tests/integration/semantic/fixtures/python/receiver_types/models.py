from extensions import db


class Conversation(db.Model):
    name = db.Column(db.String)

    def rename(self, name):
        self.name = name
