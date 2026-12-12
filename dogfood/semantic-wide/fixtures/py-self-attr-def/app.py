class Adapter:
    def match(self):
        return "x"


class Map:
    def bind(self) -> Adapter:
        return Adapter()


class App:
    def __init__(self):
        self.url_map = Map()

    def run(self):
        adapter = self.url_map.bind()
        return adapter.match()


def plain():
    url_map = Map()
    adapter = url_map.bind()
    return adapter.match()
