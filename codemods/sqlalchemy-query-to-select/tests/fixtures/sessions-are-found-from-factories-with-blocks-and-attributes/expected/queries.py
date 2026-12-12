from sqlalchemy import Column, Integer, create_engine, select
from sqlalchemy.orm import Session, declarative_base, scoped_session, sessionmaker

Base = declarative_base()
engine = create_engine("sqlite://")
SessionLocal = sessionmaker(bind=engine)
db_session = scoped_session(SessionLocal)


class User(Base):
    __tablename__ = "users"
    id = Column(Integer, primary_key=True)


def from_factory():
    session = SessionLocal()
    return session.scalars(select(User)).all()


def from_with():
    with Session(engine) as session:
        return session.scalars(select(User)).all()


def from_begin():
    with SessionLocal.begin() as session:
        return session.scalars(select(User)).all()


def from_scoped():
    return db_session.scalars(select(User)).all()


def from_optional(session: "Session | None" = None):
    return session.scalars(select(User)).all()


class Repository:
    def __init__(self, session: Session):
        self.session = session

    def all(self):
        return self.session.scalars(select(User)).all()
