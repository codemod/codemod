from distutils.version import StrictVersion

from myapp import __version__


def needs_upgrade(installed: str) -> bool:
    return StrictVersion(installed) < StrictVersion(__version__)
