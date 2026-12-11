from typing import Callable, Optional

Handlers = dict[str, Callable[[str], None]]


def handler(handlers: Handlers, name: str) -> Optional[Callable[[str], None]]:
    return handlers.get(name)
