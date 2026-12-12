class Label:
    def __init__(self, text):
        self.text = text

    def __str__(self):
        return self()

    def render(self):
        return self(prefix="> ")

    def __call__(self, prefix=""):
        return prefix + self.text


def make(text):
    return Label(text)
