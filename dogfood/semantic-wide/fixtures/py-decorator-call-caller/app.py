class App:
    def command(self):
        def deco(f):
            return f
        return deco


app = App()


@app.command()
def create():
    pass


def plain(f):
    return f


app.command()(plain)
