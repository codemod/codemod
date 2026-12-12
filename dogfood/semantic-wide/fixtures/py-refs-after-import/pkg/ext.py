from .core import EventData


class AsyncEventData(EventData):
    pass


def build(state):
    return EventData(state)
