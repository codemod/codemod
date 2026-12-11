from pydantic import BaseModel


class User(BaseModel):
    name: str

    class Config:
        fields = {"name": {"alias": "fullName"}}


class Item(BaseModel):
    title: str

    class Config:
        @staticmethod
        def schema_extra(schema, model):
            schema.pop("title")
