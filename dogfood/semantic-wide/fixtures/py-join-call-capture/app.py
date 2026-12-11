class Resp:
    def __init__(self, body):
        self.body = body


def handler(request):
    return Resp("ok")


def route(path, endpoint):
    return (path, endpoint)


route("/a", handler)
route("/b", Resp("static"))


class Plain(Resp):
    media_type = "text/plain"


route("/c", Plain("text"))
