from sqlalchemy import Column, ForeignKey, String, Text
from sqlalchemy.orm import relationship

from app import models


class Post(models.Model):
    __tablename__ = "posts"

    title = Column(String(200), nullable=False)
    body = Column(Text)
    author_id = Column(ForeignKey("users.id"), nullable=False)
    author = relationship("User")
