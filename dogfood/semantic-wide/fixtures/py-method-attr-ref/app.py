class Router:
    def __init__(self, default=None):
        self.default = self.not_found if default is None else default

    def not_found(self):
        return 404

    def run(self):
        return self.not_found()
