class Router:
    pass


def mount(router: "Router") -> "Router":
    return router


def plain(router: Router) -> Router:
    return router
