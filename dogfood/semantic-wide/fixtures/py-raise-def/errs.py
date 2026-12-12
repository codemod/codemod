class Base(Exception):
    def __init__(self, text):
        self.text = text


class Sub(Base):
    pass
