import os

from .impl import Other, Proxy

if not os.environ.get("NO_EXT"):
    try:
        from ._speedups import (  # type: ignore[no-redef]
            Other,
            Proxy,
        )
    except ImportError:
        pass
