from typing import List, Type


class Event:
    type: str = "event"

    def handler(self, kind: Type[Exception]) -> None:
        pass


def items(list: list[int]) -> list[int]:
    total: List[int] = list
    return total


def classes() -> type[Exception]:
    return Exception
