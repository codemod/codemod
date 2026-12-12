from myapp import __version__
from packaging.version import Version


def needs_upgrade(installed: str) -> bool:
    return Version(installed) < Version(__version__)
