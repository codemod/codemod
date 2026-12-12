from typing import TypeVar


class Schema:
    def validate(self, data):
        return data


T = TypeVar("T", bound=Schema)


def plain(x: T) -> None:
    x.validate(1)


def direct(y: Schema) -> None:
    y.validate(2)
