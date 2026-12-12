from sqlalchemy import Column, Integer
from sqlalchemy.orm import declarative_base


class Model:
    def __repr__(self):
        return f"<{type(self).__name__} {self.id}>"


Base = declarative_base(cls=Model)
Named = declarative_base(name="Named")


def make_base():
    return declarative_base()


class Thing(Base):
    __tablename__ = "things"

    id = Column(Integer, primary_key=True)
