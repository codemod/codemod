class EventData(object):
    def __init__(self, state):
        self.state = state


def make(state):
    return EventData(state)
