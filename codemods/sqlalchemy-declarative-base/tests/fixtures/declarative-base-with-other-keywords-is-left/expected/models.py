from sqlalchemy.orm import Mapped, declarative_base, mapped_column


class Model:
    def __repr__(self):
        return f"<{type(self).__name__} {self.id}>"


Base = declarative_base(cls=Model)
Named = declarative_base(name="Named")


def make_base():
    return declarative_base()


class Thing(Base):
    __tablename__ = "things"

    id: Mapped[int] = mapped_column(primary_key=True)
