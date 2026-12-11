from typing import List, Type


class Event:
    type: str = "event"

    def handler(self, kind: Type[Exception]) -> None:
        pass


def items(list: List[int]) -> List[int]:
    total: List[int] = list
    return total


def classes() -> Type[Exception]:
    return Exception
