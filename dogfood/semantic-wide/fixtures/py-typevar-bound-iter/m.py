from typing import Generic, List, TypeVar

TSchema = TypeVar("TSchema", bound="Schema")


class Schema:
    def validate(self, data):
        return data


class And(Generic[TSchema]):
    def _build_schemas(self) -> List[TSchema]:
        return []

    def one(self) -> TSchema:
        raise NotImplementedError

    def validate(self, data):
        for sub_schema in self._build_schemas():
            data = sub_schema.validate(data)
        return self.one().validate(data)


def plain(x: TSchema) -> None:
    x.validate(1)
