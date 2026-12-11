import requests
from pydantic import BaseModel


class User(BaseModel):
    name: str


def fetch(session, settings):
    response = requests.get("https://example.com/user")
    data = response.json()
    options = settings.dict()
    return User(**data), options.copy()
