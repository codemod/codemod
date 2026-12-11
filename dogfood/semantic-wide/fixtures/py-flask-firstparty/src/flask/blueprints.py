class Blueprint:
    def __init__(self, name, import_name):
        self.name = name

    def route(self, rule, **options):
        def decorator(f):
            return f

        return decorator
