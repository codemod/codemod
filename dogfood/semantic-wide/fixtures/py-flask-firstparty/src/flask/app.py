class Flask:
    def __init__(self, import_name):
        self.import_name = import_name

    def route(self, rule, **options):
        def decorator(f):
            return f

        return decorator
