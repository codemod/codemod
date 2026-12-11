from typing import Callable, Dict, Optional

Handlers = Dict[str, Callable[[str], None]]


def handler(handlers: Handlers, name: str) -> Optional[Callable[[str], None]]:
    return handlers.get(name)
