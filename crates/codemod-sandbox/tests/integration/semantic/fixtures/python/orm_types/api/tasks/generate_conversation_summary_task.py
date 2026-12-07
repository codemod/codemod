from sqlalchemy import select

from extensions import db
from models.conversation import Conversation, Message


def generate_conversation_summary_task(conversation_id: str):
    conversation = db.session.scalar(select(Conversation).where(Conversation.id == conversation_id))
    if not conversation:
        return
    conversation.name = "summary"


def recent_messages():
    messages = db.session.scalars(select(Message)).all()
    for message in messages:
        print(message)


def not_a_model(conversation_id):
    column = db.session.scalar(select(Conversation.id))
    return column
