class Remote(Exception):
    def reraise(self):
        raise self
