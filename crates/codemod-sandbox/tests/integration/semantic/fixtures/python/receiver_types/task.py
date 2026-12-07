from sqlalchemy import select

from extensions import db
from models import Conversation


def summarize(conversation_id):
    conversation = db.session.scalar(select(Conversation).where(Conversation.id == conversation_id))
    print(conversation.name)
    conversation.rename("x")
