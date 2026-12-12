"""The base class every model derives from."""
from sqlalchemy.orm import DeclarativeBase, Mapped, mapped_column, sessionmaker


class Base(DeclarativeBase):
    pass


Session = sessionmaker()


class Thing(Base):
    __tablename__ = "things"

    id: Mapped[int] = mapped_column(primary_key=True)


def create_all(engine):
    Base.metadata.create_all(engine)
